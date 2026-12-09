<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-utils-stream-parser

用于增量解析（incremental parsing）流式文本（streamed text）的轻量级、无依赖工具集。

**免责声明**：这段代码相当复杂，Codex 未能成功编写，因此在更新代码之前，请务必
深入理解它，不要盲目信任 Codex 对它的处理。修改代码时，欢迎同步更新
文档

## 提供的功能

- `StreamTextParser`：供消耗字符串分块（string chunks）的增量解析器使用的特征（trait）
- `InlineHiddenTagParser<T>`：隐藏行内标签（inline tags）并提取其内容的泛型解析器（generic parser）
- `CitationStreamParser`：用于 `<oai-mem-citation>...</oai-mem-citation>` 的便捷封装（convenience wrapper）
- `strip_citations(...)`：用于非流式字符串的一次性处理辅助函数
- `Utf8StreamParser<P>`：用于原始 `&[u8]` 流的适配器（adapter），这些流可能会拆分 UTF-8 码点（code points）

## 为什么需要它

一些模型输出以流的形式到达，其中可能包含跨分块边界拆分的隐藏标记（hidden markup）（例如
`<oai-mem-citation>...</oai-mem-citation>`）。独立解析每个分块
是不正确的，因为标签可能被拆分（`<oai-mem-` + `citation>`）。

这个包（crate）会跨分块保留解析器状态，返回可安全地立即渲染的可见文本，
并单独提取隐藏的载荷（payloads）。

## 示例：流式处理引用（citation）

```rust
use codex_utils_stream_parser::CitationStreamParser;
use codex_utils_stream_parser::StreamTextParser;

let mut parser = CitationStreamParser::new();

let first = parser.push_str("Hello <oai-mem-");
assert_eq!(first.visible_text, "Hello ");
assert!(first.extracted.is_empty());

let second = parser.push_str("citation>doc A</oai-mem-citation> world");
assert_eq!(second.visible_text, " world");
assert_eq!(second.extracted, vec!["doc A".to_string()]);

let tail = parser.finish();
assert!(tail.visible_text.is_empty());
assert!(tail.extracted.is_empty());
```

## 示例：流式处理含有被拆分的 UTF-8 码点的原始字节

```rust
use codex_utils_stream_parser::CitationStreamParser;
use codex_utils_stream_parser::Utf8StreamParser;

# fn demo() -> Result<(), codex_utils_stream_parser::Utf8StreamParserError> {
let mut parser = Utf8StreamParser::new(CitationStreamParser::new());

// "é" split across chunks: 0xC3 + 0xA9
let first = parser.push_bytes(&[b'H', 0xC3])?;
assert_eq!(first.visible_text, "H");

let second = parser.push_bytes(&[0xA9, b'!'])?;
assert_eq!(second.visible_text, "é!");

let tail = parser.finish()?;
assert!(tail.visible_text.is_empty());
# Ok(())
# }
```

## 示例：自定义隐藏标签

```rust
use codex_utils_stream_parser::InlineHiddenTagParser;
use codex_utils_stream_parser::InlineTagSpec;
use codex_utils_stream_parser::StreamTextParser;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Tag {
    Secret,
}

let mut parser = InlineHiddenTagParser::new(vec![InlineTagSpec {
    tag: Tag::Secret,
    open: "<secret>",
    close: "</secret>",
}]);

let out = parser.push_str("a<secret>x</secret>b");
assert_eq!(out.visible_text, "ab");
assert_eq!(out.extracted.len(), 1);
assert_eq!(out.extracted[0].content, "x");
```

## 已知限制

- 标签按字面匹配，且区分大小写
- 不支持嵌套标签
- 流可能返回空对象。