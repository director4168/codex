<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 配置 JSON 模式（JSON Schema）

我们根据 `ConfigToml` 类型为 `~/.codex/config.toml` 生成 JSON 模式，
并将其提交到 `codex-rs/core/config.schema.json`，以便与编辑器集成。

当你更改 `ConfigToml`（或嵌套配置类型）中的任何字段时，
请重新生成模式：

```
just write-config-schema
```