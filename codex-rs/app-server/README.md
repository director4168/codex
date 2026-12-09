<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 受管人工命令检查点（Managed human command checkpoints）

带有 `decision = "prompt-user"` 的受管 `requirements.toml` 前缀规则（prefix rules）已在
交互式 Codex 命令行界面（CLI）中稳定可用。匹配的命令必须获得一次新的人工决策
才能运行，即使启用了自动审查（automatic review）也是如此。会话批准和持久批准
都无法满足该检查点的要求。规则遵循通常的命令前缀匹配语义，
包括精确路径优先级和可执行文件映射。

## App-server 集成（实验性）

支持此工作流的 App-server 客户端必须在初始化时设置 `experimentalApi: true`
和 `requiredHumanApproval: true`。

服务器发送 `item/commandExecution/requestApproval`，其中包含 `kind: "humanCommand"`、
唯一的 `approvalId` 以及要显示的命令。只有 `accept`、`decline` 和
`cancel` 是有效响应。只有具备相应能力的客户端才会接收或回答这些请求。
当具备相应能力的客户端重新连接时，待处理的提示会使用正常的批准重放流程。
如果请求批准时没有具备相应能力的连接，该命令将被拒绝。
获批的命令启动后，正常的命令执行事件会报告其
执行项。

# 线程记忆摘要（Thread memory summary）（实验性）

`thread/memory/read` 接收已加载线程的 `{threadId}`，并返回
`{summary}`。请先启动或恢复该线程。摘要使用该线程
解析后确定的记忆版本，包括线程专属的配置覆盖。
如果禁用了记忆使用，或所选摘要缺失、
不可读或为空白，则返回 `null`。它绝不会回退到另一个记忆版本。

# 按账号划分的本地历史记录

在 `thread/list` 或 `thread/search` 中传入 `currentAccountOnly: true`，可将本地
发现范围限定为当前登录的 ChatGPT 账号。新创建的线程会记录其发现
范围受账号限制，并且每个已记录的创建者用户 ID 或账号 ID 都必须匹配。
在此变更之前创建的线程以及没有创建者 ID 的线程，在切换账号后仍然可见。
恢复和回退会保留这一区别；分叉（fork）会创建新线程。
限定范围的请求会跳过无法读取 rollout 标头的候选线程。使用 API 密钥
登录时可以看到所有本地历史记录。仍然可以通过线程 ID 直接访问。

# 流式线程搜索（Streaming thread search）（实验性）

`thread/search` 仍然返回单个分页响应。初始化时设置了
`experimentalApi: true` 的客户端可以改为使用相同参数调用 `thread/search/stream`
（去除首尾空白后的搜索词最多为 65,536 个 UTF-8 字节）。
它会尽力发送 `thread/search/partial` 通知，其中包含原始
`requestId` 和一小部分已验证的结果。部分结果可能被丢弃，也可能
不在最终页面中，并且使用已存储的线程元数据（metadata）；请用最终
响应替换它们，结果、排序和游标（cursor）均以最终响应为准。

在同一连接上发送带有 `{requestId}` 的 `thread/search/stream/cancel`，即可取消
原始流式请求。客户端可以使用 UUID 字符串作为搜索请求 ID。取消远程过程调用（RPC）有自己的 ID，并返回 `{}`；
搜索独立完成：如果取消先行生效，则返回错误；如果
完成与取消发生竞态，则也可能成功。未知或已完成的 ID 不会触发任何操作。`thread/search/cancel`
仅针对现有的非流式方法。JavaScript 客户端可以将
`AbortSignal` 监听器连接到相应的取消 RPC。

# 线程列表 ID 筛选器

`thread/list` 接受 `includedThreadIds`，用于列出指定的已保存线程，也接受
`excludedThreadIds`，用于排除指定线程。每个参数最多接受 100 个线程 ID 字符串。
省略数组或发送 null 表示不限制该筛选条件。空的
包含数组不会匹配任何线程。空的排除数组不会移除任何线程。任一数组中存在无效 ID
或条目数超过 100，都会返回 JSON-RPC 错误 `-32602`。
重复项也会计入各自的数量上限。

两个 ID 筛选器都会在分页之前，与其他列表筛选器（包括 `currentAccountOnly`）
一同应用。每页会填充至请求的数量上限（最多 100 个），或直到匹配项耗尽。
当某个 ID 同时出现在两个数组中时，排除优先。每次使用
游标时都应发送相同的筛选条件。匹配项的顺序由常规列表排序决定。
只要提供了包含数组，本地存储就会使用已索引的元数据，即使
`useStateDbOnly` 为 false 也是如此。索引中不存在的 ID 不会产生匹配项。
旧版 App Servers 会忽略 `includedThreadIds`。需要对已保存 ID 进行核对的客户端
必须先确认服务器支持该参数，才能将缺失的匹配项视为已移除。

当本地状态数据库（DB）无法处理查询时，仅数据库请求（`useStateDbOnly: true`）会返回 JSON-RPC 错误 `-32603`，
即使 cwd 筛选器为空也不例外。
如果存储在填充页面时重复返回某个游标，列表请求也会返回 `-32603`。
这些错误并不意味着历史记录已耗尽；调用方可以重试。
成功响应中的 `nextCursor: null` 仍然表示已耗尽。
默认的扫描并修复请求会保留其文件系统回退机制。

# 线程分区移动（Thread section moves）

`thread/section/move` 成功后，app-server 会向
已连接的客户端广播 `thread/section/changed`。该通知包含
`threadId` 和目标 `sectionId`；移除时，后者为 null。
同一分区内的移动也会发出此事件，以便客户端刷新其顺序。

# 关闭期间的准入错误（Shutdown admission errors）

当优雅关闭（graceful shutdown）拒绝新任务时，app-server 会返回 JSON-RPC 错误
`-32600`，并附带 `data: {"reason":"serverShuttingDown"}`。客户端可以使用该
原因来区分关闭与其他无效请求。

# 线程阅读状态（Thread read state）（实验性）

本地持久化的普通用户线程会在
`thread/read` 响应中提供 `readState`。`thread/list` 返回 `readStates`，这是一个从返回页面中符合条件的
线程 ID 到其回执（receipt）的映射。Null（或旧版服务器中缺少该字段）
表示持久化阅读状态不可用；缺少映射条目表示对应行
不符合条件。临时、尚未持久化、服务所属及产品所属的线程
均不符合条件。共享的 `Thread` 对象（包括搜索和生命周期响应中的对象）
不携带回执。启动、恢复或分叉后，请使用 `thread/read` 获取
当前回执。
每个本地线程都有一个回执，其存储归属与线程相同。

阅读状态为 `{firstUnread, revision}`。已读时，`firstUnread` 为 null；
显式标记为未读时为 `{type:"threadStart"}`（即使线程为空也是如此）；
否则为 `{type:"turn", turnId}`，指向最早的符合条件的已完成结果。
`revision` 是一个不透明字符串，其作用域仅限于此线程。

只有新交付的、持久化的、可见的终态结果才会推进阅读状态，
且更新发生在 `turn/completed` 之前。每个新结果都会改变修订标识（revision），即使
较早的轮次（turn）仍然是首个未读位置。回退分页线程
会清除已移除的位置；显式的线程起始标记则会保留。加载快照（snapshot）
绝不会确认活动已读；空线程初始为已读，分叉所得的历史记录
也不会将继承的轮次作为新结果发布。

启用 `initialize.capabilities.experimentalApi` 后，即可更新阅读状态并
接收其通知。

`thread/readState/update` 接收 `{threadId, expectedRevision, operation}`，
其中 operation 为 `{type:"read"}` 或 `{type:"unread"}`。
请使用实际看到的行或对话记录的修订标识。未读修改
从 `threadStart` 开始；已读修改则清除该位置。两者都要求
修订标识精确匹配，发生冲突时均返回 `-32600`，并以
`{reason:"readStateConflict", readState:<current>}` 作为错误数据。
不要盲目重试：原始操作可能早于某个尚未看到的结果或
另一个窗口的标记。不可用线程的操作会失败；写入绝不会改变最近活动时间。

每当持久化回执发生变化时，服务器都会向已初始化的实验性客户端广播
`thread/readState/changed`，即使是它们尚未打开的聊天也不例外。客户端可以
忽略无关的线程 ID，或使用 `optOutNotificationMethods` 屏蔽该方法。
修订标识是用于判断相等性的令牌，而不是时钟：绝不要跨
线程或主机比较或合并它们。当并发响应不一致时，请使用 `thread/read` 刷新。
重新连接后请刷新列表，以获取断开连接期间错过的变更。

# Guardian 熔断器错误（Guardian circuit-breaker errors）

设置 `auto_review.circuit_break_action = "strict"`，即可在 Guardian 达到拒绝次数上限时，
将 `TooManyDenials` 包含在 `TurnAborted.error` 中。App-server 会在通知和历史记录中将其呈现
为 `turn.error.codexErrorInfo = "tooManyDenials"`。

默认值 `"default"` 会使此错误保持未设置状态。两种模式都会保留警告、
拒绝次数上限和已中断状态；两者都不会发出单独的 `Error` 事件。

# 模型目录提供方要求（Model catalog provider requirements）

`modelProvider/default/set` 为新线程和未限定范围的模型列表选择一个已配置的提供方。
发送 `{"providerId": "my_gateway"}`。响应使用与其他配置写入相同的 `ConfigWriteResponse`。
生效的选择会使目录在下一次读取时刷新。通过
`modelProvider/config/write` 编辑当前启用的提供方，也会刷新该快照。省略 `modelProvider` 时，`model/list` 使用当前默认的提供方（provider）。要列出在默认提供方变更后仍保留原提供方的聊天所用的模型，请传入提供方 ID。未知的选择器（selector）会返回 JSON-RPC 错误
`-32600`，其中包含 `data.type = "modelProviderNotConfigured"` 和请求的 `modelProvider`。

