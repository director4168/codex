<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-otel

`codex-otel` 是 Codex 的 OpenTelemetry 集成包（crate）。它提供：

- 日志（log）/追踪（trace）/指标（metric）导出器（exporter）的提供程序（Provider）接入配置（`codex_otel::OtelProvider`
  和 `codex_otel::provider`）。
- 通过 `codex_otel::SessionTelemetry` 发送会话范围内的业务事件。
- 通过 `codex_otel::metrics` 提供底层指标 API。
- 通过 `codex_otel::trace_context` 和包根级重新导出（re-export）提供追踪上下文（trace context）辅助功能。

## 追踪和日志

根据 `OtelSettings` 创建 OTEL 提供程序。该提供程序还会配置
指标（启用时），然后将其层（layer）附加到你的 `tracing_subscriber`
注册表（registry）：

```rust
use codex_http_client::{HttpClientFactory, OutboundProxyPolicy};
use codex_otel::OtelExporter;
use codex_otel::OtelHttpProtocol;
use codex_otel::OtelSettings;
use codex_otel::OtelProvider;
use tracing_subscriber::prelude::*;

let settings = OtelSettings {
    headers_helper: None,
    http_client_factory: HttpClientFactory::new(OutboundProxyPolicy::ReqwestDefault),
    environment: "dev".to_string(),
    service_name: "codex-cli".to_string(),
    service_version: env!("CARGO_PKG_VERSION").to_string(),
    exporter: OtelExporter::OtlpHttp {
        endpoint: "https://otlp.example.com".to_string(),
        headers: std::collections::HashMap::new(),
        protocol: OtelHttpProtocol::Binary,
        tls: None,
    },
    trace_exporter: OtelExporter::OtlpHttp {
        endpoint: "https://otlp.example.com".to_string(),
        headers: std::collections::HashMap::new(),
        protocol: OtelHttpProtocol::Binary,
        tls: None,
    },
    metrics_exporter: OtelExporter::None,
    runtime_metrics: false,
    span_attributes: std::collections::HashMap::new(),
    tracestate: std::collections::BTreeMap::new(),
};

if let Some(provider) = OtelProvider::try_new(&settings)? {
    let registry = tracing_subscriber::registry()
        .with(provider.logger_layer())
        .with(provider.tracing_layer());
    registry.init();
}
```

配置的跨度（span）属性和 W3C tracestate 成员字段会应用于
导出的追踪跨度和传播的追踪上下文：

```toml
[otel.span_attributes]
"example.trace_attr" = "enabled"

[otel.tracestate.example]
alpha = "one"
beta = "two"
```

配置的 tracestate 成员及其编码值必须符合 W3C tracestate 规范。
每个嵌套表会被编码为该成员内部以分号分隔的 `key:value` 字段。
如果传播的追踪上下文中已存在同名成员，Codex
会更新或插入（upsert）配置的字段，并保留该成员中的其他字段。这种
配置结构不支持设置不透明的 tracestate 成员值。无效的
追踪元数据条目会在加载配置时被忽略，并作为启动
警告报告。

## SessionTelemetry（事件）

`SessionTelemetry` 为追踪事件添加一致的元数据，并帮助记录
Codex 特有的会话事件。内容丰富的会话/业务事件应通过
`SessionTelemetry` 发送；归属于子系统的审计事件可以继续由所属子系统处理。

```rust
use codex_otel::SessionTelemetry;

let manager = SessionTelemetry::new(
    conversation_id,
    model,
    slug,
    account_id,
    account_email,
    auth_mode,
    originator,
    log_user_prompts,
    terminal_type,
    session_source,
);

manager.user_prompt(&prompt_items);
```

### 技能调用日志

`codex.skill_invocation` 记录显式技能（skill）注入和检测到的隐式使用，
包括通过技能工具进行的读取。它包含 `skill.name`、
`skill.invocation_type`（`explicit` 或 `implicit`）、`conversation.id`、`turn.id`、
模型和客户端元数据，以及可用的 `skill.scope`、`skill.plugin_id`、
`user.id` 和 `user.account_id`。用户 ID 标识已通过身份验证的 ChatGPT
用户；账户 ID 标识工作区。缺失的身份字段会被省略，
包括使用 API 密钥身份验证时的用户 ID。

