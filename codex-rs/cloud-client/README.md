<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# Codex 云客户端（cloud client）

可复用的 Rust 客户端，通过 HTTP/2 使用原生 ThreadService gRPC，不依赖文本用户界面（TUI）、
常规 app-server 或私有单体仓库（monorepo）。本阶段实现支持
`Resume` 和实时 `Attach`，不使用 HTTP `/grpc` JSON 网关（gateway）。

调用方需提供可信的原生 gRPC 源站（origin，包含协议/主机/端口，不含路径）、
ChatGPT 持有者令牌（bearer token）、所选账户 ID，以及已配置的 `HttpClientFactory`。
必须使用 HTTPS，唯一的例外是通过不受限制且非托管的工厂（factory）直接连接环回地址（loopback）的 HTTP。
此例外会绕过代理，确保明文凭据仅在本地传输。
对于 HTTPS，共享 HTTP 客户端负责处理代理、
自定义证书颁发机构（CA）和网络策略；重定向会被拒绝。Tonic 负责
gRPC 成帧（framing）、protobuf 编码、消息大小限制（64 MiB），以及状态/尾部元数据（trailer）处理。
加载凭据前应绑定工厂策略；登录或账户变更时应重新构建。

`ResumeRequest.wait = false` 确认的是请求已受理（admission），而非已就绪。本 crate
从不重试请求：超时或断开连接时，任务可能已被受理。
`Attach` 不提供历史快照（snapshot），也不保证重放（replay）。丢弃它会断开附加连接，但不会
停止线程（thread）或回应审批。流（stream）在首次出错后结束。
Resume 和 Attach 的连接建立阶段设有 150 秒的本地截止时间（deadline）；实时流没有空闲
截止时间。建立连接时不会发送可能导致正常流到期的 gRPC 截止时间。

`Event::Transcript` 会解码选定的文本、命令输出、补丁（patch）和轮次（turn）更新。
它会验证线程 ID，并公开解码后的字段。轮次更新包含
服务器提供的开始时间、完成时间和持续时长。
其他通知和服务器请求仍以不透明的 protobuf 载荷（payload）形式保留，
其中的未知字段也会保留。这些载荷不是 ProtoJSON，也不是 app-server JSON-RPC。原生状态
码、消息和二进制详情均可显式获取；凭据、事件
和错误诊断信息均经过脱敏处理。条目（item）生命周期更新会报告受支持的
消息、命令和文件变更摘要。智能体（agent）消息摘要会保留
结构化问题，即使其文本为空。不受支持的条目类型仍保持不透明。
审批回复和重新连接将在后续阶段实现。
`wire.rs` 和 `ResumeRequest` 中的最小封装（envelope）与 ThreadService 的字段
编号一致；构建本 crate 无需检出单体仓库，也无需 protobuf 编译器。

通过环境变量提供 `CODEX_CLOUD_ACCESS_TOKEN` 和 `CODEX_CLOUD_ACCOUNT_ID`，然后从 `codex-rs`
运行此独立调用程序：

```sh
cargo run -p codex-cloud-client --example attach -- "$CODEX_CLOUD_GRPC_ENDPOINT" "$CODEX_CLOUD_THREAD_ID"
```

请使用已有的授权线程和原生 gRPC 源站。不预设任何生产环境 URL。
公共原生入口（ingress）可用是上线时的假设，测试夹具（fixture）
测试并未证实这一点。此变更不会将包发布到注册表（registry）。

历史记录读取使用原生 `ListTurns`（已存储的轮次元数据）和 `ListItems`（单个
轮次或整个线程）。每次调用返回一页结果，其中包含向前/向后的不透明
游标（cursor），保留服务器顺序，并保留原始响应和行。复用游标时，
账户、线程和筛选条件必须相同。使用 `next_cursor` 时保持排序顺序，
使用 `backwards_cursor` 时则反转排序顺序。调用从不自动分页或重试。
变体或命令来源未知的条目仍保留在页面中，但不提供类型化摘要。

