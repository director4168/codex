<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

[protocol.rs](../protocol/src/protocol.rs) 和 [agent.rs](../core/src/agent.rs) 中定义的协议（Protocol）概述。

本文档旨在定义系统中使用的术语，并说明系统的预期行为。

注意：代码可能与本规范并不完全一致。本规范审查完成后，还需要进行一些小幅修改，这些修改不会改变现有文本用户界面（TUI）的功能。

## 实体（Entities）

这些实体存在于 codex 后端。本节旨在确立术语，并为 `Codex` 核心系统构建共同的心智模型。

0. `Model`
   - 在我们的场景中，这是 Responses REST API
1. `Codex`
   - codex 的核心引擎
   - 在本地运行，可以在后台线程中运行，也可以在独立进程中运行
   - 通过一对队列进行通信——SQ（提交队列，Submission Queue）/ EQ（事件队列，Event Queue）
   - 接收用户输入，向 `Model` 发送请求，执行命令并应用补丁（patch）。
2. `Session`
   - `Codex` 的当前配置和状态
   - `Codex` 启动时没有 `Session`，它由 `Op::ConfigureSession` 初始化，这应当是用户界面（UI）发送的第一条消息。
   - 可以通过再次调用 `Op::ConfigureSession` 来重新配置当前 `Session`。
   - 重新配置会话（Session）时，任何正在运行的执行过程都会被中止。
3. `Task`
   - `Task` 是 `Codex` 为响应用户输入而执行的工作。
   - `Session` 在任一时刻最多只能运行一个 `Task`。
   - 收到用户轮次（turn）输入时，会启动一个 `Task`
   - 由一系列 `Turn` 组成
   - `Task` 会持续执行，直到：
     - `Model` 完成任务（Task），且没有可供后续 `Turn` 使用的输出
     - 新的用户轮次输入中止当前任务并启动新任务
     - 用户界面通过 `Op::Interrupt` 发出中断
     - 遇到致命错误，例如 `Model` 连接超过重试次数限制
     - 因等待用户审批（执行命令或补丁）而阻塞
4. `Turn`
   - `Task` 中的一次迭代周期，包括：
     - 向 `Model` 发送请求——（初始时）提示词（prompt）+（可选的）`last_response_id`，或（循环中）上一轮次的输出
     - `Model` 通过服务器发送事件（SSE）流式返回响应，系统持续收集响应，直到收到“completed”消息且 SSE 终止
     - 随后，`Codex` 执行命令、应用补丁，并输出 `Model` 返回的消息
     - 必要时暂停以请求审批
   - 一个 `Turn` 的输出是下一个 `Turn` 的输入
   - 不产生任何输出的 `Turn` 会终止 `Task`

术语“用户界面”用于指代驱动 `Codex` 的应用程序。它可以是用户操作的命令行界面（CLI）/文本用户界面式聊天界面，也可以是类似 VSCode 扩展的图形用户界面（GUI）。用户界面位于 `Codex` 外部，因为 `Codex` 的设计目标是能够由任意用户界面实现来操作。

当一个 `Turn` 完成时，`Model` 最后一条 `response.completed` 消息中的 `response_id` 会存储在 `Session` 状态中，以便在收到下一个用户轮次时恢复对话线程（thread）。`response_id` 也会通过 `EventMsg::TurnComplete` 返回给用户界面；用户界面可以在未来的用户轮次中提供该值，从而从较早的位置分叉出新的对话线程。

由于同一时刻只能运行 1 个 `Task`，对于并行任务，建议为每条工作线程分别运行一个 `Codex`。

## 接口（Interface）

- `Codex`
  - 通过 `SQ`（提交队列）和 `EQ`（事件队列）与用户界面通信。
- `Submission`
  - 这些是在 `SQ` 上发送的消息（用户界面 -> `Codex`）
  - 带有用户界面提供的字符串 ID，称为 `sub_id`
  - `Op` 指代所有可能的 `Submission` 载荷（payload）所构成的枚举（enum）
  - 在当前代码库中，这些主要是进程内的 Rust 类型，而不是稳定的 serde 线协议契约（wire contract）
    - 此枚举为 `non_exhaustive`；未来可以添加变体（variant）
- `Event`
  - 这些是在 `EQ` 上发送的消息（`Codex` -> 用户界面）
  - 每个 `Event` 都有一个非唯一的 ID，与启动当前任务的用户轮次操作中的 `sub_id` 一致。
  - `EventMsg` 指代所有可能的 `Event` 载荷所构成的枚举
    - 此枚举为 `non_exhaustive`；未来可以添加变体
    - 应当预期，随着时间推移，会添加新的 `EventMsg` 变体，以提供有关模型操作的更详细信息。

有关 `Op` 和 `EventMsg` 变体的完整文档，请参阅 [protocol.rs](../protocol/src/protocol.rs)。以下是一些载荷类型示例：

- `Op`

  - `Op::UserTurn` – 用于启动 `Turn` 的任何用户输入，包括每个轮次的完整上下文，例如 cwd、模型、沙箱（sandbox）、审批策略，以及可选的 `approvals_reviewer`
  - `Op::Interrupt` – 中断正在运行的轮次
  - `Op::ExecApproval` – 批准或拒绝代码执行
  - `Op::UserInputAnswer` – 为 `request_user_input` 工具调用（tool call）提供回答

