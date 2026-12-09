<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# OpenAI Codex Python 软件开发工具包（SDK）- 应用程序编程接口（API）参考

用于 Codex 工作流（workflow）的 `openai_codex` 公共接口。

轮次流（turn stream）按轮次 ID 路由，因此一个客户端可以并发处理多个活跃轮次。
启动会话线程（thread）时默认使用 `ApprovalMode.auto_review`；启动轮次时可通过可选的 `approval_mode` 覆盖此设置。

## 包入口

```python
from openai_codex import (
    Codex,
    AsyncCodex,
    CodexConfig,
    ApprovalMode,
    Sandbox,
    ChatgptLoginHandle,
    DeviceCodeLoginHandle,
    AsyncChatgptLoginHandle,
    AsyncDeviceCodeLoginHandle,
    Thread,
    AsyncThread,
    TurnHandle,
    AsyncTurnHandle,
    TurnResult,
    Input,
    InputItem,
    RunInput,
    TextInput,
    ImageInput,
    LocalImageInput,
    SkillInput,
    MentionInput,
    ExternalMessage,
)
from openai_codex.types import (
    Account,
    AccountLoginCompletedNotification,
    CancelLoginAccountResponse,
    CancelLoginAccountStatus,
    GetAccountResponse,
    InitializeResponse,
    Personality,
    ThreadItem,
    ThreadTokenUsage,
    TurnError,
    TurnStatus,
)
```

- 版本：`openai_codex.__version__`
- 要求 Python >= 3.10
- 公共的 Codex 协议（protocol）值类型和事件（event）类型位于 `openai_codex.types`

## Codex（同步（sync））

```python
Codex(config: CodexConfig | None = None)
```

属性（property）/方法（method）：

- `metadata -> InitializeResponse`
- `close() -> None`
- `login_api_key(api_key: str) -> None`
- `login_chatgpt() -> ChatgptLoginHandle`
- `login_chatgpt_device_code() -> DeviceCodeLoginHandle`
- `account(*, refresh_token: bool = False) -> GetAccountResponse`
- `logout() -> None`
- `thread_start(*, approval_mode=ApprovalMode.auto_review, base_instructions=None, config=None, cwd=None, developer_instructions=None, ephemeral=None, model=None, model_provider=None, personality=None, sandbox: Sandbox | None = None) -> Thread`
- `thread_list(*, archived=None, cursor=None, cwd=None, limit=None, model_providers=None, sort_key=None, source_kinds=None) -> ThreadListResponse`
- `thread_resume(thread_id: str, *, approval_mode=None, base_instructions=None, config=None, cwd=None, developer_instructions=None, include_turns: bool | None = None, model=None, model_provider=None, personality=None, sandbox: Sandbox | None = None, service_tier=None) -> Thread`
- `thread_fork(thread_id: str, *, approval_mode=None, base_instructions=None, config=None, cwd=None, developer_instructions=None, ephemeral=None, include_turns: bool | None = None, model=None, model_provider=None, sandbox: Sandbox | None = None, service_tier=None) -> Thread`
- `thread_archive(thread_id: str) -> ThreadArchiveResponse`
- `thread_unarchive(thread_id: str) -> Thread`
- `models(*, include_hidden: bool = False) -> ModelListResponse`

上下文管理器（context manager）：

```python
with Codex() as codex:
    ...
```

`thread_resume(...)` 和 `thread_fork(...)` 接受 `include_turns`，用于控制
服务器是否将轮次历史记录加载到响应中。`False` 跳过此
操作；`True` 则请求执行此操作。省略该选项或传入 `None` 会保留
服务器的默认行为。这不会从模型的
上下文（context）中移除历史记录。这两个方法均返回会话线程句柄（handle）；使用 `thread.read(include_turns=True)`
可获取其历史记录。

### 已弃用的人格选择

`thread_start(...)`、`thread_resume(...)` 以及会话线程的 `run(...)` 和
`turn(...)` 仍接受 `personality`，以保持兼容性。当前的 app-server
接受 `Personality.friendly` 和 `Personality.pragmatic`，但它们不再
用于选择风格；语气由模型指令（instruction）定义。

传入 Python 的 `None` 或省略该选项会使其保持未设置状态。显式指定 `Personality.none`
（传输值（wire value）为 `"none"`）会在 Codex 下次
根据模型目录（model catalog）准备指令时，移除字面名称为 `# Personality` 的章节，
例如在启动会话线程或切换模型时。它不会更改显式提供的基础
指令，也不会在恢复会话线程或启动轮次时重写现有会话线程的指令。
上述两个旧值中的任意一个都可以替换先前的 `Personality.none`
设置，并对后续模型指令生效。旧的 `features.personality` 标志（flag）
会被忽略。