该事件不包含技能内容、描述、资源路径、电子邮件地址、
提示词（prompt）、工具参数和工具输出。它报告的是检测到的使用情况，而非成功
完成任务。基于 Shell 的隐式检测采用尽力而为（best effort）方式，并在每个轮次（turn）内
按技能去重；显式注入和后续的隐式访问是不同的
事件。技能工具读取保留其现有的调用行为。

技能事件使用现有的 OTEL 日志导出器，当
`otel.exporter` 指向 OTLP HTTP 或 gRPC 目标时，会自动包含这些事件。默认的
`otel.exporter = "none"` 不导出任何日志。无需额外配置，也无需主动启用技能事件；
该目标还会接收其他现有的日志事件。

```toml
[otel]
exporter = { otlp-http = { endpoint = "https://collector.example.com/v1/logs", protocol = "json" } }
```

### 智能体响应日志

设置 `otel.log_agent_responses = true` 并配置 OTLP HTTP 或 gRPC 日志导出器，
即可为已完成且明确标记为
`final_answer` 的助手消息发送 `codex.agent_response`。默认值为 false，与 `otel.log_user_prompt` 无关；
禁用响应日志记录时不会发送任何事件。主智能体（agent）和派生的任务智能体
均包含在内。内部/审查/压缩/记忆智能体、评注（commentary）、未标记的
消息、流式增量（streaming delta）、工具生成的异步消息以及历史回放
均被排除。计划会被保留，导出副本中的记忆引用标记会被移除，
但不会更改存储的回答。

主动启用后，可能包含敏感信息的响应文本会被导出到你的日志目标，
其中包括主回答中未包含的子智能体工作内容。文本仅发送到日志，
上限为 65,536 个 UTF-8 字节，并在字符边界处截断，不附带截断提示。
`response_length` 是移除引用后的原始字节数，
`response_truncated` 表示是否因该上限而移除了文本。
仅用于日志的目标（target）不参与追踪导出、本地状态日志记录和
反馈日志缓冲。

事件包含标准会话属性、`agent.type`（`main` 或 `subagent`）、
`turn.id` 和 `item.id`。`conversation.id` 标识发送事件的线程。
可用的谱系（lineage）信息包括 `parent.conversation.id`、`parent.turn.id`、
`root.turn.id` 和 `initiating.agent.path`。父会话是
结构上的所有者；父轮次是触发来源，可能属于另一个
智能体。两者不保证相互匹配，也不能用于受支持的 Compliance API 关联。
即使轮次随后失败，也会记录完成事件。在同一轮次内，
重复的条目完成事件会被抑制；投递沿用现有导出器的
尽力而为行为，不提供恰好一次（exactly-once）保证。

`AgentResponseLogger` 负责过滤、文本准备和轮次内去重。
核心模块提供已完成的原始条目和步骤归属信息，并将日志记录器保留在
现有的轮次扩展数据中；它不负责响应日志记录策略。

### Guardian 评估日志

设置 `otel.log_guardian_assessments = true` 并配置 OTLP HTTP 或 gRPC 日志导出器，
即可在同步 Guardian 审查完成后发送 `codex.guardian_assessment`。
默认值为 false。事件包含接受审查的会话、轮次、审查和
目标条目的 ID、状态、风险级别、用户授权和理由。对于已完成的模型评估，
`outcome` 为 `allow` 或 `deny`；对于审查错误、
超时和取消，则不包含该字段，包括故障时关闭（fail-closed）产生的拒绝。低风险批准
可能包含审查者的通用回退解释。

理由可能包含敏感内容。导出副本的上限为 65,536 个
UTF-8 字节，并在字符边界处截断；`rationale_length` 记录原始字节
数，`rationale_truncated` 表示是否发生截断。仅用于日志的目标
不参与追踪导出、本地状态日志记录和反馈日志缓冲。这
不会向主模型的对话中添加内容，也不会授予其日志读取权限。
缓存的 V2 批准不会产生同步评估，因此不包含在内。
投递使用现有的尽力而为 OTLP 导出器。

## 指标（OTLP 或内存）

模式：

