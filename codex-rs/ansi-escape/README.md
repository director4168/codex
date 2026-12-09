<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# oai-codex-ansi-escape

用于封装以下库功能的小型辅助函数：
<https://crates.io/crates/ansi-to-tui>：

```rust
pub fn ansi_escape_line(s: &str) -> Line<'static>
pub fn ansi_escape<'a>(s: &'a str) -> Text<'a>
```

优点：

- 不会在整个终端用户界面（TUI）包（crate）的作用域（scope）中引入 `ansi_to_tui::IntoText`
- 如果 `IntoText` 返回 `Err`，我们会调用 `panic!()` 并记录日志，同时记录该错误，以便
  调用方不必处理它