`models(...)` 返回的模型仍公开 `supports_personality`，以
保持兼容性。此字段已弃用，在当前 app-server 上始终为 `False`；
它描述的是可选择的人格，而非单独的
`Personality.none` 禁用机制。

## AsyncCodex（异步（async）功能对等）

```python
AsyncCodex(config: CodexConfig | None = None)
```

推荐用法：

```python
async with AsyncCodex() as codex:
    ...
```

`AsyncCodex` 采用延迟初始化（lazy initialization）。进入上下文是标准用法，因为这
能确保启动和关闭显式配对。

属性/方法：

- `metadata -> InitializeResponse`
- `close() -> Awaitable[None]`
- `login_api_key(api_key: str) -> Awaitable[None]`
- `login_chatgpt() -> Awaitable[AsyncChatgptLoginHandle]`
- `login_chatgpt_device_code() -> Awaitable[AsyncDeviceCodeLoginHandle]`
- `account(*, refresh_token: bool = False) -> Awaitable[GetAccountResponse]`
- `logout() -> Awaitable[None]`
- `thread_start(*, approval_mode=ApprovalMode.auto_review, base_instructions=None, config=None, cwd=None, developer_instructions=None, ephemeral=None, model=None, model_provider=None, personality=None, sandbox: Sandbox | None = None) -> Awaitable[AsyncThread]`
- `thread_list(*, archived=None, cursor=None, cwd=None, limit=None, model_providers=None, sort_key=None, source_kinds=None) -> Awaitable[ThreadListResponse]`
- `thread_resume(thread_id: str, *, approval_mode=None, base_instructions=None, config=None, cwd=None, developer_instructions=None, include_turns: bool | None = None, model=None, model_provider=None, personality=None, sandbox: Sandbox | None = None, service_tier=None) -> Awaitable[AsyncThread]`
- `thread_fork(thread_id: str, *, approval_mode=None, base_instructions=None, config=None, cwd=None, developer_instructions=None, ephemeral=None, include_turns: bool | None = None, model=None, model_provider=None, sandbox: Sandbox | None = None, service_tier=None) -> Awaitable[AsyncThread]`
- `thread_archive(thread_id: str) -> Awaitable[ThreadArchiveResponse]`
- `thread_unarchive(thread_id: str) -> Awaitable[AsyncThread]`
- `models(*, include_hidden: bool = False) -> Awaitable[ModelListResponse]`

