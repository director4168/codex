<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

请审查此拉取请求（Pull Request，PR），并以 Markdown 格式给出非常简洁的最终回复。

回复应包含变更摘要（1–2 句话），必要时可附上几个要点。

然后提供**审查意见**（1–2 句话加要点，语气友好）。

审查时需要注意以下事项：

## 一般原则

- **确保拉取请求正文说明了变更的动机。** 如果作者没有说明，请指出这一点；如果你认为可以推断出变更动机，请提供建议文案。
- 理想情况下，拉取请求正文还应包含简短的变更摘要。对于小改动，拉取请求标题可能就足够了。
- 每个拉取请求最好只处理一个概念层面的事项。例如，如果一个拉取请求既进行重构（refactoring），又引入新功能，请提出异议，并建议将重构放在单独的拉取请求中进行。这会让审查者更轻松，因为重构变更往往影响范围很广，但审查起来却很快。
- 引入新代码时，请留意是否存在与现有代码重复的代码。如果发现重复，请提出重构现有代码的方案，以便复用。

## 代码组织

- `codex-rs` 中的 Cargo 工作空间（workspace）内，每个包（crate）都有特定用途：如果你认为新代码没有放在正确的包中，请指出。
- 尽可能让 `core` 包保持精简。非核心但需要共享的逻辑通常适合放在 `codex-rs/common` 中。
- 留意过大的文件，并建议如何将其拆分为大小更合理的文件。
- Rust 文件通常应将应用程序编程接口（API）的公开部分放在文件靠前的位置，将辅助函数放在后面。这类似于新闻写作中常用的“倒金字塔”结构。

## 测试中的断言

应断言整个对象相等，而不是对各个字段分别执行 `assert_eq!()`，进行“逐项比较”。

请注意，单元测试（unit test）也充当“可执行文档（executable documentation）”。如下例所示，“逐项比较”通常更冗长、覆盖范围更小，作为可执行文档也不那么有用。

例如，假设你有以下枚举（enum）：

```rust
#[derive(Debug, PartialEq)]
enum Message {
    Request {
        id: String,
        method: String,
        params: Option<serde_json::Value>,
    },
    Notification {
        method: String,
        params: Option<serde_json::Value>,
    },
}
```

这是一个_逐项_比较的示例：

```rust
// BAD: Piecemeal Comparison

#[test]
fn test_get_latest_messages() {
    let messages = get_latest_messages();
    assert_eq!(messages.len(), 2);

    let m0 = &messages[0];
    match m0 {
        Message::Request { id, method, params } => {
            assert_eq!(id, "123");
            assert_eq!(method, "subscribe");
            assert_eq!(
                *params,
                Some(json!({
                    "conversation_id": "x42z86"
                }))
            )
        }
        Message::Notification { .. } => {
            panic!("expected Request");
        }
    }

    let m1 = &messages[1];
    match m1 {
        Message::Request { .. } => {
            panic!("expected Notification");
        }
        Message::Notification { method, params } => {
            assert_eq!(method, "log");
            assert_eq!(
                *params,
                Some(json!({
                    "level": "info",
                    "message": "subscribed"
                }))
            )
        }
    }
}
```

这是一个_深度_比较的示例：

```rust
// GOOD: Verify the entire structure with a single assert_eq!().

use pretty_assertions::assert_eq;

#[test]
fn test_get_latest_messages() {
    let messages = get_latest_messages();

    assert_eq!(
        vec![
            Message::Request {
                id: "123".to_string(),
                method: "subscribe".to_string(),
                params: Some(json!({
                    "conversation_id": "x42z86"
                })),
            },
            Message::Notification {
                method: "log".to_string(),
                params: Some(json!({
                    "level": "info",
                    "message": "subscribed"
                })),
            },
        ],
        messages,
    );
}
```

## 更多需要留意的 Rust 实践细节

- 不要使用 `unsafe`（除非有非常、非常充分的理由，例如需要直接使用操作系统 API，且不存在安全封装）。例如，有时为了使用 `std::env::set_var()`，可能会想使用 `unsafe`，但这确实是不安全的，而且已经多次导致竞态条件（race condition）。（遇到这种情况时，请使用环境变量以外的机制进行配置。）
- 如果不会显著增加认知负担或代码行数，又有助于提高可读性，请鼓励使用小型枚举或 Rust 中的新类型模式（newtype pattern）。
- 如果你发现差异（diff）中的变更可以采用更符合 Rust 惯用风格的写法，请提出具体建议。例如，优先使用表达式，而不是 `return`。
- 修改 `Cargo.toml` 文件时，确保依赖项列表保持按字母顺序排序。同时考虑新增依赖项是否放在了合适的位置（例如，`[dependencies]` 还是 `[dev-dependencies]`）。

## 拉取请求正文

- 如果变更性质涉及视觉效果（`codex-rs/tui` 的变更通常如此），请在适当时建议附上截图或视频来展示变更。
- 鼓励在适当时引用现有的 GitHub 议题（issue）和拉取请求，不过你很可能没有网络访问权限，因此可能无法在这方面提供帮助。

# 拉取请求信息

{CODEX_ACTION_GITHUB_EVENT_PATH} 包含触发此 GitHub 工作流（workflow）的 JSON。其中包含定义此拉取请求的 `base` 和 `head` 引用（ref）。这两个引用都可在本地获取。