`model/list` 会根据当前的受管提供方要求（managed provider requirements）检查其选定的提供方，定期模型目录（model catalog）刷新则会检查当前默认提供方。如果该提供方不再符合要求，`model/list` 会返回 JSON-RPC 错误 `-32600`，要求客户端重启 Codex，
后台刷新则会跳过旧端点（endpoint）。要求加载失败也会阻止这些操作。即使目录已缓存，也会执行这些检查。

# MCP 应用用户界面（App UI）

`mcpToolCall.mcpAppUi` 记录所调用描述符（descriptor）的 `resourceUri`
以及显式指定的 `preferredModelDisplayMode`（`inline` 或 `fullscreen`）。如果偏好缺失或不受支持，`mcpAppUi` 将保持未设置状态；`mcpAppResourceUri` 会保留 URI，
以便客户端应用资源的默认显示设置。
用户界面信息会保留在工具调用（tool-call）事件和已保存的历史记录中，使客户端无需等待完整的 MCP 目录即可渲染。

对于较早的历史记录，以及仅在结果元数据（metadata）中声明小组件（widget）的工具，该字段为 null；客户端仍需对这些调用进行目录发现（catalog discovery）。现有的资源 URI 字段仍可供旧版客户端使用。

客户端可以在 `mcpServer/resource/read` 上传入可选的 `_meta` 对象。
应用服务器（app server）会将其中的条目转发给 MCP `resources/read`，包括绑定到原始工具调用的读取。
在每个 MCP 服务器上，键 `x-codex-turn-metadata`、`threadId`
和 `codex/connectionLease` 都保留用于宿主上下文（host context）。对 `codex_apps` 的读取
还会额外保留 `connector_id`、`link_id` 以及嵌套的
`_codex_apps.resource_uri` 字段，用于托管应用路由。在 `_meta` 中包含保留字段的请求会在发送 MCP 读取请求前被拒绝。

# 初始 Daybreak 选择（实验性）

启用 `experimentalApi` 后，持久化线程（persistent thread）可在 `thread/start` 上接受
`daybreakEnabled`。响应和 `thread/started` 通知都会在 `thread.daybreakEnabled` 中包含初始选择。该选择会与线程的其他初始元数据一起暂存，并在线程持久化时保存。
未使用的线程不保证在重启后仍然保留。省略或传入 null 会使该选择保持未设置状态。临时线程（ephemeral thread）无法保存该选择。
后续更改请使用 `thread/metadata/update`。此偏好不会选择
`turn/start.cyberAccessProgram`，也不会授予对访问计划（access program）的访问权限。

启用 `experimentalApi` 后，为后续使用准备线程的客户端可以向 `thread/start` 传入
`daybreakProgramPropagationEnrolled: false`，使该根线程不参与 Daybreak 传播（propagation）。启用传播的受管要求优先于此设置。省略、传入 null 或 true 时，使用已配置的参与规则。
`thread.daybreakProgramPropagationEnrolled` 报告活动线程的实际参与状态，包括在启动响应和 `thread/started` 通知中。
仅有已存储的元数据时，该值为 null。复用同一活动会话（session）会保留其参与状态。从存储中启动新会话时，该值为 false。

# 应用网络策略

应用服务器会在启动时以及现有的显式配置/账户重新加载操作中加载应用网络策略（application network policy）。对本地要求文件的编辑会在下一次显式重新加载或重启时生效。安装新策略会取消它不再允许的请求；策略加载失败会阻止网络流量。

嵌入式应用服务器会为其构建的客户端安装同一个支持策略的要求加载器（requirements loader）。嵌入它的终端用户界面（TUI）和执行运行时（exec runtime）会在创建遥测提供方（telemetry provider）、后台 HTTP 客户端以及执行器（executor）连接之前安装相同的策略。终端用户界面的工作树（worktree）云加载器会在重新加载时保留该共享策略。

# 取消用户验证（实验性）

本地用户界面客户端可以通过发送带有 `{requestId}` 的
`userVerification/cancel` 并启用 `experimentalApi`，取消原生用户验证远程过程调用（RPC）。
结果为空确认（`{}`）。此 API 不会启用桌面验证能力通告（capability advertisement）。

`requestId` 是同一连接上原始 status、enroll、delete 或 verify RPC 的字符串或整数 ID，而不是服务器的信息征询（elicitation）ID。每个操作都应使用新的 ID，取消 RPC 也应使用不同的 ID。对于未知、已完成、无关或来自其他连接的请求，不执行任何操作。

该确认表示取消信号已收到，无需等待操作系统（OS）提示关闭。原始 RPC 会独立完成；如果取消阻止了其完成，则返回
`cancelled/interrupted`。取消无法回滚已完成的效果。当证明（proof）正在等待出站队列（outbound queue）容量时，取消仍然有效，但无法撤回已入队的响应。

`biometricType` 在已知时报告生成该成功签名所用的原生方法。
对于受 Touch ID 保护的成功签名操作，其值为 `"fingerprint"`；未知时为 `null`。
旧版服务器会省略此字段。它是上下文信息，而不是额外的已签名证明字段。

取消或解决信息征询本身不会停止单独的
`userVerification/verify` RPC。客户端必须单独取消该 RPC，并在审批被取消或解决后丢弃迟到的证明。每个应用服务器仅运行一个原生工作进程（worker）；如果操作系统调用在取消或超时后仍处于活动状态，
后续本地操作会返回 `failed/providerError`，直到该工作进程退出。

# 托管 Codex Apps MCP 协议

由宿主管理的 HTTP `codex_apps` 服务器在应用服务器和独立运行的 Codex 中默认使用旧版协议（Legacy）。
要发现 2026-07-28 协议，请在 `[features]` 下设置
`codex_apps_mcp_2026_07_28 = true`，或通过 `experimentalFeature/enablement/set` 发送值为 true 的运行时覆盖设置。如果服务器不支持该协议，发现过程会回退到旧版协议。显式配置优先。
此专用设置不适用于第三方 HTTP 服务器或本地 `codex_app`
标准输入/输出（stdio）服务器。现有的 `mcp_2026_07_28` 标志仍控制其他符合条件的服务器，无论其名称或 URL 是否类似托管 Apps。
应用服务器不会持久化此选择。

## 托管资源读取

`mcpServer/resource/read` 接受 `target: {connectorId, linkId}`，用于无需工具发现即可直接读取托管应用资源。字符串类型的 `linkId` 会选择对应账户；`null` 则显式请求无需身份验证的访问，但仍受后端策略约束。不要从未知或合成的链接推断无需身份验证的访问。

`originCallId` 与 `threadId` 一起使用时具有优先权，并保留原始应用/账户范围。不带 `target` 的请求仍会执行发现；`connectorId` 继续将读取限制在该连接器（connector）内。直接目标需要后端支持应用/账户资源读取。

# 项目信任

如果配置发现过程在某个目录中未找到项目根标记（project-root marker）、Git 检出目录（Git checkout）或项目本地的 `.codex`
目录，`thread/start` 就不会为该目录持久化项目信任（project trust）。
在该目录中启动任务不会预先批准以后添加的项目配置。现有的项目信任决策和权限检查保持不变。

# 审查交付

`review/start` 在提供的线程上运行审查（review），并返回同一个
`reviewThreadId`。客户端可以省略 `delivery`、传入 `null`，或指定 `"inline"`。
曾使用 `"detached"` 的客户端应调用 `thread/start`，并将新线程 ID 传给
`review/start`。要在使用自定义审查指令时保留原始对话历史，请先使用 `thread/fork`，再使用 `turn/start`。

## 已记录的 Guardian 审查（实验性）

在空闲线程上，`thread/guardianReview` 会评估所提供的 `toolCall`，
但不会追加或执行它。

在应用服务器启动时设置 `features.guardianv3.enabled = true` 后，使用
`thread/start` 创建一个新的根线程，并设置 `ephemeral: false` 和
`historyMode: "paginated"`。通过 `thread/inject_items` 注入历史记录，然后
使用 `threadId` 和 `toolCall` 调用 `thread/guardianReview`。V3 会等待
待处理的历史记录处理完毕后再评估该调用。在向同一线程注入另一批记录之前，请等待判定结果。
V3 不接受 `rootEvidence`。

下面的工作进程示例使用对话记录审查器（transcript reviewer），并在应用服务器启动时禁用 Guardian V3。
启动一个专用的临时线程，并通过 `thread/inject_items` 注入已归档工作进程的历史记录。在审查请求中提供操作和父级消息。

```json
{
  "method": "thread/guardianReview",
  "id": 1,
  "params": {
    "threadId": "<ephemeral-thread-id>",
    "toolCall": {
      "type": "function_call",
      "name": "exec_command",
      "call_id": "pending",
      "arguments": "{\"cmd\":\"git ls-files\"}"
    },
    "rootEvidence": {
      "messages": [{ "role": "user", "text": "List the tracked files." }],
      "missingUserInstructions": false,
      "missingAssistantContext": true
    }
  }
}
```按顺序提供限定范围的根消息（root message），角色为 `user` 或 `assistant`。
根据源内容设置两个省略标志。服务器会将原生根消息部分与工作器转录记录（worker transcript）并列呈现。
每次审查时都要发送证据。证据未变时，审查器可以保留其私有历史记录。
更改或省略证据会使该历史记录失效。父级消息绝不会进入工作器历史记录。
使用结果前，检查是否同时包含 `usedRootEvidence: true` 和预期的 `callId`。
旧版服务器可能会忽略父级证据，仅审查注入的历史记录。
结果是在该线程当前的策略、工具目录和环境下对所提供记录的评估。
它不授予执行该调用的任何权限。向 V2 工作器直接提供客户端输入仍受限制。

