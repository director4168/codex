<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 执行轨迹（Rollout Trace）

> **隐私：**执行跟踪（Rollout tracing）不是遥测（telemetry）。Codex **不会**上传或
> 上报这些轨迹；只有设置了
> `CODEX_ROLLOUT_TRACE_ROOT` 时，它才会写入本地数据包（bundle）。这些本地数据包可能包含提示词（prompt）、
> 响应、工具输入/输出、终端输出和路径，因此请将其视为
> 敏感数据。

执行跟踪是一种需主动启用的诊断途径，用于了解
Codex 会话期间发生了什么。它将原始运行时（runtime）证据记录到磁盘上的本地数据包中，
然后将该数据包回放（replay）为调试器或用户界面（UI）可以
检查的语义图（semantic graph）。

**仅支持使用同一个二进制文件回放。** 必须使用记录数据包时的那个 Codex 可执行文件
对其进行归约（reduce）。发布版本或模式（schema）版本相同，并不意味着另一个
二进制文件也兼容。原始事件日志和载荷（payload）格式都是临时的
实现细节，可能随写入器（writer）和归约器（reducer）的变化而改变。

查看器和其他使用方读取 `state.json`，即归约后的轨迹 API。它们可以
使用 `manifest.json` 发现数据包并识别其身份，例如通过 `root_thread_id` 选择
轨迹。归约后状态中的载荷引用让使用方能够
检查原始证据。每次修改 `state.json` 模式，都必须递增
`REDUCED_TRACE_SCHEMA_VERSION`。请考虑对现有使用方的影响。
允许进行破坏性变更。

关键设计选择是：**先观察，后解释**。

热路径（hot path）上的 Codex 代码不会尝试在会话
运行期间构建最终的图。它只写入有序的原始事件和载荷引用。随后，离线归约器
会判定哪些事件成为了模型可见的对话，哪些事件属于
运行时工作，以及信息如何在线程（thread）、工具、代码单元（code cell）和
终端会话之间流转。

## 这能带来什么

当常规对话记录（transcript）不足以分析问题时，执行轨迹可以让故障变得可调试。
它们保留了足够的证据，可以回答以下问题：

- 哪个模型请求产生了这次工具调用（tool call）？
- 这段输出来自模型可见的对话记录、代码模式（code-mode）的运行时
  值、终端操作，还是智能体（agent）通知？
- 哪个代码模式 `exec` 单元发起了嵌套工具调用？
- 哪次终端操作创建或复用了一个正在运行的进程？
- 哪次多智能体 v2（multi-agent v2）工具调用创建了子线程、向子线程发送了消息、从子线程接收了消息，或关闭了
  子线程？

归约后的 `state.json` 特意设计为不只是对话记录。它是一张图，包含
模型可见的对话，以及能够解释 Codex 如何到达该状态的运行时对象。

## 系统结构

```mermaid
flowchart TD
    subgraph Runtime["codex-core runtime"]
        Protocol["protocol lifecycle\nthread start/end, turn start/end"]
        Inference["inference + compaction\nrequests, responses, checkpoints"]
        Tools["tool dispatch\ndirect model tools + code-mode nested tools"]
        CodeMode["code-mode runtime\nexec cells, yields, waits, termination"]
        Terminal["terminal runtime\nexec_command / write_stdin operations"]
        Agents["multi_agent_v2\nspawn, task delivery, result, close"]
    end

    Context["ThreadTraceContext\nroot/child no-op-capable producer"]
    Writer["TraceWriter\nassigns seq and writes payloads before events"]

    subgraph Bundle["trace bundle"]
        Manifest["manifest.json\ntrace_id, rollout_id, root_thread_id"]
        Events["trace.jsonl\nordered raw event spine"]
        Payloads["payloads/*.zst\nlarge raw evidence"]
    end

    Reducer["replay_bundle\ndeterministic offline reducer"]

    subgraph State["state.json"]
        Threads["threads + turns"]
        Conversation["conversation_items\nwhat the model saw"]
        RuntimeObjects["inference_calls, tool_calls,\ncode_cells, terminals, compactions"]
        Edges["interaction_edges\nspawn, task, result, close"]
        RawRefs["raw_payload refs"]
    end

    Protocol --> Context
    Inference --> Context
    Tools --> Context
    CodeMode --> Context
    Terminal --> Context
    Agents --> Context

    Context --> Writer
    Writer --> Manifest
    Writer --> Payloads
    Writer --> Events

    Manifest --> Reducer
    Events --> Reducer
    Payloads --> Reducer

    Reducer --> Threads
    Reducer --> Conversation
    Reducer --> RuntimeObjects
    Reducer --> Edges
    Reducer --> RawRefs
```

