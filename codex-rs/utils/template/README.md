<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-utils-template

用于提示词（prompt）和文本资源的轻量级严格字符串模板（string templating）库。

支持的语法：

- `{{ name }}` 用于占位符插值（placeholder interpolation）
- `{{{{` 表示字面量（literal）`{{`
- `}}}}` 表示字面量 `}}`

该库刻意采用严格规则：

- 占位符格式错误时，解析（parsing）失败
- 缺少值时，渲染（rendering）失败
- 存在重复值时，渲染失败
- 存在模板未使用的多余值时，渲染失败

## 示例

```rust
use codex_utils_template::Template;
use codex_utils_template::render;

let template = Template::parse(
    "Hello, {{ name }}.\nLiteral braces: {{{{ and }}}}.\nMode: {{ mode }}",
)?;

let rendered = template.render([
    ("name", "Codex"),
    ("mode", "strict"),
])?;

assert_eq!(
    rendered,
    "Hello, Codex.\nLiteral braces: {{ and }}.\nMode: strict"
);

let one_shot = render("Hi {{ who }}!", [("who", "there")])?;
assert_eq!(one_shot, "Hi there!");
# Ok::<(), Box<dyn std::error::Error>>(())
```