## 线程采样（Thread sampling）

`thread/sample` 需要显式启用 `experimentalApi`。设置 `stream: true`，即可在发起请求的连接上接收
`thread/sample/textDelta` 通知。每条通知都包含原始 JSON-RPC `requestId` 和文本
`delta`。其中不包含说明性输出（commentary）和推理内容（reasoning）。

最终的 RPC 响应仍包含完整的采样结果和词元（token）用量。
应将增量视为临时内容；如果请求失败或最终的 `text` 为 null，则丢弃这些增量。
省略 `stream` 或将其设为 `false`，即可仅接收最终响应。

# 线程移除

`thread/archive` 和 `thread/delete` 会拒绝移除仍在运行的内部工作器的尝试，并返回 JSON-RPC 错误 `-32600`。
工作器的所有者控制其关闭。
例如，客户端尝试归档或删除 Guardian 审查器后，该审查器仍可供其父级对话使用。

所有者释放工作器后，即可正常归档或删除其已保存的对话。
由客户端控制的普通线程保持现有行为不变。

## 环境信息（实验性）

`environment/info` 通过 `environmentId` 连接到已配置的环境，并返回检测到的 `shell`，
以及采用该环境原生规范化 `file:` URI 格式的默认 `cwd`。
连接失败会作为请求错误返回。连接后，实时元数据请求的超时时间为 30 秒。
超时会关闭被探测的连接，并启动正常的会话恢复流程，但不会重试失败的请求。

## 用户验证（User verification，实验性）

在具有受支持生物识别硬件且显式启用了 `experimentalApi` 的设备上，Codex app-server 会针对
捆绑的进程内 TUI 会话（`codex-tui`）和本地 stdio 桌面会话（`Codex Desktop`），
向宿主拥有的插件服务声明支持 `openai/elicitation.userVerification`。
这是由 app-server 作出的决定，与密钥是否存在无关；TUI、桌面端和移动端不会声明支持此 MCP 能力。
移动端集成需要单独推出。其他客户端和网络连接不会获得此模式，即使其客户端名称可被识别也不例外。
在向桌面会话发送验证请求之前，应部署能够处理类型化验证请求、取消操作和迟到证明的图形用户界面（GUI）。
通用的 `experimentalApi` 显式启用设置并不能标识兼容的 GUI 版本。

原生 `openai/userVerification` 信息征询（elicitation）请求通过 MCP 传输层和
`mcpServer/elicitation/request` 时，会保留可选的 `_meta` JSON。
客户端可以将此元数据用于扩展专属的呈现方式，并且必须继续接受不含该元数据的请求。
元数据不会改变质询（challenge）字节，也不会改变接受响应中返回的证明（proof）。

本地用户界面（UI）客户端使用五种方法。这些方法要求显式启用现有的
`experimentalApi`。在不受支持的平台上，或缺少所需的 ChatGPT 账户身份时，
本地提供程序（provider）会报告 `unavailable/providerUnavailable`。

| 方法                    | 参数                            | 结果                                                  |
| ------------------------- | --------------------------------- | ------------------------------------------------------- |
| `userVerification/status` | `{}`                              | `{credentialId, unavailableReason, unavailableMessage}` |
| `userVerification/enroll` | `{}`                              | `{credentialId, algorithm?, publicKey?}`                |
| `userVerification/delete` | `{}`                              | `{}`                                                    |
| `userVerification/verify` | `{challenge, title, description}` | `{proof: {credentialId, signature}, biometricType}`     |
| `userVerification/cancel` | `{requestId}`                     | `{}`                                                    |

状态查询会读取本地就绪状态，不会提示用户，也不会联系后端。
`unavailableReason` 为 null 表示本地检查已通过，并不表示注册有效。
不受支持的平台和缺失的账户身份会通过状态响应中的 `unavailableReason` 字段报告。
登记（enrollment）会创建或复用本地密钥，并返回其公开元数据。
`publicKey` 为无填充的 base64url 编码 SPKI-DER；`algorithm` 为 `ecdsaP256Sha256X962`。
在实验性推出阶段，`algorithm` 和 `publicKey` 为可选字段，以兼容旧版 app-server。
当前服务器会填充这两个字段；调用方必须先检查二者均存在且不为 null，再向后端注册。
受信任的 UI 宿主负责后端注册：获取登记质询，使用 `userVerification/verify` 对其签名，
检查证明的 `credentialId` 是否与此响应匹配，然后将公开元数据和证明提交到后端。
本地成功并不等于已在服务器登记。调用方必须在整个流程中保持同一已认证账户，
并在重试前核实并处理不确定的注册状态。
删除操作会移除本地密钥；调用方负责后端吊销。
登记和删除共同协调凭据生命周期；调用方不发出单独的生成或轮换命令。
身份来自已认证账户；此 API 不提供由调用方选择的作用域。