线程上下文（context）特意保持精简，并支持空操作（no-op）。根会话根据
`CODEX_ROLLOUT_TRACE_ROOT` 启动一个上下文；新创建的子线程从父线程的上下文派生
各自的上下文，使整棵执行树（rollout tree）共享同一个
写入器。禁用状态的上下文接受相同的调用，但不记录任何内容。

启用跟踪后，线程只有在其记录器（recorder）
成功初始化的情况下才能启动或恢复。后续写入失败会停止记录。不完整的
数据包仍可用于回放。在结束记录到达之前，归约后的 `recording_status` 为 `unclosed`。随后，它会根据
所引用的采集内容变为 `complete` 或 `closed_with_partial_payloads`。

## 数据包布局

轨迹数据包包含：

- `manifest.json`：轨迹标识和数据包元数据。
- `trace.jsonl`：仅追加的原始事件，按写入器分配的 `seq` 排序。
- `payloads/*.zst`：原始请求、响应、工具输入/结果、运行时
  事件、终端输出、上下文压缩（compaction）数据和协议快照（snapshot）。
- `state.json`：供使用方读取的归约后轨迹，由 `codex debug trace-reduce` 写入。

模式 v3 在 `state.json` 的 `raw_payloads` 下为带编号的 Zstandard 分片（shard）建立索引。
准备好的提示词会共享完全相同的输入项。在工具结果和工具运行时事件中，写入器
可以共享任何 JSON 编码后大小至少为 64 KiB 的字符串值，大小包含引号和转义符。
每次出现都保留其各自的父记录。在同一个数据包内，编码后相同的值会复用
同一个子引用。写入器在应用采集限制之前，会对完整值计算哈希（hash）。

例如，两个结果可能在互不相关的键下包含同一个大字符串：

```text
result A: {"preview": <large string>, "source": "raw_payload:7"}
result B: {"attachments": [<same large string>]}

A's literal fragments   {"preview":  |  , "source": "raw_payload:7"}
A's parts                           [child #7]
B's literal fragments   {"attachments": [  |  ]}
B's parts                                 [child #7]
```

只有记录器的有序 `parts` 中的条目才是引用。读取器会将每个子记录的
字节插入相邻片段之间。一旦遇到没有组成部分的记录，就会原样返回该记录的字节。
即使字面量 `"raw_payload:7"` 指向该数据包中真实存在的子记录，它也会原样保留。

`PayloadReader::read` 会重建原始字节，包括空白字符和转义符，或者
报告采集不完整。归约器还可以读取留存的 JSON，并另行提供缺失位置的映射。
这样就保留了字面量 `null` 与
记录器省略的值之间的区别。被截断的记录包含原始长度和保留长度，可通过
`read_prefix` 检查。

在 `config.toml` 中配置采集限制。两个值均以字节为单位。

```toml
[rollout_trace]
max_payload_bytes = 67108864  # Default: 64 MiB per new body or separated value
max_bytes = 268435456         # Default: 256 MiB per bundle
```

数据包的容量预算涵盖清单、事件日志、布局和压缩后的载荷。
系统会为后续携带显式省略信息的事件预留空间。
如果连一个事件都无法容纳，日志就会结束于前一个完整事件。
可选的归约后状态缓存单独生成。请使用记录数据包时的二进制文件对其进行归约。

对于推理（inference）调用，`raw_request_payload_id` 解析为发出的 HTTP
正文或 WebSocket 消息，其中包括 `previous_response_id` 和增量
`input`。`prepared_prompt_payload_id` 解析为 Core 提供给格式化步骤的输入，
其中包括基础指令及其来源、有序历史记录、工具和
输出设置。如果调用延续自未被记录的 WebSocket 预热（warmup），
开始事件还会关联完整的格式化后输入，以便归约器解析
缺失的历史记录。

每个数据包由一个工作线程（worker）按提交顺序记录事件。推理开始时，
传输层共享其编码后的请求，Core 则共享准备好的提示词。
工作线程将提示词序列化，压缩两份正文，并在
发布开始事件之前将它们写入。远程上下文压缩使用同一个工作线程，为
模型、指令、输入历史记录和并行工具调用设置创建快照。最多可有
八个任务等待工作线程处理。使用 `TraceWriter::flush` 可读取实时
快照。关闭时会等待工作线程完成已接受的任务、封存分片，
并写入结束标记。记录失败会阻止该标记的写入。写入器（writer）为分离的内容值保留一个活跃分片（shard），并为所有其他记录保留另一个活跃分片。在值及其父布局之间交替写入，可使两个压缩窗口（compression window）都保持开启。
每个分片都是一个 Zstandard 帧（frame）（压缩级别为 3，窗口大小为 8 MiB，启用校验和）。
每条记录依次包含：以小端序（little-endian）编码的 16 位 ID 长度、以小端序编码的 64 位保留正文长度、UTF-8 编码的 ID，以及保留的字节。写入器会先刷出记录，再发布其引用。每个流都会在下一条记录将使未压缩数据超过 8 MiB 之前轮换分片。超大记录独占一个分片。接近数据包（bundle）的字节数上限时，可以将一条记录作为单独压缩的帧纳入。
在两个当前帧都保持开启的情况下，仍可对正在写入的数据包进行归约（reduce）。写入器会先封闭这两个帧，再发布 `RecordingCompleted`。