- OTLP：通过 OpenTelemetry OTLP 导出器（HTTP 或 gRPC）导出指标。
- 内存（in-memory）：通过 `opentelemetry_sdk::metrics::InMemoryMetricExporter` 记录指标，用于测试/断言；调用 `shutdown()` 刷出数据。

配置的 OTLP 指标导出器（HTTP 或 gRPC）默认采用增量时间性（delta temporality）。对于要求
累积指标的后端，请设置 `OTEL_EXPORTER_OTLP_METRICS_TEMPORALITY_PREFERENCE=cumulative`。
值 `delta`、`cumulative` 和 `lowmemory` 不区分大小写；
未设置、为空或无法识别的值均保留默认的增量模式。此设置不会更改
内置的 Statsig 导出器或按需运行时快照。

`codex-otel` 还提供 `OtelExporter::Statsig`，这是使用 Codex 内部默认值
将 OTLP/HTTP JSON 指标导出到 Statsig 的快捷方式。

Statsig 数据接入（OTLP/HTTP JSON）示例：

```rust
use codex_otel::config::{OtelExporter, OtelHttpProtocol};

let metrics = MetricsClient::new(MetricsConfig::otlp(
    "dev",
    "codex-cli",
    env!("CARGO_PKG_VERSION"),
    OtelExporter::OtlpHttp {
        endpoint: "https://api.statsig.com/otlp".to_string(),
        headers: std::collections::HashMap::from([(
            "statsig-api-key".to_string(),
            std::env::var("STATSIG_SERVER_SDK_SECRET")?,
        )]),
        protocol: OtelHttpProtocol::Json,
        tls: None,
    },
))?;

metrics.counter("codex.session_started", 1, &[("source", "tui")])?;
metrics.histogram("codex.request_latency", 83, &[("route", "chat")])?;
```

内存模式（In-memory，用于测试）：

```rust
let exporter = InMemoryMetricExporter::default();
let metrics = MetricsClient::new(MetricsConfig::in_memory(
    "test",
    "codex-cli",
    env!("CARGO_PKG_VERSION"),
    exporter.clone(),
))?;
metrics.counter("codex.turns", 1, &[("model", "gpt-5.1")])?;
metrics.shutdown()?; // flushes in-memory exporter
```

## WebSocket 延续（continuation）

`codex.websocket.continuation` 统计 `response.create` 的发送尝试次数，包括
发送失败的尝试。它携带现有的会话标签（session tags），以及 `mode`（`incremental`/`full`）、
`phase`（`warmup`/`generation`）和 `reason`：

| 原因                  | 含义                                                                                         |
| --------------------- | -------------------------------------------------------------------------------------------- |
| `incremental`         | 发送上一次响应的 ID 和新输入。                                                               |
| `no_previous_request` | 新客户端发出的首次请求。                                                                     |
| `restored_history`    | 加载恢复或分叉的历史记录后的首次请求。                                                         |
| `connection_closed`   | 检测到上一个套接字（socket）关闭后，发送完整输入。                                             |
| `other`               | 因其他原因发送完整输入，例如输入/设置发生变化或响应状态不可用。                                 |

按套接字统计的后端指标（metrics）会将重连后的重发标记为 `initial`；此客户端
指标则会在重连失败和跨越轮次边界时保留首次重置的原因。
统计包含预热（warmup，`generate=false`），因为预热可能会在增量生成之前发送完整输入。
关闭可能是有意为之；恢复的历史记录包括手动恢复/分叉的情况。
此指标衡量的是客户端的发送尝试次数，而不是断开连接率或引擎缓存复用情况。

## 链路追踪上下文（Trace context）

链路追踪传播（Trace propagation）辅助函数仍与会话事件发射器（session event emitter）分离：

```rust
use codex_otel::current_span_w3c_trace_context;
use codex_otel::set_parent_from_w3c_trace_context;
```

## 关闭

- `OtelProvider::shutdown()` 停止 OTEL 导出器（exporter）。
- `SessionTelemetry::shutdown_metrics()` 刷新并关闭指标提供程序（metrics provider）。

两者都是可选的，因为 drop 会尽力执行关闭操作，但显式调用它们
可以确保刷新完成（如果刷新未能及时完成，则返回关闭错误）。