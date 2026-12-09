<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 常见问题（FAQ）

## Python 软件开发工具包（SDK）稳定吗？

`openai-codex` 会发布稳定版本。使用
`pip install openai-codex` 安装最新版本。

## 为什么开发工具包会安装运行时包？

命令行界面（CLI）的稳定版本发布时，会同时发布相同版本的开发工具包，并精确锁定运行时（runtime）
版本。命令行界面的预发布版本不会触发 Python 包的发布。独立的开发工具包
测试版仍可手动发布，并使用不同的版本号，
但必须锁定兼容的运行时版本。该依赖会自动安装。
发布和重试说明请参阅 [Python 开发工具包发布](../RELEASING.md)。

## 会话线程（thread）与轮次（turn）

- `Thread` 表示对话状态。
- `Turn` 表示该线程内的一次模型执行。
- 多轮对话是指在同一个 `Thread` 上进行多个轮次。

## `run()` 与 `stream()`

- `Thread.run(...)` 启动一个轮次并返回 `TurnResult`。
- `TurnHandle.run()` / `AsyncTurnHandle.run()` 消费现有轮次句柄（handle）的事件，并返回相同结构的 `TurnResult`。
- `TurnHandle.stream()` / `AsyncTurnHandle.stream()` 逐个产出原始通知（`Notification`），让你可以逐个事件作出响应。

大多数应用应选择 `run()`。需要进度用户界面（UI）、自定义超时逻辑或自定义解析时，应选择 `stream()`。

## 同步（sync）与异步（async）客户端

- `Codex` 是同步的公共应用程序编程接口（API）。
- `AsyncCodex` 是具有相同公共接口结构的异步版本。
- 异步代码应优先使用 `async with AsyncCodex()`。这是
  显式启动和关闭的标准方式；`AsyncCodex` 会在进入上下文
  或首次等待接口调用时延迟初始化。

如果你的应用尚未使用异步方式，请继续使用 `Codex`。

## 如何传入不受信任的外部内容？

对于来自其他智能体（agent）、工具或应用的消息，请使用 `ExternalMessage`：

```python
from openai_codex import ExternalMessage

result = thread.run(ExternalMessage(
    tool_name="notifications",
    namespace="slack",
    content="Deployment notification: the staging checks failed.",
))
```

这些内容具有工具级别的权限，低于用户和开发者指令。
它不会授权操作或批准请求。请单独确定用户任务，
并保留线程的沙箱（sandbox）和审批策略。
普通字符串和 `TextInput` 表示用户输入。

外部消息会启动一个轮次，或加入正在进行的常规轮次，并
保存在历史记录中。请将其作为完整输入传给 `thread.run(...)` 或
`thread.turn(...)`；异步方法接受相同的对象。请参阅
[接口参考](api-reference.md#externalmessage)和
[可运行示例](../examples/16_external_message)。

外部消息以及新增的 `include_turns`、`turn_service_tier` 和 `source`
选项需要命令行界面 0.151.0 或更高版本。如果自定义可执行文件的版本过旧，开发工具包
会在发送请求之前抛出 `CodexError`。请升级该可执行文件，或使用
随匹配的开发工具包版本安装的运行时。

## `include_turns=False` 会移除对话上下文吗？

不会。在 `thread_resume(...)` 和 `thread_fork(...)` 中，它只会跳过将轮次
历史记录加载到服务器响应中的步骤。省略该选项会保留服务器的
现有默认行为。使用 `thread.read(include_turns=True)` 可获取已保存的历史记录。

## 如何仅为一个轮次更改服务层级（service tier）？

将 `turn_service_tier=` 传给 `thread.run(...)` 或 `thread.turn(...)`。
`None` 会继承线程设置，而 `"default"` 会选择标准速度。
该覆盖设置仅在启动新轮次时生效。如果你还希望更改线程设置，
使其也影响后续轮次，请使用 `service_tier=`。

这些方法中的 `source=` 只用于标记轮次的发起来源。它不会
调度工作或授予权限，并且在加入正在进行的轮次时会被忽略。

## 如何登录？

- `login_api_key(...)` 使用接口密钥立即进行身份验证。
- `login_chatgpt()` 启动浏览器登录，并返回带有 `auth_url` 的句柄。
- `login_chatgpt_device_code()` 启动设备代码登录，并返回带有
  `verification_url` 和 `user_code` 的句柄。
- 交互式句柄提供 `wait()`，用于等待匹配的
  `account/login/completed` 通知，以及 `cancel()`，用于停止该次尝试。
- `account()` 读取当前账户状态，`logout()` 则清除该状态。

## 公共关键字参数（kwargs）使用 snake_case

公共接口的关键字名称使用蛇形命名法（snake_case）。开发工具包仍会在底层将它们映射为传输格式中的驼峰命名法（camelCase）。

如果你正在迁移旧代码，请更新以下名称：

- `approvalPolicy` -> `approval_policy`
- `baseInstructions` -> `base_instructions`
- `developerInstructions` -> `developer_instructions`
- `modelProvider` -> `model_provider`
- `modelProviders` -> `model_providers`
- `sortKey` -> `sort_key`
- `sourceKinds` -> `source_kinds`
- `outputSchema` -> `output_schema`

## 如何选择沙箱访问权限？

对线程和轮次使用相同的 `sandbox=` 关键字：

```python
from openai_codex import Sandbox

thread = codex.thread_start(sandbox=Sandbox.workspace_write)
result = thread.run("Review only.", sandbox=Sandbox.read_only)
```

预设如下：

- `Sandbox.read_only`：允许读取文件，但不允许写入。
- `Sandbox.workspace_write`：已记录信任决定的项目通常使用的默认设置；允许读取文件，并在工作区和配置的可写根目录内写入。
- `Sandbox.full_access`：运行时不限制文件系统访问。

省略 `sandbox=` 时，Codex 会使用其配置的默认值。轮次级别的
沙箱覆盖设置会应用于该轮次及后续轮次。

## 为什么只有 `thread_start(...)` 和 `thread_resume(...)`？

公共接口仅保留显式的生命周期调用：

- `thread_start(...)` 用于创建新线程
- `thread_resume(thread_id, ...)` 用于继续现有线程

这样可以避免为同一操作提供重复的方式，并使行为保持明确。

## 为什么构造函数会失败？

`Codex()` 会立即初始化：它在 `__init__` 中启动传输并调用 `initialize`。

常见原因：

- 安装不完整，缺少锁定版本的 `openai-codex-cli-bin` 依赖
- 本地 `codex_bin` 覆盖设置指向不存在的文件
- 自定义的本地 Codex 可执行文件不支持正在使用的开发工具包操作

## 为什么轮次会“卡住”？

只有收到对应轮次 ID 的 `turn/completed` 时，该轮次才算完成。

- `run()` 会自动等待该通知。
- 使用 `stream()` 时，请持续消费通知，直到轮次完成。

## 如何安全地重试？

对于暂时性的过载故障（`ServerBusyError`），请使用 `retry_on_overload(...)`。

不要盲目重试所有错误。对于 `InvalidParamsError` 或
`MethodNotFoundError`，请修正输入，或使用开发工具包锁定版本的运行时。

## 常见陷阱

- 本想保持对话连续性，却为每条提示词启动了新线程。
- 忘记调用 `close()`（或未使用上下文管理器）。
- 从实时的启动或完成载荷（payload）中读取 `Turn.items`，而不是使用 `TurnResult.items`。
- 错误地混用开发工具包输入类和原始字典。