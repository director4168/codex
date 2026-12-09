<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-mermaid

独立、具有明确限制的 Mermaid 文本渲染器（text renderer）。
它使用现有的 `unicode-width` 依赖；无需 Mermaid 运行时（runtime），也无需新增外部
生产依赖。

## 支持的子集

| 类别                            | 支持的语法                                                                                                                                                                                                                                                                                                                                                                                                                     |
| --------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `flowchart`, `graph`              | TD/TB（默认）、BT、LR、RL；矩形 `[label]`、判断（decision）`{label}` 和体育场形（stadium）`([label])` 节点（node）；实线 `-->`/`---`/`<-->` 和虚线 `-.->`/`-.-`/`<-.->` 边（edge）；竖线分隔的标签（label）和带空格的有向中缀标签（`-- text -->`、`-. text .->`）；`&` 扇出/扇入（fan-out/fan-in）、链、分支、合并、循环；由 `end` 结束的扁平命名 `subgraph title` 或 `subgraph ID[title]` 块，包括不同分组中节点之间的边 |
| `sequenceDiagram`                 | 隐式参与者（participant）、`participant`/`actor`、别名、`->`、`->>`、`-->`、`-->>`、`-x`、`--x`、自消息（self-message）、`Note over A[,B]`、嵌套的 `loop`/`alt`/`opt`/`critical`/`break`、每个 `alt` 中一个带标签的 `else`                                                                                                                                                                                                                         |
| `stateDiagram-v2`, `stateDiagram` | 扁平状态（state）、`state "label" as ID`、描述、带可选标签的有向转换（transition）、初始/终止 `[*]`、方向声明                                                                                                                                                                                                                                                                                             |
| `classDiagram`                    | `class ID`、多行成员体（member body）、`ID : member`、实线/虚线连接、关联（association）、继承（inheritance）、组合（composition）、聚合（aggregation）、依赖（dependency）、实现（realization）、用引号括起的端点基数（endpoint cardinality）、关系标签、方向声明                                                                                                                                                                                                      |
| `erDiagram`                       | 实体（entity）、多行属性体（attribute body）、`type name [PK, FK, UK] ["comment"]`、全部四种端点基数、标识/非标识关系（identifying/non-identifying relationship）、关系标签、方向声明                                                                                                                                                                                                                                  |

标识符（identifier）由 ASCII 字母开头，后接字母、数字或下划线。文本
支持普通 Unicode 和中日韩字符（CJK）。在流程图（flowchart）标签、带引号的
词元（token）和类体（class body）之外，支持整行 `%%` 注释和
以分号分隔的语句。时序图（sequence diagram）中的引号视为字面文本；类成员之间使用换行分隔，
其中的分号仍视为文本。成员体/属性体中的每个左花括号、成员和右花括号都需要
各自独立的语句（例如先写 `class Order {`，
随后是成员行，最后是 `}`）。类成员文本
保留在同一个分区（compartment）中，包括可见性（visibility）、签名（signature）和
返回类型。实体关系（ER）属性的类型和名称使用上述标识符语法。

流程图的节点和边标签可以用双引号括起。标签中支持字面量
和号（ampersand），解析后也支持可打印的标点符号。
引号可保护流程图标签分隔符，例如括号、竖线和
分号。流程图的节点和边标签支持将 `<br>`、`<br/>` 和 `<br />` 用作
换行。其他 HTML 和实体转义（entity escape）仍不受支持。

这些是明确限定的子集，并非完整的 Mermaid 兼容实现。复合状态（compound state）、
嵌套的流程图子图（subgraph）、连接到子图 ID 的边、子图局部方向、
其他形状、时序图激活（activation）和平行片段（parallel fragment）、
样式、前置元数据（front matter）、指令（directive）、其他 HTML、转义、组合字符/零宽字符（combining/zero-width character），
以及宽度不具可加性的连字（ligature）都会返回错误。调用方应在
发生任何错误时保留源文本；库绝不会返回不完整的图。

## 布局与表示法

图节点按声明/首次引用的顺序，沿请求的方向排列。
每条边都有独立的通道（lane）和端点位置。交叉处使用 `╪`，绝不
连接路径。判断节点在框内使用 `◇`；体育场形节点使用圆角框。水平布局
为每个端点预留文本间隔区（text gutter），这可能使相连的图变得很宽；
如果完整输出无法容纳，调用方会收到 `TooWide`。

类连接使用指向被引用类的箭头，使用 `◁`/`△` 表示继承/实现，
使用 `◆` 表示组合，使用 `◇` 表示聚合。端点基数显示在
相应类或实体旁的括号中。实体关系基数写作
`1`、`0..1`、`1..many` 或 `0..many`。实体关系实线连接表示标识关系；虚线连接
表示非标识关系。类成员以及实体关系的键/注释作为可读
文本原样显示，而非渲染器元数据（metadata）。

时序消息保持时间顺序。`->>`/`-->>` 使用 `▶`/`◀` 箭头头部，
`->`/`-->` 没有箭头头部，`-x`/`--x` 使用叉形端点。实线和虚线
笔画保持区分。消息穿过的生命线（lifeline）使用 `┼`；这并不表示接收者。
控制片段（control fragment）具有嵌套框架和明确的分支标签。注释横跨其
指定的参与者。状态使用独立的 `● initial` 和 `◎ final` 节点。

## 限制与评估

所有输入均限制为 16 KiB。图最多允许 16 个节点、24 条边（展开
`&` 分组后），每个节点最多 16 个成员。每个 `&` 分组最多允许 24 个节点引用。时序图最多允许 8 个参与者、64 个事件（包括片段边界），
以及 4 层片段。标签每行最多 40 个显示单元格（display cell）；标识符
最多 40 个 ASCII 字节。渲染画布（canvas）上限为 65,536 个单元格，
与调用方的最大宽度无关。库不执行任何输入/输出（I/O）。

在 `codex-rs` 中预览文件，可选择指定可用宽度：

```sh
cargo run -p codex-mermaid --example render -- 180 < diagram.mmd
```

运行 `just test -p codex-mermaid --lib`。测试覆盖每个
类别的复杂快照（snapshot）、关系端点、全部实体关系基数、宽度/错误边界、
截断的输入，以及在四种布局方向中的每一种下，对全部 512 个有向三节点
图中的每条边进行重建。

`render_spans` 以多行语义 `Node`、`Edge` 和
`Text` 片段（span）的形式返回相同布局。调用方应用自己的主题；该 crate 绝不输出 ANSI 转义序列。