- `EventMsg`
  - `EventMsg::AgentMessage` – 来自 `Model` 的消息
  - `EventMsg::AgentMessageContentDelta` – 流式助手文本
  - `EventMsg::PlanDelta` – 当模型在计划模式下输出 `<proposed_plan>` 块时，流式传输拟议计划文本
  - `EventMsg::ExecApprovalRequest` – 请求用户批准执行命令
  - `EventMsg::RequestUserInput` – 为工具调用请求用户输入（问题可以包含选项，并通过 `isOther` 添加自由填写的选项）
  - `EventMsg::TurnStarted` – 轮次开始元数据（metadata），包括 `model_context_window` 和 `collaboration_mode_kind`
  - `EventMsg::TurnComplete` – 一个轮次已成功完成
  - `EventMsg::Error` – 一个轮次因错误而停止
  - `EventMsg::Warning` – 客户端应向用户展示的非致命警告
  - `EventMsg::TurnComplete` – 包含一个 `response_id` 书签，对应该轮次最后执行的 `response_id`。可以使用它在稍后的时间继续该轮次，也可以附带额外的用户输入。

### UserInput 条目

`Op::UserTurn` 的内容条目可以包括：

- `text` – 纯文本，以及可选的用户界面文本元素。
- `image` / `local_image` – 图像输入。
- `skill` – 显式选择技能（skill）（`name`、指向 `SKILL.md` 的 `path`）。
- `mention` – 显式选择应用/连接器（connector）（`name`、采用 `app://{connector_id}` 形式的 `path`）。

注意：为兼容 v1 线协议，`EventMsg::TurnStarted` 和 `EventMsg::TurnComplete` 会序列化为 `task_started` / `task_complete`。反序列化器同时接受 `task_*` 和 `turn_*` 标签。

每个轮次返回的 `response_id` 与存储在 API 的 `/responses` 端点（endpoint）中的 OpenAI `response_id` 一致。可以将其存储起来，并在未来的 `Sessions` 中使用，以恢复工作线程。

## 传输（Transport）

可以通过任何支持双向流式传输的传输方式运行。- 跨线程通道 - 进程间通信（IPC）通道 - stdin/stdout - TCP - HTTP2 - gRPC

对于 stdin/stdout 和 TCP 等不分帧的传输方式，事件仍然可以直接序列化为以换行符分隔的 JSON。除非某种特定传输方式具有明确的适配器（adapter），否则提交载荷应被视为实现细节。

## 流程示例

常见交互的时序图（sequence diagram）示例。为简洁起见，各图可能省略一些不重要的事件。

### 基本用户界面流程

一次用户输入，随后执行一个包含 2 个轮次的任务

```mermaid
sequenceDiagram
    box UI
    participant user as User
    end
    box Daemon
    participant codex as Codex
    participant session as Session
    participant task as Task
    end
    box Rest API
    participant agent as Model
    end
    user->>codex: Op::ConfigureSession
    codex-->>session: create session
    codex->>user: Event::SessionConfigured
    user->>session: Op::UserTurn
    session-->>+task: start task
    task->>user: Event::TurnStarted
    task->>agent: prompt
    agent->>task: response (exec)
    task->>-user: Event::ExecApprovalRequest
    user->>+task: Op::ExecApproval::Allow
    task->>user: Event::ExecStart
    task->>task: exec
    task->>user: Event::ExecStop
    task->>user: Event::TurnComplete
    task->>agent: stdout
    agent->>task: response (patch)
    task->>task: apply patch (auto-approved)
    task->>agent: success
    agent->>task: response<br/>(msg + completed)
    task->>user: Event::AgentMessage
    task->>user: Event::TurnComplete
    task->>-user: Event::TurnComplete
```

### 任务中断

中断任务，并通过额外的用户输入继续。

```mermaid
sequenceDiagram
    box UI
    participant user as User
    end
    box Daemon
    participant session as Session
    participant task1 as Task1
    participant task2 as Task2
    end
    box Rest API
    participant agent as Model
    end
    user->>session: Op::UserTurn
    session-->>+task1: start task
    task1->>user: Event::TurnStarted
    task1->>agent: prompt
    agent->>task1: response (exec)
    task1->>task1: exec (auto-approved)
    task1->>user: Event::TurnComplete
    task1->>agent: stdout
    task1->>agent: response (exec)
    task1->>task1: exec (auto-approved)
    user->>task1: Op::Interrupt
    task1->>-user: Event::Error("interrupted")
    user->>session: Op::UserTurn w/ response bookmark
    session-->>+task2: start task
    task2->>user: Event::TurnStarted
    task2->>agent: prompt + Task1 last_response_id
    agent->>task2: response (exec)
    task2->>task2: exec (auto-approve)
    task2->>user: Event::TurnComplete
    task2->>agent: stdout
    agent->>task2: msg + completed
    task2->>user: Event::AgentMessage
    task2->>user: Event::TurnComplete
    task2->>-user: Event::TurnComplete
```