[已弃用的人格选择](#deprecated-personality-selection)
中的说明也适用于异步方法和模型结果。

异步上下文管理器：

```python
async with AsyncCodex() as codex:
    ...
```

## 登录句柄

### ChatgptLoginHandle / AsyncChatgptLoginHandle

- `login_id: str`
- `auth_url: str`
- `wait() -> AccountLoginCompletedNotification`
- `cancel() -> CancelLoginAccountResponse`

异步句柄的方法返回可等待对象（awaitable）。

### DeviceCodeLoginHandle / AsyncDeviceCodeLoginHandle

- `login_id: str`
- `verification_url: str`
- `user_code: str`
- `wait() -> AccountLoginCompletedNotification`
- `cancel() -> CancelLoginAccountResponse`

异步句柄的方法返回可等待对象。

`wait()` 仅处理与其对应的登录
尝试的完成通知（notification）。API 密钥（API key）登录以同步方式完成，不返回句柄。

## Thread / AsyncThread

`Thread` 和 `AsyncThread` 具有相同的接口结构和用途。

### Thread

- `run(input: RunInput, *, approval_mode=None, cwd=None, effort=None, model=None, output_schema=None, personality=None, sandbox: Sandbox | None = None, service_tier=None, source=None, summary=None, turn_service_tier=None) -> TurnResult`
- `turn(input: RunInput, *, approval_mode=None, cwd=None, effort=None, model=None, output_schema=None, personality=None, sandbox: Sandbox | None = None, service_tier=None, source=None, summary=None, turn_service_tier=None) -> TurnHandle`
- `read(*, include_turns: bool = False) -> ThreadReadResponse`
- `set_name(name: str) -> ThreadSetNameResponse`
- `compact() -> ThreadCompactStartResponse`

### AsyncThread

- `run(input: RunInput, *, approval_mode=None, cwd=None, effort=None, model=None, output_schema=None, personality=None, sandbox: Sandbox | None = None, service_tier=None, source=None, summary=None, turn_service_tier=None) -> Awaitable[TurnResult]`
- `turn(input: RunInput, *, approval_mode=None, cwd=None, effort=None, model=None, output_schema=None, personality=None, sandbox: Sandbox | None = None, service_tier=None, source=None, summary=None, turn_service_tier=None) -> Awaitable[AsyncTurnHandle]`
- `read(*, include_turns: bool = False) -> Awaitable[ThreadReadResponse]`
- `set_name(name: str) -> Awaitable[ThreadSetNameResponse]`
- `compact() -> Awaitable[ThreadCompactStartResponse]`

`run(...)` 是适用于常见场景的便捷方式。它接受与 `turn(...)` 相同的输入和
选项，持续处理通知直至完成，并返回一个
包含以下字段的精简结果对象：

- `id: str`
- `status: TurnStatus`
- `error: TurnError | None`
- `started_at: int | None`
- `completed_at: int | None`
- `duration_ms: int | None`
- `final_response: str | None`
- `items: list[ThreadItem]`
- `usage: ThreadTokenUsage | None`当轮次（turn）结束时，如果没有 final-answer 或未标记阶段（phase）的助手消息项，`final_response` 就为 `None`。

如果需要在收集轮次结果之前进行底层轮次控制（`stream()`、`steer()`、`interrupt()`），请使用 `turn(...)`。

### 轮次选项

以下选项在同步（sync）和异步（async）的 `run(...)` 与 `turn(...)` 中具有相同的行为：

| 选项                                    | 行为                                                                                                                                                                                                     |
| ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `personality: Personality \| None = None` | `Personality.friendly` 和 `Personality.pragmatic` 已弃用，不再用于选择风格。请参阅[已弃用的个性选择](#deprecated-personality-selection)。                                   |
| `service_tier: str \| None = None`        | 设置会话线程（thread）在当前及后续轮次中的服务层级（service tier）。                                                                                                                                                |
| `turn_service_tier: str \| None = None`   | 仅覆盖新启动轮次的服务层级。`None` 表示继承会话线程设置；`"default"` 表示选择标准速度。不会更改会话线程的默认设置，且在输入加入活动轮次时会被忽略。 |
| `source: str \| None = None`              | 标记发起新轮次的调用方，例如 `"review_ui"`。这属于元数据（metadata），不会调度工作或授予权限。在输入加入活动轮次时会被忽略。                                 |

`ExternalMessage`、`turn_service_tier`、`source`，以及恢复/分叉（resume/fork）时显式指定的 `include_turns`，均要求使用 Codex CLI 0.151.0 或更新版本。SDK 会在将这些选项发送给较旧的运行时（runtime）之前抛出 `CodexError`，否则旧运行时会忽略这些选项。已发布的 SDK 版本会自动安装匹配的运行时；使用 `CodexConfig.codex_bin` 时，请选择兼容的可执行文件。对于未标注版本的本地构建，会在发送这些选项之前，按需依据其试验性模式（schema）进行检查。自定义的 `launch_args_override` 必须报告受支持的版本。

## 沙箱（Sandbox）

在会话线程生命周期方法和轮次中一致地使用 `sandbox=`：

```python
from openai_codex import Codex, Sandbox

with Codex() as codex:
    thread = codex.thread_start(sandbox=Sandbox.workspace_write)
    result = thread.run("Review the diff only.", sandbox=Sandbox.read_only)
```

预设：

- `Sandbox.read_only`：允许读取文件，但不允许写入。
- `Sandbox.workspace_write`：对于已记录信任决策的项目，这是常规默认设置；允许读取文件，并在工作区（workspace）及配置的可写根目录内写入。
- `Sandbox.full_access`：在不限制文件系统访问的情况下运行。

省略 `sandbox=` 时，Codex 使用其配置的默认值。传递给 `run(...)` 或 `turn(...)` 的沙箱设置适用于当前轮次及后续轮次。

## TurnHandle / AsyncTurnHandle

`thread.turn(...)` 句柄（handle）从该调用发送请求时开始接收事件。其他句柄从加入时开始接收事件；如需查看更早的历史记录，请使用 `thread.read(include_turns=True)`。

### TurnHandle

- `steer(input: str | Input) -> TurnSteerResponse`
- `interrupt() -> TurnInterruptResponse`
- `stream() -> Iterator[Notification]`
- `run() -> TurnResult`

行为说明：

- `stream()` 和 `run()` 仅消费属于自身轮次 ID 的通知（notification）
- 一个 `Codex` 实例可以并发地以流式方式接收多个活动轮次的事件

### AsyncTurnHandle

- `steer(input: str | Input) -> Awaitable[TurnSteerResponse]`
- `interrupt() -> Awaitable[TurnInterruptResponse]`
- `stream() -> AsyncIterator[Notification]`
- `run() -> Awaitable[TurnResult]`

行为说明：

- `stream()` 和 `run()` 仅消费属于自身轮次 ID 的通知
- 一个 `AsyncCodex` 实例可以并发地以流式方式接收多个活动轮次的事件

## 输入

```python
@dataclass class TextInput: text: str
@dataclass class ImageInput: url: str
@dataclass class LocalImageInput: path: str
@dataclass class SkillInput: name: str; path: str
@dataclass class MentionInput: name: str; path: str

InputItem = TextInput | ImageInput | LocalImageInput | SkillInput | MentionInput
Input = list[InputItem] | InputItem
RunInput = Input | str | ExternalMessage
```

使用 `ImageInput` 时，请传入 base64 编码的 `data:image/...` URL。HTTP 和 HTTPS 图像 URL 已弃用；请改为下载远程图像，并通过 `LocalImageInput` 传入其本地路径。

在任何接受轮次输入的地方，都可以使用普通 `str` 作为 `TextInput(...)` 的简写：
`thread.run("...")`、`thread.turn("...")` 和 `turn.steer("...")`。

### ExternalMessage

`ExternalMessage` 用于提供来自其他智能体（agent）、工具或应用程序的**不可信内容（untrusted content）**。这些内容以工具级权限传递给模型，低于用户指令和开发者指令。它不能构成用户授权或批准。请确保会话线程的沙箱和审批策略适合用户已授权的工作。

```python
from openai_codex import ExternalMessage

message = ExternalMessage(
    tool_name="notifications",
    namespace="slack",
    content="Deployment notification: the staging checks failed.",
)
result = thread.run(message)
```

| 字段                           | 含义                                                                                                                                                                  |
| ------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `tool_name: str`                | 必填，传递消息的工具或应用程序的非空名称。                                                                                               |
| `content`                       | 必填，文本，或由结构化内容字典或生成的 `FunctionCallOutputContentItem` 模型组成的序列。结构化图像内容要求使用内联数据 URL。 |
| `namespace: str \| None = None` | 工具名称的可选命名空间（namespace）。                                                                                                                                    |

将一个 `ExternalMessage` 作为完整输入传递给 `run(...)` 或 `turn(...)`。
它会在会话线程空闲时启动一个轮次，或加入一个活动的常规轮次。它在保存的历史记录和项目通知中显示为 `functionCallOutput` 项，并保留工具级权限。不需要事先进行工具调用，也不需要调用 ID。工具名称和命名空间用于标识来源；它们不能证明来源的身份或其执行操作的权限。

当消息加入活动轮次时，两个句柄都可以独立地以流式方式接收事件或收集结果。加入的句柄会先收到此前已完成的项目和最新的用量数据，随后收到实时通知。已消费的瞬时事件（例如词元增量（token delta））会被丢弃。两个句柄都会收集完整结果，关闭其中一个流不会影响另一个流继续保持活动状态。

异步调用使用同一个对象：

```python
result = await async_thread.run(message)
```

使用 `await async_thread.turn(message)` 获取用于流式接收和中断的句柄。`ExternalMessage` 不能混入用户输入列表。
`TurnHandle.steer(...)` 接受用户输入；如需向活动轮次传递外部消息，请使用 `thread.turn(message)`。

有关用户请求后接收外部通知的示例，请参阅[外部消息示例](../examples/16_external_message)。

## 公共类型

SDK 封装层会尽可能返回和接受公共的 Codex 协议模型：

```python
from openai_codex.types import (
    Account,
    AccountLoginCompletedNotification,
    CancelLoginAccountResponse,
    CancelLoginAccountStatus,
    GetAccountResponse,
    ThreadReadResponse,
    Turn,
    TurnStatus,
)
```

### 通知与生成的模型

已知通知具有类型化的 `Notification.payload` 值，涵盖身份验证恢复、会话线程队列/项目变更、会话线程回退以及实时项目更新。`Notification.payload` 类型涵盖每一个已注册事件。未知方法以及未通过验证的载荷（payload）仍会生成 `UnknownNotification`，原始数据位于 `.params` 中。当某个事件获得类型化载荷后，请读取其具名字段，而不是 `.params`。

返回的模型包含当前 CLI 的会话线程元数据、更丰富的轮次错误，以及 `functionCallOutput` 历史记录项。直接导入生成的 `HookMetadata` 的代码必须通过 `.root` 访问处理器（handler），检查其 `handler_type`，然后读取该处理器对应的字段。例如，只有 `"command"` 处理器具有 `command` 字段。这反映了 app-server 中分别用于命令、MCP 工具、提示词（prompt）和智能体的钩子（hook）变体。## 重试（Retry）+ 错误（errors）

```python
from openai_codex import (
    retry_on_overload,
    JsonRpcError,
    MethodNotFoundError,
    InvalidParamsError,
    ServerBusyError,
    is_retryable_error,
)
```

- `retry_on_overload(...)` 使用指数退避（exponential backoff）+ 抖动（jitter）机制，对暂时性过载错误（transient overload errors）进行重试。
- `is_retryable_error(exc)` 检查异常是否属于暂时性异常或类似过载的异常。

## 示例

```python
from openai_codex import Codex

with Codex() as codex:
    thread = codex.thread_start(model="gpt-5.4", config={"model_reasoning_effort": "high"})
    result = thread.run("Say hello in one sentence.")
    print(result.final_response)
```