历史记录页与 Attach 没有共享的修订版本（revision）或重放游标。页面并不是
历史记录与实时数据之间的原子边界，时间戳也不是事件偏移量。不要
将缓冲的增量追加到已获取的快照：快照可能已经包含这些文本。
完整条目快照可以替换账户/主机/线程/轮次/条目标识均匹配的条目；
不得因此创建重复的转录记录（transcript）行。断开连接、非类型化的恢复
通知以及不确定的重叠，都要求重新加载权威历史记录。本
crate 提供了读取原语（primitive）；在宣称支持无损恢复或实时数据与历史记录对齐之前，
仍需实现协调的重新同步/显示状态机（state machine）。

`add_user_message` 使用线程现有的配置提交有序的文本和图像片段。
使用 `UserMessageInput::Text`，或使用 `UserMessageInput::Image` 并搭配
`ImageReference::Url`（仅限内联 data URL）或 `ImageReference::FileId`，还可选用
`ImageDetail`。支持仅包含图像的输入；本地路径必须由
调用方在提交前转换。URL 前缀不区分大小写，且必须包含
非空数据；HTTP 图像 URL 会在本地被拒绝，因为后端会
忽略它们。文件 ID 不得为空白。包含图像的请求，其编码后封装大小上限为 3.75 MiB，
比 CCA 的 4 MiB 转发限制低 256 KiB，以预留余量。纯
文本仍使用 64 MiB 的编码后消息大小限制。文本片段通过 `UserMessageTextElement` 携带可选的 UTF-8
字节区间（span）；区间列表为空时，保持纯
文本的线格式（wire encoding）。用户消息摘要会保留文本和图像回显中的
有序内容及客户端 ID。

请显式选择 `StartIfIdle`、`Steer` 或 `Queue`；受理结果会区分
已启动、已引导、重复和已排队。为每个逻辑输入持久化一个唯一的客户端消息 ID，
并在核对结果不确定的提交时保持该 ID 不变。
成功表示已受理，而非已完成。`interrupt_turn` 针对
单个线程/轮次，不会停止线程或删除已排队的输入。重复
受理仅在提供原始轮次 ID 时公开该 ID。其线格式中的轮次状态
由后端合成，并不描述当前生命周期状态；
请重新加载历史记录或观察 Attach，而不要将回执视为活动轮次。

`MutationError::InvalidRequest` 表示本地验证在发送请求前
将其拒绝。`OutcomeUnknown` 保留原始错误：即使服务器报错，也可能发生在
受理之后，因此仅凭状态码无法证明请求被拒绝。格式错误的成功回复
以及响应 ID 不匹配，也意味着结果不确定。不会执行自动重试；
丢弃待完成的调用不会撤销远程任务。应先与服务器状态核对，
再判断是否可以安全地再次尝试。其他输入类型、配置
覆盖和自动结果核对尚未实现。

attach 示例接受两个额外的可选参数，用于在附加连接建立后显式发送
一条消息：已持久化的客户端消息 ID 和文本。它使用
`StartIfIdle`，在受理期间持续消费事件，并且只打印脱敏后的事件类型：

```sh
cargo run -p codex-cloud-client --example attach -- "$CODEX_CLOUD_GRPC_ENDPOINT" "$CODEX_CLOUD_THREAD_ID" "$CODEX_CLOUD_MESSAGE_ID" 'Explain this project'
```

`prewarm_default_thread` 在默认托管
云环境中准备一个普通的编码线程，可选指定模型/提供方。它返回原生
线程标识和解析后的设置，无需单独调用激活远程过程调用（RPC）。服务在受理第一条用户消息时，
会使该线程可被发现。
执行器（executor）的选择和路径由服务管理；调用方不提供本地当前工作目录（cwd）、
工作区根目录、自定义配置或 Aeon 模式。此 API 不会请求
临时线程。预热（prewarm）请求仅发送一次；超时、断开连接或格式错误的响应
可能会留下一个已准备好的线程，而调用方未收到其标识。不会自动重试
或清理。