<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-protocol

此包（crate）定义了 Codex CLI 所用协议（protocol）的“类型（types）”，既包括用于 `codex-core` 和 `codex-tui` 之间通信的“内部类型（internal types）”，也包括用于 `codex app-server` 的“外部类型（external types）”。

此包应尽量减少依赖项（dependencies）。

理想情况下，我们应避免在此包中加入“实质性业务逻辑（material business logic）”，因为我们始终可以在其他包中引入 `Ext` 风格的特征（traits）来为类型添加功能。