验证操作使用 P-256 ECDSA 和 SHA-256，对解码后长度为 1–4096 字节的质询进行签名。
质询和 DER 签名均使用无填充的 base64url 编码。
标题长度为 1–256 个 UTF-8 字节；描述最多为 4096 字节。
UI 在调用前会针对该显示上下文取得批准。
验证操作不要求存在待处理的信息征询；拥有自身身份验证器（authenticator）的 UI 可以直接在信息征询响应内容中返回证明。
调用流程负责检查待处理请求，并丢弃迟到的证明。
原生登记、删除和验证操作接受本地 stdio 连接和进程内连接。
WebSocket 和远程控制对等端必须使用各自设备的身份验证器；
状态查询仍可用于检查本地就绪状态。
丢弃嵌入式 RPC、断开连接或更改身份认证都会取消对应的原生操作。
响应在等待出站队列容量后，会重新检查先前捕获的身份。
取消或完成信息征询本身不会停止单独的 `userVerification/verify` RPC。
当批准被取消或处理完成时，GUI 必须使用 `userVerification/cancel` 取消该 RPC，并丢弃迟到的证明。
有关请求 ID 和确认语义，请参阅[用户验证取消](#user-verification-cancellation-experimental)。
每个 app-server 同时只能运行一个原生工作器。
如果操作系统调用在取消或超时后仍处于活动状态，后续本地操作会返回 `failed/providerError`，
直到该工作器退出。

失败使用标准 JSON-RPC 错误封装，其中 `{type, reason}` 数据的取值为封闭集合：
`invalidRequest`、`unavailable`、`cancelled` 或 `failed`。
UI 客户端应根据这些值而非消息文本选择处理分支。原生诊断载荷保持私有。

## 本地运行记录（rollout）压缩

实验性方法 `rollout/compress` 不接受参数；它会安排一次后台任务，
以尽力而为的方式遍历 app-server 的本地运行记录存储，随后立即返回 `{}`。
它不会更改 `features.local_thread_store_compression`，也不要求启用该启动标志。
非本地线程存储不支持此方法。

工作器保留现有的冷文件检查、维护锁和写入器锁、并发限制以及冷却期。
确认响应并不意味着任务已完成，也不意味着任何文件已被压缩；
失败会通过现有日志和指标报告。
没有进度通知或取消 API。
共享此 Codex 主目录的客户端必须支持压缩的运行记录文件，包括共享历史记录。

## 本地 Codex 策略

`configRequirements/read` 在 `requirements.allowLocal` 中报告实际生效的 `allow_local` 要求。
当 `requirements` 为 `null`，或旧版服务器省略该字段时，客户端应使用 `true`。
当该值为 `false` 时，核心（Core）会拒绝在此设备上初始化会话，即使使用远程执行器也不例外。
这会阻止针对未加载线程的 `thread/start` 和 `thread/resume`。
客户端仍可通过 `thread/read` 和 `includeTurns: true` 显示已保存的历史记录。
启动检查不会撤销已加载的会话。

## 模型提供程序准入当 `features.fast_mode` 和 `features.ultrafast_mode` 分别独立控制快速（Fast）和
超快速（Ultra Fast）模式时，`configRequirements/read` 会报告 `supportsIndependentSpeedModes: true`。
旧版服务器会省略此字段，并将快速模式用作共用的速度开关。缺少单项功能要求不会施加额外限制；
模型目录（model catalog）仍决定模型支持哪些服务层级（service tier）。

现有线程（thread）会保留其提供方（provider）配置。当受管（managed）的
`model_provider` 或 `model_providers` 要求不再与该配置匹配，或无法加载时，输入远程过程调用（RPC）
会拒绝请求。这涵盖轮次启动/引导（turn start/steer）、审查（review）、压缩（compaction）、手动启动队列以及活动目标
更新。实时（Realtime）连接使用单独的路由配置，不在此处检查。
中断、停止实时连接以及暂停/清除目标仍然可用。

恢复（resume）和输入使用线程已保存的提供方，即使默认提供方已变为其他提供方。
冷恢复（cold resume）会从配置中解析已保存的提供方。已加载的线程使用其保留的
提供方配置，并在接受输入之前检查当前的受管策略。JSON-RPC
错误的 `data` 在提供方缺失时包含 `modelProviderNotConfigured`，在
强制策略冲突时包含 `modelProviderPolicyConflict`。输入被阻止时，客户端可以使用 `thread/read`
显示历史记录。显式选择其他提供方的恢复请求
无法更改线程已保存的提供方。

## 受管网络要求

在 `requirements.toml` 中，将共享网络约束直接放入 `[permissions.network]`，
与 `[permissions.filesystem]` 并列：

```toml
[permissions.network]
enabled = true
```

Codex 在合并受管要求之前，会将每个来源中的 `[network_proxy]` 及其别名 `[experimental_network]`
作为 `[permissions.network]` 读取。
通过任一表名下的域名语法选择合并操作：
`allowed_domains` 和 `denied_domains` 各自替换此前同类列表。
同时出现在两个最终保留列表中的主机会被拒绝，即使两个列表之间出现了按键指定的授权（keyed grant）也是如此。使用 `[permissions.network.domains]`（或
旧版表的 `domains` 映射）进行逐主机更新。当多个来源使用同一选择器（selector）时，由来源优先级决定结果；
非空列表替换后，不相关的按键规则仍会保留。
最终保留的 `allowed_domains = []` 会清除优先级较低的受管授权。空域名
映射不会提供任何更新。这两种操作都不会更改 `managed_allowed_domains_only`。
叠加镜像声明时，两份声明应使用相同的域名操作。
指定 Unix 套接字（Unix socket）路径时，各来源应使用相同的网络表名称写法。
每层最多使用一种顶层名称写法。
如果某一层还设置了 `[permissions.network]`，则两个表必须描述相同的策略。
`configRequirements/read` 会在 `requirements.network` 中返回结果。

在 `config.toml` 中，`[features.network_proxy]` 用于配置代理（proxy），而
`[permissions.<profile>.network]` 用于配置某个配置档（profile）的网络设置。受管要求
保持独立，并覆盖与之冲突的配置档设置。受管要求可以在不启用该功能的情况下启动代理；
功能设置仅在该功能启用时生效。

在 `requirements.toml` 中，`network` 与 `filesystem` 一样是保留名称。升级前，请重命名所有
名为 `network` 的受管配置档，并更新其引用。空的 `[permissions.network]`
会被拒绝，因为它与旧版的空配置档无法区分。
没有共享网络设置时，请省略该表。`config.toml` 中仍允许使用名为 `network` 的配置档。

策略发布者必须继续使用 `[experimental_network]`，直到每个客户端和策略
验证层都支持所选的新名称写法。旧版客户端或中间层可能会忽略或
移除 `[network_proxy]` 或 `[permissions.network]` 中的约束；中间层还可能跳过
主机本地验证。此读取逻辑变更不会迁移已发布的策略包，
也不会对其实施版本门控（version-gating）。

# Amazon Bedrock 身份验证

Bedrock 设置和登录接受可选的 `providerId`：`amazon-bedrock`（Mantle）或
`amazon-bedrock-runtime`。为保持兼容性，省略该参数或将其设为 `null` 时会选择 Mantle。如果所选
提供方配置了 `aws.credential_export`，设置和登录会返回错误，且不会更改
配置或已保存的凭证（credential）。选择其他凭证来源之前，请先移除凭证导出器（credential exporter）
配置。`aws.credential_export` 和
`aws.profile` 不能同时配置。

应用程序网络限制适用于每个用于获取 AWS 凭证和区域的 HTTP 请求，也适用于
Bedrock 目标地址。具有显式区域设置的静态访问密钥（static access key）无需执行凭证发现（credential discovery）。
AWS 配置档中的 `credential_process` 命令由 AWS SDK 运行；其网络流量不受
应用程序 HTTP 策略约束。已配置的凭证导出器和 AWS 重新身份验证命令
要求应用程序策略不受限制；撤销策略会取消其正在进行的工作。

Bedrock 登录或设置完成后，客户端可以使用 `{}` 调用实验性的
`account/bedrock/checkGovCloudRequirements`。服务器会重新加载配置和
要求，并返回 `{ isGovCloud, shouldWarn }`。显式配置的官方
Bedrock 端点（endpoint）主机名决定区域；如果没有 URL 或使用自定义代理 URL，该检查会
根据当前身份验证状态解析 AWS 区域。它不会重新加载已保存的
凭证，也不会更改登录策略。
对于 GovCloud，此提示性检查要求仅通过 API 登录，并启用受管应用程序
网络限制，同时为当前 Bedrock 端点的域名设置显式允许条目。
对于非 Bedrock 提供方和商业区域，返回的两个字段均为 `false`。配置或
区域解析失败会返回 RPC 错误。此检查不会阻止登录，也不会认证
整个网络配置。

## 已存储线程的附件

- `thread/attachment/add` — 向已存储的线程添加持久资源引用，无需加载该线程。使用相同附件类型和标识键（identity key）重复写入时，会返回现有附件。
- `thread/attachment/list` — 通过游标分页（cursor pagination）请求列出一个已存储线程的附件，包括尚未加载的线程。
- `thread/attachmentOwner/list` — 查找附件类型和标识键完全匹配的已存储线程，支持游标分页和可选的归档筛选。
- `thread/attachment/remove` — 根据线程、附件类型和标识键移除附件；返回 `{}`。
- `thread/attachment/updated` — 创建或移除附件后广播的通知；包含线程、附件标识、附件 ID 和操作。

### 示例：管理已存储线程的附件

附件记录当前与线程关联的资源，独立于对话历史记录。客户端可以一次针对一个已存储线程添加、移除和列出附件，而无需恢复这些线程。添加或移除附件不会创建或删除底层资源，也不会重写历史记录。附件通过其线程、`attachmentType` 和 `identityKey` 进行幂等（idempotent）标识。对于拉取请求（pull request），客户端应复用规范的应用程序标识 `JSON.stringify([canonicalHostname, lowercaseOwner, lowercaseRepository, pullRequestNumber])`，以确保不同界面上的添加和移除操作保持一致。

```json
{ "method": "thread/attachment/add", "id": 20, "params": {
    "threadId": "thr_123",
    "attachmentType": "pull_request",
    "identityKey": "[\"github.com\",\"openai\",\"codex\",123]",
    "payload": { "url": "https://github.com/openai/codex/pull/123" }
} }
{ "id": 20, "result": {
    "outcome": "created",
    "attachment": {
        "id": "01984de2-8f74-7c91-a3b2-5c5e937cf318",
        "attachmentType": "pull_request",
        "identityKey": "[\"github.com\",\"openai\",\"codex\",123]",
        "payload": { "url": "https://github.com/openai/codex/pull/123" },
        "createdAt": 1750000000
    }
} }

{ "method": "thread/attachment/list", "id": 21, "params": {
    "threadId": "thr_123",
    "limit": 100
} }
{ "id": 21, "result": {
    "data": [{
        "id": "01984de2-8f74-7c91-a3b2-5c5e937cf318",
        "attachmentType": "pull_request",
        "identityKey": "[\"github.com\",\"openai\",\"codex\",123]",
        "payload": { "url": "https://github.com/openai/codex/pull/123" },
        "createdAt": 1750000000
    }],
    "nextCursor": null
} }

{ "method": "thread/attachment/remove", "id": 22, "params": {
    "threadId": "thr_123",
    "attachmentType": "pull_request",
    "identityKey": "[\"github.com\",\"openai\",\"codex\",123]"
} }
{ "id": 22, "result": {} }

{ "method": "thread/attachment/updated", "params": {
    "threadId": "thr_123",
    "attachmentType": "pull_request",
    "identityKey": "[\"github.com\",\"openai\",\"codex\",123]",
    "attachmentId": "01984de2-8f74-7c91-a3b2-5c5e937cf318",
    "operation": "deleted"
} }
````thread/attachment/list` 接受一个 `threadId`，每页最多返回 100 个附件（attachment），按创建时间和附件 ID 排序。使用 `nextCursor` 和相同的 `threadId` 继续获取，直到游标（cursor）为 `null`。每个会话线程（thread）最多可保留 100 个附件。移除一个附件会为新附件腾出一个名额。

`thread/attachmentOwner/list` 执行反向查找（reverse lookup）：传入 `attachmentType` 和 `identityKey`，即可获取 `data: [{threadId, archived}]` 和 `nextCursor`。省略 `archived`（或传入 `null`）可同时包含活跃和已归档的线程；`false` 选择活跃线程，`true` 选择已归档线程。在后续游标分页中，请使用相同的身份标识和归档筛选条件。查找范围仅限于此 app-server 配置的线程存储，不包括其他主机或存储。结果描述的是当前归属关系，并非原子性的资源清理检查：附件可能在查找后发生变化。

非临时分叉（non-ephemeral fork）会复制源线程的当前附件，即使是在较早的轮次（turn）处分叉也是如此。副本具有新的附件 ID 和创建时间戳，但保留相同的资源身份标识和载荷（payload）。客户端使用 `thread/started` 中的 `forkedFromId` 检测分叉，并使用新线程 ID 调用 `thread/attachment/list` 来加载其附件。分叉复制不会逐个发出附件更新；显式添加或移除操作仍会发出更新。发布分叉前会等待复制完成，但复制采用尽力而为（best effort）的方式：复制失败会被记录到日志中，而对话分叉仍会成功，只是不带附件。此后，任一线程中的归属关系都可以独立变化；被引用的资源本身不会被复制。恢复分叉不会再次执行复制。

使用相同线程 ID 的附件创建和删除请求会跨连接串行处理。请求客户端会先收到响应，随后才会广播精简更新；重复创建或删除不存在的附件不会发出更新。删除所属线程时，会在同一生命周期互斥机制下移除其附件；随后，排队中的附件变更操作会报告未找到该线程。

# 线程插件设置

在 `thread/start` 配置中，诸如 `"notes@market": {}` 这样的具名插件（plugin）条目
会列出该插件。如果没有显式的 `enabled` 标志，则继承默认值。

在实际生效的线程配置中，空的 `plugins._default` 表示
`enabled = true`。省略 `plugins._default` 会使回退值保持未设置状态。

`plugin/list`、`plugin/installed`、`plugin/read`
和 `plugin/share/list` 返回的插件摘要会报告实际生效的 `enabled` 状态。配置了
`plugins._default.enabled` 时，显式设置的
`plugins."<plugin-name>@<marketplace-name>".enabled` 会覆盖该默认值；
在来源处被禁用的插件仍保持禁用。当 `_default` 不存在时，
显式设置 `enabled: false` 仍会禁用插件，但不会更改其
安装或账户设置。其他插件设置，包括已记住的
工具批准（tool approval），会继承启用状态的默认值，除非显式设置了 `enabled`。
`plugin/search` 保留其发现行为：结果会报告 `enabled: false`，
同时保留其安装状态。
远程 `plugin/install` 仍会安装被策略禁用的软件包，但会跳过 MCP 和
Apps 的身份验证设置，且不会写入 `enabled` 覆盖值。

`thread/settings/update` 和 `turn/start` 接受 `disabledPluginIds`，这是一个
由 `plugin/list` 返回的 `PluginSummary.id` 值组成的列表，采用
`<plugin-name>@<marketplace-name>` 格式。提供列表会替换当前选择。
省略或传入 `null` 会保留当前选择，`[]` 则会将其清空。

在线程或执行器（executor）配置中将插件的 `enabled` 标志设为 `false`，
本身并不会隐藏由 Apps 独立提供的工具。使用
`disabledPluginIds` 时，Core 还会隐藏那些连接器（connector）ID 能够被它
关联到已排除插件的 Apps 工具。与另一个已启用插件共享的连接器
仍然可见，除非其规范所有者被排除。

从 `thread/settings/updated` 通知中的 `threadSettings.disabledPluginIds`
读取当前选择，或从 `thread/start`、`thread/resume` 和 `thread/fork` 响应中的
`disabledPluginIds` 读取。恢复线程后，选择会保留。
分叉会从请求的分叉边界处所保留的历史记录中恢复选择。

# 环境设置

`turn/settings/update` 可以替换当前运行轮次后续步骤使用的环境；已开始的步骤和未来轮次不受影响。`thread/settings/update` 会更改未来轮次的环境选择，而不影响当前运行的轮次。两者都接受与 `turn/start` 相同的 `environments` 列表：省略或传入 `null` 会保留当前选择，`[]` 则会将其清空。如果线程设置请求提供了 `cwd`，但未显式提供环境列表，则会选择该目录的默认环境。所选环境会继承线程的配置。

Core 接受更新后，`thread/settings/update` 会返回成功，即使选择未发生变化也是如此。拒绝会以请求错误的形式返回。`thread/settings/updated` 会报告实际生效的变更，包括有序的 `environments` 选择，但它并非针对每个请求的确认。更新这两个作用域需要分别发送两个请求；它们不具备原子性。

# 已弃用的线程个性设置

`thread/start`、`thread/resume`、`thread/settings/update` 和 `turn/start` 仍然
接受 `personality`，但 `friendly` 和 `pragmatic` 不再用于选择风格。
`model/list` 会为每个模型返回 `supportsPersonality: false`。

当 Codex 根据模型目录准备指令时，例如启动线程或
切换模型时，`none` 会移除字面名称为 `# Personality` 的部分。
为此，设置 `friendly` 或 `pragmatic` 可以替换先前的
`none` 设置。更改此设置不会重写线程的
现有指令，也不会更改显式提供的基础指令。
旧的 `features.personality` 标志会被忽略。

# MCP 服务器启动

`mcpServer/startupStatus/updated` 会报告各服务器的启动状态。当状态为
`ready` 或 `failed` 时，`durationMs` 会给出该
服务器本次启动尝试所耗费的毫秒数，即使通知同时到达也是如此。
没有新的测量值时，该值为 null，包括复用连接以及状态为 `starting`
和 `cancelled` 的情况。旧版服务器会省略此字段。

# MCP 服务器状态

对于 HTTP 服务器，`mcpServerStatus/list` 会在
`httpUrl` 中返回配置的完整端点（endpoint），在 `httpOrigin` 中返回其源（origin）。对于 stdio 服务器，两者均为 null。
旧版服务器可能会省略 `httpUrl`。

`mcpServerStatus/list` 会在 `full` 和 `toolsAndAuthOnly` 两种详细信息模式下，
为每个已初始化的 MCP 服务器返回 `serverCapabilities`，包括线程作用域内的读取。
这是服务器声明的 MCP 能力（capability）对象，包括其 `extensions`
映射。连接未成功初始化时，该值为 null；能力
绝不会从工具推断，也不会从共享目录缓存复制。

传入 `serverName` 可仅发现该服务器。提供 `threadId` 时，请求
会在所有待处理的运行时刷新完成后，复用线程当前的 MCP 连接和工具目录；
随后，发现过程只等待该服务器。未提供 `threadId` 时，
发现过程会为选定的服务器创建连接。名称未知时会返回空页。
省略 `serverName` 会保留完整清单发现行为。

传入 `connectorId` 可仅保留 `_meta.connector_id` 或 `_meta.connectorId`
与该字符串完全匹配的工具。选定的服务器若没有匹配工具，会返回
空的 `tools` 映射。该服务器仍会报告其身份验证和发现状态。
每一页都需重复提供此筛选条件。省略或传入 `null` 会返回所有工具。

# MCP OAuth 登录

`mcpServer/oauth/login` 仅返回 HTTP(S) 授权 URL。采用其他
协议方案的授权端点会在客户端注册或返回 URL 之前失败。

# 线程回滚

`thread/rollback` 已从 API 中移除，包括其请求和响应
类型。此类请求会走通用的未知方法拒绝流程。对于分页线程，请改用 `thread/revert`。

现有的运行记录（rollout）可能包含历史 `ThreadRolledBack` 事件。仍然支持对这些事件进行重放
和迁移，以便在恢复、读取和分叉这些线程时
保留尚存的历史记录。这种磁盘兼容性并不要求恢复
对新 `thread/rollback` 请求的支持。

# MCP 配置重新加载

当某个已加载的线程拒绝
刷新的企业策略时，`config/mcpServer/reload` 会返回错误。被拒绝的线程会保留其先前的配置
层，并禁用企业 MCP。其他计划中的线程刷新会在
报告拒绝之前处理，因此返回错误并不意味着
未应用任何更改。请先修正策略，再重试重新加载。

# 企业登录使用直接配置的服务器的 `name` 及其已连接的 `threadId` 调用 `mcpServer/oauth/login`。打开返回的 `authorizationUrl`，并通过 `loginId` 匹配 `mcpServer/oauthLogin/completed`。启动另一次企业登录会取消上一次尝试，并等待其回调监听器（callback listener）关闭。使用 `account/login/cancel` 可显式取消。成功后，启动新会话以使用已保存的授权（grant）。

# 账户身份

`account/read` 会在返回 `account` 的同时返回可为 null 的 `userId`。对于 ChatGPT 和个人访问令牌（personal access token，PAT）会话，如果已认证账户的元数据中提供了规范的 ChatGPT 用户 ID，则此字段即为该 ID。仅使用 API 的会话和已退出登录的会话返回 `null`。该 ID 与响应的其余部分属于同一账户快照（snapshot）。客户端也应接受旧版应用服务器（app-server）不包含此字段的情况。PAT 会话仍不会从 `getAuthStatus` 返回持有者令牌（bearer token）。

实验性的 `account/voiceSettings/read` 方法返回选定的 ChatGPT 语音，以及可用语音的 ID 和显示名称。将 ID 以 `{ "voice": "juniper" }` 的形式传给 `account/voiceSettings/write` 即可保存。这两个方法均使用所连接应用服务器的 ChatGPT 账户，包括客户端连接到远程主机的情况。

# 所选工作区路由

`account/securitySetup/read` 返回一条可选的、由后端管理的安全提醒，适用于已保存的 ChatGPT 登录。返回的通知包含其账户 ID 和用户 ID；客户端必须在账户变更后丢弃该通知，并在渲染前验证其文案和操作 URL。不符合条件、不可用及超时的读取均返回 `notice: null`。旧版应用服务器可能不支持此可选读取操作。

实验性的 `account/read.workspaceRouting` 响应字段返回所选 ChatGPT 工作区（workspace）的 `chatgptAccountId`、解析后的 HTTPS 后端源（origin）`backendOrigin`，以及后端提供的 `accountRoutingOverride`。路由值为 `us`、`us_cr` 或显式的 `NO_CONSTRAINT` 值。仅使用 API 的账户和已退出登录的账户返回 `null`，且不需要 `accounts/check`。

应用服务器会在启动时为已保存的 ChatGPT 登录执行路由发现（discovery），也会在新登录或切换工作区时执行路由发现。当要求和路由均就绪后，它会发送现有的 `account/updated` 通知。新初始化的连接也会在已保存工作区的路由就绪后收到此通知，包括路由发现早于连接初始化完成的情况。当已认证所有者的代次（generation）未发生变化时，此初始通知携带 `reason: "workspaceRoutingReady"`。登录、退出登录和工作区切换通知包含 `reason: null`。客户端随后重新读取 `configRequirements/read` 和 `account/read`。未包含所选工作区 ID 的已保存 ChatGPT 凭据会保留其账户信息，并返回 `workspaceRouting: null`；应用服务器不会根据后端的默认账户推测工作区。所选工作区的路由发现失败时，包括旧版后端返回的字段缺失或为 null 的情况，会返回 `account/read` 错误。这些失败绝不会产生成功的无限制结果。后续读取会重试失败的路由发现。退出登录会清除缓存的路由，来自先前认证所有者的结果会被丢弃。对同一已知用户和工作区刷新令牌时，会使缓存的路由失效，但不会取消路由发现或导致登录失败。路由发现后会重新加载配置；如果后端、模型提供方（model provider）或要求使用的后端发生变化，则会拒绝该结果，以便下一次读取根据当前配置执行路由发现。账户通知在等待出站队列容量后，会重新检查认证所有者的代次。被后续尝试取代的登录尝试会发出失败的 `account/login/completed` 事件，而不是静默丢弃完成通知。通知始终是快照：客户端应重新读取当前账户和要求状态，而不是将排队中的通知视为授权。

路由按协议方案（scheme）、主机和有效端口比较源，忽略 API 路径。要求使用的
`chatgpt_base_url` 必须与路由发现结果匹配；如果两者均未提供源，`NO_CONSTRAINT` 会使用
配置的基础 URL（base URL）。

Responses HTTP（包括上下文压缩（compaction））和 WebSocket 会等待路由发现完成，并保留 API 路径。
Guardian v2 分类器（classifier）的 HTTP 和池化 WebSocket 使用相同的路由。
HTTP 重定向会被拒绝。`us` 和 `us_cr` 会设置 `X-OpenAI-Account-Routing-Override`；
`NO_CONSTRAINT` 则省略该标头。

使用 API 密钥（API key）的提供方和显式使用外部认证（external-auth）的提供方会跳过路由发现。自定义的 ChatGPT 认证目标
必须先完成路由发现，才能被视为独立目标。更改绑定到工作区的线程（thread）的
引导源（bootstrap origin）需要新建线程。

## Windows 沙箱实现选择

`windowsSandbox/setupStart` 仅适用于旧版 `elevated` 和
`unelevated` 后端。选择 MXC 时，`windowsSandbox/readiness` 会报告 `ready`，
以便客户端不再提供旧版设置流程。
`allowedWindowsSandboxImplementations` 要求仅约束旧版
后端，不限制 MXC。其 `mxc` 枚举成员为保持传输协议兼容性（wire compatibility）
而保留，但不会被输出。非 Windows 主机报告 `notConfigured`。

MXC 使用标准的 `command/exec` 流式传输（streaming）和进程控制路径，包括
在启用 `tty` 时使用 ConPTY。采用缓冲方式的旧版 Windows 沙箱（sandbox）对
进程控制和自定义输出上限的限制不适用于 MXC。

### 网关 OAuth 登录

提供方可以通过浏览器 OAuth 或凭据导出命令获取其网关令牌（gateway token）。
具有网关登录用户界面（UI）的客户端应设置
`initialize.capabilities.explicitGatewayOauth: true`，完成初始化，并
在发送经过认证的请求之前成功调用 `account/gatewayOAuth/read`，
这些请求包括启动时的 `model/list` 和推理（inference）请求。每次
建立新连接时都要重复此探测。仅 `initialize` 成功并不能确认支持：
旧版服务器可能会忽略未知能力，并保留自动浏览器登录。

对 `account/gatewayOAuth/read` 和 `explicitGatewayOauth` 的支持是同时引入的，
因此即使 `required` 为 `false`
或 `status` 为 `notReady`，读取成功也能确认支持。返回的状态决定是否需要登录；
这与能力检查是分开的。如果探测因不支持该方法而失败，
则必须要求升级服务器。其他错误和超时也会使
经过认证的请求持续被阻止，直到探测成功；不要静默回退
到自动登录。

启用显式登录后，应用服务器会刷新现有凭据，但只有
`account/gatewayOAuth/login` 远程过程调用（RPC）会启动浏览器授权。需要
登录的请求会立即失败，以便客户端提供该流程。

配置 `[model_providers.<id>.gateway_oauth.credential_export]` 可在首次使用时通过命令获取
网关访问令牌（access token）。设置 `command`、可选的 `args`
和可选的 `timeout_ms`（默认值为 30000）。该命令向
stdout 输出一个访问令牌。Codex 将其缓存在内存中，并应用配置的网关标头或
Cookie。请在 `credential_export` 与 OAuth 设置（例如
`authorization_url`、`token_url` 和 `client_id`）之间二选一。如果命令失败，
请求会返回导出错误。请使用直接的
推理和目录（catalog）URL，因为命令凭据要求同源目录
访问，并且拒绝 HTTP 重定向。在推理 HTTP 请求收到 401 响应，或
WebSocket 升级被以状态码 401 拒绝后，Codex 会清除缓存的导出凭据，并重新运行
一次命令以进行重试。

省略该能力或将其设置为 `false` 的客户端（包括文本用户界面（TUI））会保留
初始化后的自动浏览器授权。启动时读取凭据
不能在初始化之前打开浏览器。进程内使用相同主目录和网络配置的网关
管理器共享显式启用状态，后续省略该能力的连接
无法撤销此状态。- `account/gatewayOAuth/read` 返回所选提供商（provider）的 `providerId`、
  `providerName`、`required`、`supportsDeviceAuth`、`status` 和 `error`。`required` 表示此
  提供商使用网关 OAuth（gateway OAuth），即使已登录也是如此。使用凭据导出器（credential
  exporter）时，`required` 为 false，`status` 为 null。此读取操作不会刷新
  令牌（token）或打开浏览器。`supportsDeviceAuth` 表示已配置
  设备授权端点（device authorization endpoint）。旧版服务器会省略此字段。
  `notReady` 表示凭据（credentials）尚未就绪。`succeeded` 表示已保存的凭据
  在本地可用，并不表示已验证过网关请求。读取操作会识别
  共享同一主目录的其他进程保存的可用替代凭据。
- `account/gatewayOAuth/login` 启动浏览器授权，并在保存凭据后返回
  `{"prompt": null}`。要求 OpenAI
  身份验证（authentication）的提供商需要先有一个主账号。登录进行期间，
  第二个登录请求会失败。
  发起请求的连接会收到包含 `authUrl` 的 `started` 通知；
  客户端必须在能够访问服务器回调端口（callback port）的浏览器中打开该 URL。
  传入 `deviceAuth: true` 可使用设备授权。如果已保存的凭据
  可以复用或刷新，`prompt` 为 null。否则，会在批准前返回
  包含 `verificationUrl`、`userCode` 和 `loginId` 的 `prompt`。
  此次尝试成功或失败时，发起请求的连接会收到带有该
  登录 ID 的 `account/gatewayOAuth/changed` 通知。登录要求连接
  接受这些通知。
- `account/gatewayOAuth/cancel` 取消调用方连接的登录，并在
  当前登录释放其占用名额后返回 `{}`，以便客户端可以立即
  启动另一次登录。关闭该连接也会取消其登录，并释放
  回调监听器（callback listener）。取消操作会使待处理的登录请求失败。
- `account/gatewayOAuth/changed` 报告 `notReady`、`started`、`succeeded` 或
  `failed`，并可选地包含 `error`。通知会标识共享已变更网关凭据的每个
  已配置提供商，即使它不是当前的
  默认提供商。客户端可以在连接时以及
  更改配置后读取就绪状态。通知遵循标准的逐连接
  `optOutNotificationMethods` 设置。
  这些载荷（payload）绝不会包含访问令牌（access token）、刷新令牌（refresh token）或设备授权凭据（device grant credential）。

读取和登录操作接受可选的 `modelProvider`，例如
`{"modelProvider": "my_gateway"}`。省略参数、参数为 null，以及省略
选择器（selector）或选择器为 null 时，均使用当前提供商。显式指定选择器时，使用
启动时加载的提供商定义，并在读取凭据前根据当前受管提供商策略（managed provider policy）
进行检查。未知或被禁止的提供商会返回错误，而不会
回退到当前提供商。登录操作在整个尝试期间保持使用所选提供商，
即使默认提供商发生变化也是如此。取消操作不接受参数，并会取消
调用方连接的当前登录，无论该登录使用哪个提供商。
状态通知包含 `providerId`。浏览器登录期间，推理（inference）
请求会立即失败，登录成功后可以重试。

`model/list` 在返回缓存模型前也会检查网关身份验证。
如果身份验证失败，且目录（catalog）的提供商与当前配置不同，
它会要求客户端重启 Codex，以便目录和网关登录使用同一个提供商。

## 应用程序网络策略

应用程序策略使用与智能体网络要求（agent-network requirements）相同的受管 TOML 合并机制：
优先级较高的层会覆盖冲突值，包括 `enabled` 和各个
域名权限，而不冲突的域名条目会保留。省略的
值从较低层继承。合并后，如果存在网络配置块，
则其默认值为 `enabled = true` 和空域名映射，这意味着不允许任何外部目标地址。
生效的 `enabled = false` 会禁用应用程序目标地址策略（destination policy）。
域名键必须是精确的 ASCII 名称，合并前会统一转换为小写并去掉末尾的点；
通配符、URL、端口、无效权限以及规范化后重复的名称均会被拒绝。
App-server 会在路由解析或建立连接之前，对其 HTTP 和 WebSocket 流量强制执行
这些规则，包括重定向和复用客户端产生的流量。允许条目
仅允许通过 HTTPS 或 WSS 访问该精确主机。智能体网络要求
仍单独保留在 `network` 中。

在显式重新加载配置或账号时，App-server 会重新加载生效的要求。
重新加载时发现本地变更或读取失败，会撤销正在进行的请求；
要求未变更则会保留这些请求。策略加载失败会阻止流量，直到
要求成功加载。无效的请求配置或项目配置不会
撤销无关流量。账号变更会撤销
尚未完成的请求，以及保留先前账号授权信息的客户端。
策略更新也会停止发往新近被禁止目标地址的正在进行的请求。在工作区策略加载期间，
用途受限的身份验证客户端和要求发现（requirements-discovery）客户端会使用本地要求和
精确的端点 URL。仅使用 API 密钥（API key）的部署
不会发现 ChatGPT 工作区要求。

限制生效期间，不具备目标地址强制检查能力的 SDK 传输机制（transport）会被禁用，包括 OTLP 导出器（exporter）和 AWS
凭据发现/签名。受支持的
HTTP、WebSocket 和代码模式（code-mode）gRPC 请求使用共享的目标地址检查。
用户指示的 Git、SSH、shell 及其他子进程流量保留其现有的
执行策略和沙箱（sandbox）策略。

### 启动期间的配置服务器登录

`codex app-server --print-startup-config` 会读取要求，但不启动
应用服务器。如果某个必需的配置服务器使用 OAuth 且需要新的
授权（grant），该命令会以错误退出，错误的 `data` 中包含
`"reason": "configServer"` 和 `"action": "configServerLogin"`。

要在启动和登录之间共享 OAuth 发现（OAuth discovery），请启动
`codex app-server --startup-oauth` 并发送
`{"id":0,"method":"configRequirements/read"}`。结果是常规的
要求响应，额外包含一个 `appServerVersion` 字段。该辅助程序
执行与 `--print-startup-config` 相同的验证，并报告相同的错误。

此专用标准输入/输出（stdio）连接每行接受一个 JSON 请求，无需
初始化握手（initialize handshake）。每个回复都会回传字符串或整数类型的请求 ID。
如果读取结果报告 `configServerLogin`，请保持连接打开。

1. 用户选择“登录”后，发送
   `{"id":1,"method":"account/gatewayOAuth/login","params":{"target":{"kind":"configServer"}}}`。
   辅助程序会根据本地受管要求解析目标。
2. 在此管道上，`account/gatewayOAuth/changed` 会发送浏览器交接信息（browser handoff），内容为
   `{"target":{"kind":"configServer"},"status":"started","authUrl":"..."}`。
   在用户桌面上打开该 URL。Rust 负责处理回调、令牌交换
   和凭据存储。
3. 原始登录请求会保持待处理状态，成功时返回 `{"prompt":null}`，
   失败时返回错误。要取消，请发送
   `{"id":2,"method":"account/gatewayOAuth/cancel"}`。关闭 stdin 也会结束
   待处理的尝试。
4. 成功后，在同一管道上再次发送 `configRequirements/read`。
   辅助程序会使用已保存的凭据重新加载策略，并在服务器和代理设置仍然匹配时
   复用 OAuth 发现。只有在验证要求后，才能关闭管道并
   继续。旧版客户端仍可在登录前后使用
   单次执行命令。

# 账号用量读取中的提供商支出

将 `model_providers.<id>.usage_url` 设置为可信网关
`GET /v1/usage/me` 端点的完整 URL。默认情况下，`account/rateLimits/read` 使用
当前的非项目配置。传入 `threadId` 可选择已加载线程（thread）的
提供商，包括任何线程特定的提供商定义。返回的
限额由该提供商账号跨线程共享。

具有 `usage_url` 的提供商使用自己的凭据，并跳过 ChatGPT 用量
和重置额度（reset credits）。提供商错误绝不会导致回退到其他账号。
第一方（first-party）线程会读取 ChatGPT 账号限额。

如果线程的提供商既没有 `usage_url`，也没有第一方身份验证，
请求会失败，错误码为 `-32600`，且 `error.data.reason` 设为
`"usageUnavailable"`。客户端可以隐藏该线程的用量，并且不应
在不带 `threadId` 的情况下重试，否则可能返回另一个账号的限额。
未知线程和网关请求失败不会携带此原因。当默认提供商没有 `usage_url` 时，省略
`threadId` 或传入 `null` 会保留现有的账号后端行为。每月支出（Monthly spend）记录在 `rateLimits.individualLimit` 和对应的
`rateLimitsByLimitId` 条目中。提供商（provider）返回 `unit: "usd"`、以精确十进制
字符串表示的 `used` 和 `limit`、整数 `remainingPercent`，以及以 Unix 秒为单位的
`resetsAt`。上限为零时，剩余比例为 0%。对于无上限用户，`limit`
为 `"unlimited"`，且为保持兼容性，`remainingPercent` 为 100。客户端
应显示已花费的金额，并对无上限用户跳过百分比进度条和阈值警告。
经过舍入的用量可能会在达到上限之前显示剩余 0%。
使用 `rateLimits.spendControlReached`（网关（gateway）的 `reached` 标志）检查
是否已达到上限。两个滚动窗口（rolling window）均保持为 null。

ChatGPT 支出控制（spend controls）也包含 `unit`（`"credit"` 或 `"usd"`）。当
旧版服务器省略此字段时，客户端应假定其为 `"credit"`。

# 条目历史锚点（Item history anchors）

实时通知（Live notifications）和轮次历史（turn history）返回相同的 `ThreadItem`。每个条目
除了 `type` 和 `id` 之外，还包含 `startedAtMs` 和 `completedAtMs`。每个时间戳（timestamp）均以
Unix 毫秒为单位；如果生成方尚未记录，则为 `null`。从
旧版服务器读取数据的客户端也可能遇到省略这些字段的条目。

`thread/items/list` 接受可选且可为 null 的游标（cursor）`cursor`：可以是来自
上一次响应的不透明字符串（opaque string），也可以是条目锚点，例如
`{"type":"item","itemId":"item-123"}`。条目锚点按请求的分页顺序，从
该条目之后继续，不包含该条目：升序（默认）返回更新的
条目，降序返回更早的条目。它要求 `turnId` 非空；
否则，请求会返回参数无效（invalid params，`-32602`），并附带
`turnId is required when cursor is an item anchor`。
该条目必须属于线程（thread）可见历史中的该轮次。空的、未知的
或超出范围的条目 ID 会返回参数无效（`-32602`），并附带
`cursor.itemId does not identify an item in the requested history scope`。
省略游标或将其设为 null 会保留正常的首页行为。使用返回的不透明字符串
`nextCursor` 继续获取基于锚点的后续页面；响应字段和
`backwardsCursor` 的语义保持不变。

实验性客户端可以在提供 `turnId` 的同时，请求 `"deferOutput": {"commandExecution": true, "mcpToolCall": true}`。
每个选项独立应用于已记录
完成时间的条目，默认值为 false。服务器会忽略未知选项。

- 对于退出码（exit code）为零且已保存输出非空的成功命令，`commandExecution`
  返回 `item.aggregatedOutput: null`。
- 对于输出非空且完全由无注解的纯文本块组成的成功工具调用（tool call），
  `mcpToolCall` 返回 `item.result.content: []`。如果调用包含
  应用资源 URI 或 UI、结果元数据（metadata）、结构化内容（structured content）、非文本块，
  或以 JSON 对象、数组或 Markdown 围栏开头的文本，则保留完整结果。
  输出被延迟返回时，连接器标识（Connector identity）仍保留在条目上。
  内置的 `codex_app` 服务器也会将结果保留为内联形式，因为 Desktop
  会将这些调用渲染为原生工具，包括终端读取操作。

这两种形式都会设置 `outputDeferred: true`。使用 `thread/items/read` 并提供轮次
和条目 ID，可检索已保存的输出。对于超过 64 KiB
历史记录限制的 MCP 结果，此操作会返回完成时保存的限长预览。

## 工作区切换（Workspace switching，实验性）

对于受管理的 ChatGPT 登录，`accountSession/list` 会为该登录及其选定的工作区
返回一个不透明的 `sessionId`。设置
`refreshWorkspaceMetadata` 可获取用户的成员资格（membership）。

使用该 `sessionId` 和目标工作区的
`accountId` 调用 `accountSession/switch`。Core 会检查成员资格、停止已加载的线程、交换
会话令牌（session token），并验证新工作区的路由（routing）。客户端会收到
已卸载线程的 `thread/closed`，并在切换成功后收到 `account/updated`。
选择当前工作区会使其线程继续运行。

服务器会在刷新时记住所选工作区。如果路由验证
失败，Core 会在同一组凭据（credentials）仍为当前有效凭据期间，尝试恢复之前的工作区。

能够打开浏览器的客户端可以传入 `allowBrowserLogin: true`。如果
工作区要求单点登录（SSO），响应会包含 `loginId` 和 `authUrl`。打开
该 URL 并等待 `account/login/completed`。浏览器可以复用
现有的单点登录会话。Core 仅接受与发起请求的登录
及目标工作区相对应的回调（callback）。通过 `account/login/cancel` 取消，以保留当前
工作区。政府工作区需要单独登录。

# 模型提供商配置（Model provider configuration）

使用 `modelProvider/list` 并传入 `{}`，可列出 OpenAI 以及在
生效配置（effective configuration）的 `[model_providers.<id>]` 下显式定义的提供商，包括要求（requirements）。

管理员可以通过在
`requirements.toml` 中设置 `allowed_model_providers` 来限制推理（inference）。此示例允许用户在 Company 和 OpenAI 之间选择。

```toml
allowed_model_providers = ["company", "openai"]

[model_providers.company]
name = "Company"
base_url = "https://company.example/v1"
```

当没有其他设置选择提供商时，第一个 ID 为默认值。精确的
`model_provider` 要求会固定使用一个允许的 ID。空列表会阻止严格
启动和会话创建。省略该列表可保留现有行为。

只有内置的 `openai` 不需要受管理的定义。使用独立的
`[config_server]` 时，应一并提供列表和定义。如果在本地设置
该列表，Codex 需要先获得默认提供商的定义，才能获取策略（policy）。

本地提供商定义和 `openai_base_url` 无法将允许的
提供商重定向到其他地址。对于 ChatGPT 路由，请将任何自定义 `chatgpt_base_url` 放在要求中。
每个提供商都保留各自的身份验证（authentication）设置。

使用受管理的 `[gateway]` 时，Codex 始终包含已注册的网关，并默认使用
它。省略列表或使用空列表时，只允许该网关。要提供其他
路由，请将其 ID 和定义放入网关的受管理要求中。
显式的移动设备管理（MDM）列表优先于服务器列表。云端 `config.toml`
可以在已批准的提供商中设置默认提供商。强制要求的 `model_provider` 会固定使用一个提供商。
切换提供商后，策略仍从已注册的网关获取。

客户端可以使用 `settings.type === "customGateway"` 筛选完整列表。
`defaultProviderId` 会报告所选的默认提供商，即使它没有提供商配置表。
`canChangeDefault` 会将强制选择要求和更高优先级的覆盖设置纳入考虑。

每个条目都包含 `id`、`name`、`canEdit`、`baseUrl` 和 `settings`。
共享的 `baseUrl` 包含已配置的端点覆盖（endpoint override），
对 Bedrock 和 GCP 也同样适用。如果未设置或不适合显示，则为 null。
`settings.type` 字段决定提供商专属的字段。

- `openai` 没有额外设置。
- `bedrock` 包含 `profile` 和 `region`，适用于任一 Bedrock 提供商。
- `gcp` 包含 `projectId`、`location` 和 `credentialFile`。最后一个字段
  是服务器主机上的路径。
- `customGateway` 包含一个 `auth` 对象。`none` 模式没有其他字段。
  `environmentVariable` 模式在 `envKey` 中包含变量名。`externallyConfigured`
  模式包含一个可为 null 的 `envKey`，并表示
  网关表单无法完整表示该身份验证配置。编辑其他字段时，请保留此
  身份验证配置。

设置包含继承的值，对于未设置且可为 null 的字段使用 null。
凭据值永远不会被解析。

`canEdit` 表示在当前生效的用户层（active user layer）中，至少有一个受支持的配置字段可以更改。
受支持的内置字段包括 Bedrock 的 AWS 配置档案（profile）/区域（region），
以及 GCP 的项目（project）/位置（location）/凭据文件（credential file）。自定义提供商支持
名称、URL，以及适用时的环境变量（environment variable）身份验证。单项
写入仍需验证。较低优先级的定义可以被覆盖；
强制要求的定义为只读。忽略用户配置时，这两项能力
均为 false。该标志并不表明凭据是否有效，也不表明
同时选择默认提供商的设置流程是否会成功。
`account/bedrock/setup` 默认选择 Mantle；传入 `providerId: "amazon-bedrock-runtime"`
可选择 Runtime。直接编辑必须使用所选提供商的配置路径。

使用 `modelProvider/config/write` 并传入带类型标签的 `settings` 补丁（patch）。要创建
自定义网关，请发送 `type: "customGateway"`、`name` 和 `baseUrl`。省略
`providerId` 或传入 null 可分配一个 ID。要编辑现有网关，
请在 `settings` 中包含其 ID。

```json
{
  "settings": {
    "type": "customGateway",
    "providerId": "team",
    "name": "New name",
    "envKey": null
  }
}
```

Bedrock 分支要求使用 `amazon-bedrock` 或 `amazon-bedrock-runtime`，并
接受 `profile` 和 `region`。此补丁仅更改 Runtime 的区域。

```json
{
  "settings": {
    "type": "bedrock",
    "providerId": "amazon-bedrock-runtime",
    "region": "us-east-1"
  }
}
```

GCP 分支要求使用 `gcp`，并接受 `projectId`、`location` 和
`credentialFile`。此补丁清除凭据文件的覆盖设置。

```json
{ "settings": { "type": "gcp", "providerId": "gcp", "credentialFile": null } }
```补丁（patch）中省略的字段会保留其值。将 `region` 等可空字段（nullable field）设为 `null` 会移除其用户级覆盖（user-level override），从而使继承的值生效。
提供的名称必须是字符串。受支持的内置提供商（built-in provider）即使未出现在列表中，也可以首次设置覆盖。自定义网关（custom gateway）可以与内置提供商使用相同的显示名称，但用于选择内置行为的名称除外（`OpenAI`、`Amazon Bedrock`、`Amazon Bedrock Runtime` 和 `Google Cloud Vertex AI`）。
内置提供商 ID 仍为保留标识符。

仅发送已编辑的配置字段。摘要（summary）中的 `baseUrl` 为 null 可能表示端点（endpoint）已被脱敏（redacted）。当 `settings.auth.mode` 为 `externallyConfigured` 时，对 `envKey` 的写入会被拒绝，端点中嵌入了凭据（credentials）的情况也不例外。其他编辑会保留未公开的身份验证（authentication）信息、请求头（headers）、查询参数（query parameters）和命令，即使更改端点也是如此。
提供的每个字段都必须可写。新的用户层自定义覆盖会保留继承的名称，因为自定义提供商表要求必须有名称。

响应为 `{ "provider": ModelProviderSummary }`，使用与列表相同的安全摘要。
没有公开的版本令牌（version token）。同一个 app-server 中的提供商写入、值写入和批量写入共享配置队列（config queue）：对某个字段的最后一次写入生效，而省略的同级字段会被保留。应用补丁时不检查预期版本。响应概述已保存的配置。

保存操作不会选择默认提供商、执行身份验证或联系提供商。请使用设置远程过程调用（setup RPCs）进行身份验证和选择。保存 `model/list` 所使用的提供商会使其目录（catalog）失效，以便在下次访问时重新加载。现有线程（threads）会保留其配置。

# GCP 提供商账户

实验性的 `account/gcp/setup` 方法用于配置内置 Vertex AI 提供商。

- `projectId`（必填）— Google Cloud 项目 ID。
- `location`（可选）— 默认为 `global`。
- `credentialFile`（可选）— app-server 主机上凭据文件的绝对路径。省略此字段或传入 `null`，可清除当前用户配置中保存的路径，并使用应用默认凭据（Application Default Credentials，ADC），包括 `GOOGLE_APPLICATION_CREDENTIALS`。

如果当前配置档（profile）从基础 `config.toml` 继承了 `model_providers.gcp.credential_file`，清除配置档自身的设置会使基础路径再次生效。
此时设置操作会返回错误，不保存任何更改。要使用 ADC，请从错误中指明的文件里移除继承的设置，然后重试。

设置操作使用请求的项目和位置来确定 Vertex AI 端点。
如果其他配置层（configuration layer）仍会提供 `model_providers.gcp.base_url`，或以其他方式与请求冲突，设置操作就会失败。获取访问令牌（access token）后，设置操作会清除当前用户配置的 `base_url` 覆盖，保存设置，并选择 GCP。它会返回 `{}`。下一次调用 `model/list` 时会重新加载目录。
`account/read` 会报告 `{ "account": { "type": "gcp" }, "requiresOpenaiAuth": false }`。
请使用模型请求来验证 Vertex 模型访问权限。

凭据相关的失败会包含 `error.data.reason`。

- `gcloudNotInstalled` — app-server 无法在其 PATH 中找到 `gcloud`。
- `credentialFileInvalid` — 路径无效或文件不可读。对于默认的 `gcloud` 身份验证，设置操作还会检查文件是否为 JSON 对象，且其中的 `type` 为非空字符串。
- `authCommandFailed` — 令牌命令执行失败，包括缺少 ADC 或令牌刷新失败的情况。

对于个人登录，用户可以在 app-server 主机上运行 `gcloud auth application-default login`，然后重试设置操作。

## 受管 OpenTelemetry 配置

`configRequirements/read` 公开受管（managed）的 `otel` 设置。`config/read` 会将这些设置应用到生效配置（effective configuration），并省略受管字段的常规来源（origins）。与受管设置重叠的配置写入会被拒绝。

导出器（exporter）的请求头值会在生效配置、来源层（source layers）、受管要求（managed requirements）和写入覆盖元数据（write-override metadata）中被脱敏。运行时导出器会保留原始值。

系统 `requirements.toml` 文件或移动设备管理（MDM）要求载荷（requirements payload）可以设置 `otel.headers_helper` 及其可选的 `otel.headers_helper_refresh_interval_ms`。
将辅助程序（helper）以及每个应接收其请求头的 OTLP HTTP 导出器放在同一个要求层（requirements layer）中。如果其他层替换了某个导出器，该导出器会使用自身配置的请求头。

将受管辅助程序设置为可执行文件的绝对路径，例如 `/opt/company/bin/otel-auth`。将其安装到由管理员控制的目录中，并授予 Codex 用户执行权限。Codex 会直接启动该可执行文件，以其父目录作为工作目录。使用相对路径会使受管要求无效。如果可执行文件缺失或无法运行，Codex 会发出警告，并暂停依赖其请求头的导出，直到刷新成功。

**推出（Rollout）。** 在策略中启用任一键之前，请先安装辅助程序，并将目标客户端升级到在受管要求中支持这两个键的版本。
旧版客户端即使在常规配置中支持辅助程序，也可能在启动时拒绝这些要求。对于版本混用的设备群，仅对已升级的设备启用。

**回滚（Rollback）。** 在降级客户端或卸载辅助程序之前，请移除这两个受管键，并确认每台设备都已收到更新后的策略。

受管跨度（span）属性和跟踪状态（tracestate）元数据会包含在生效配置及要求读取结果中。非受管元数据仍可写。

跟踪状态要求会合并每个成员中的各个字段。例如，要求设置 `otel.tracestate.vendor.tenant` 时，会保留常规的 `vendor.region`。
只有必需字段及对其祖先字段的编辑受到保护；同级字段保留其来源，并且仍可写。