`trace_id` 标识此诊断产物。`rollout_id` 标识正在观测的 Codex 执行过程（rollout）/会话。将两者分开，可以让我们分析存储的跟踪（trace），而不将其与产品层面的会话标识混淆。

运行录制用的可执行文件，对其数据包进行归约：

```bash
codex debug trace-reduce <trace-bundle>
```

默认情况下，此命令会写入 `<trace-bundle>/state.json`。在录制用的二进制程序中，`codex_rollout_trace::replay_bundle` 会在内存中返回相同的归约图（reduced graph）。

## 原始证据与归约图

```mermaid
flowchart LR
    Model["model-visible payloads\nrequests and response output items"]
    Runtime["runtime observations\ntool dispatch, terminal output, code-mode JSON"]
    RawPayloads["payloads/*.zst\nexact evidence"]
    Reducer["reducer"]
    Conversation["ConversationItem\nwhat the model saw"]
    ToolCall["ToolCall\nruntime tool boundary"]
    CodeCell["CodeCell\nmodel-authored exec cell"]
    TerminalOperation["TerminalOperation\ncommand/write/poll"]
    InteractionEdge["InteractionEdge\ninformation flow"]

    Model --> RawPayloads
    Runtime --> RawPayloads
    RawPayloads --> Reducer

    Reducer --> Conversation
    Reducer --> ToolCall
    Reducer --> CodeCell
    Reducer --> TerminalOperation
    Reducer --> InteractionEdge

    CodeCell --> ToolCall
    ToolCall --> TerminalOperation
    ToolCall --> InteractionEdge
    Conversation --> InteractionEdge
```

正是由于这种区别，数据模型才同时包含原始载荷（payload）引用和语义对象。例如，代码模式（code-mode）下的嵌套工具调用，在 JavaScript 运行时（runtime）边界上有 JSON 输入和输出，但模型可见的对话记录只包含外层的 `exec` 自定义工具调用及其最终输出。

归约器（reducer）将这些事实分别记录：

- `ConversationItem` 记录面向模型的请求/响应中出现的内容。
- `ToolCall`、`CodeCell`、`TerminalOperation`、`InferenceCall` 和 `Compaction` 记录运行时/调试边界。
- `InteractionEdge` 记录对象之间的信息流，例如 `spawn_agent` 工具调用将任务传入子线程。
- 当查看器需要比归约图内联存储的内容更多的细节时，`RawPayloadRef` 可指回原始的确切证据。

## 多智能体（Multi-Agent）v2

多智能体 v2 的子线程共享根跟踪写入器。这意味着一个根数据包会归约为一张图，其中包含父线程、子线程以及它们之间的边。

```mermaid
flowchart LR
    RootTool["root ToolCall\nspawn_agent / followup_task / send_message"]
    ChildInput["child ConversationItem\ninjected task/message"]
    ChildThread["child AgentThread"]
    ChildResult["child assistant ConversationItem\nresult message"]
    RootNotice["root ConversationItem\nsubagent notification"]
    CloseTool["root ToolCall\nclose_agent"]
    TargetThread["target AgentThread"]

    RootTool -- "spawn/task edge" --> ChildInput
    ChildInput --> ChildThread
    ChildThread --> ChildResult
    ChildResult -- "agent_result edge" --> RootNotice
    CloseTool -- "close_agent edge" --> TargetThread
```

顶层独立线程仍各自拥有独立的数据包。派生出的子线程则不同：它们属于同一棵执行过程树，因此应归入同一份原始事件日志、同一个载荷目录，以及同一个归约后的 `state.json`。

## 归约器不变量（Invariants）

对于原始证据应当自洽的部分，归约器会严格执行以下要求：

- 原始事件按 `seq` 顺序重放；
- 载荷记录必须在事件引用它们之前就已可读；
- 归约后的对象 ID 在一次重放中保持稳定；
- 运行时事件可以先排队，直到观测到模型可见的来源或投递目标；
- 模型可见的对话从面向模型的载荷中派生，而不是从运行时为方便使用而提供的输出中派生；
- 运行时载荷是证据，但不能证明模型看到了相同的字节。

这些不变量使归约图能够保持精简，同时保留回溯原始证据的路径，以便调试器在需要时解释某个对象或某条边为何存在。