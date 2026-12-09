---
name: create-statusline
description: Build and enable a custom MCP statusline for the Codex CLI. Use when someone wants a provider that displays information in the terminal footer.
---
<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->


帮助用户选择要显示的内容。如果现有的标准输入输出（stdio）MCP 服务器已掌握所需数据，并且已进行全局配置或由已安装的插件提供，则复用该服务器。对于新的提供程序（provider），复制 [Python 入门模板](assets/statusline.py) 并编辑 `render`。本技能随附的 [TypeScript 参考文档](references/statusline.d.ts) 描述了快照（snapshot）和用户界面树（UI tree）。如果这些文件与工作区不在同一台机器上，请使用下述协议在工作区中编写提供程序。

### 声明页脚

在 `tools/list` 中，为每个工具声明且仅声明一个有效的状态行（statusline）入口点（entrypoint）。使用稳定的服务器名称和工具名称来保存选择。设置 `_meta["openai/ui"].entrypoints`，使其包含 `{"type":"statusline","resourceUri":"ui://my-statusline/footer"}`。工具的标题就是选择器中显示的标签。

### 可用的用户界面元素

`row`、`col` 和 `box` 都需要指定 `gap`，其值为 0 到 2^53 − 1 之间的整数。

- `col`：垂直堆叠各项。将每个字段放在各自的 `text` 或 `row` 元素中。间距为零时，字段显示在连续的行上；间距为一时，字段之间留出一个空行。相邻的裸字符串会渲染在一起。
- `row`：水平排列各项。间距以终端列为单位。设置 `wrap: "wrap"` 可允许各项换行，并使用 `justify` 来设置各项在每一行上的位置。
- `box`：通过可选的 `direction` 在运行时选择轴向，默认值为 `col`。设置 `direction: "row"` 时，该容器接受行属性，并将相邻的字符串组合成一个弹性布局项（flex item）。
- `spacer`：在行内的字段之间放置 `{"type":"spacer"}`，将后续字段推向右侧。换行后，每行中的间隔元素会共享该行的剩余宽度，且行间距设置会应用于间隔元素的两侧。在高度由内容决定的列中，间隔元素会占据一个位置，并保留常规间距。
- `text`：组合带样式的文本。设置 `preserveWhitespace: true` 可保留带样式子元素之间的缩进、连续空格和制表符。将 `maxLines` 设置为 1 到 2^53 − 1 之间的整数，可限制换行后的文本块行数。有隐藏行时，可见文本块会以不带链接的省略号结尾。在同一元素上，行数截断优先于 `preserveWhitespace`。
- `bold`：以粗体渲染子元素。
- `italic`：以斜体渲染子元素。
- `underline`：为子元素添加下划线。
- `code`：显示命令和路径，支持与 `text` 相同的子元素。在 `code` 中嵌套 `bold` 可强调某个参数。代码元素会保留子元素之间的空格和换行符，按每八列一个制表位展开制表符，并使用终端主题的代码颜色。
- `link`：使用 `props.href` 将子元素链接到一个绝对 HTTP(S) URL。
- `badge`：显示简短的状态标签，例如 `{"type":"badge","props":{"color":"success"},"children":["passing"]}`。徽章接受一个字符串、一个图标，或两者各一个（顺序不限）。它会折叠标签中的空白字符，并保持单行显示。若要在标签前显示勾选图标，请使用 `[{"type":"icon","props":{"name":"check"}},"passing"]` 作为子元素。徽章颜色默认为 `secondary`，也可以是 `info`、`success`、`warning` 或 `danger`。
- `icon`：渲染参考文档中由 `IconName` 指定的静态字形。图标可在文本中内联显示，并继承周围的样式。
- `list`：使用 `{"type":"list","children":["build","test"]}` 显示项目符号列表。将 `props.marker` 设置为 `"number"` 可从一开始编号，设置为 `"none"` 则不显示标记。每个直接子元素对应一个列表项。换行后的文本与列表项文本对齐。
- `list-item`：将带样式的片段组合成一个列表项，例如 `{"type":"list-item","children":["run ",{"type":"code","children":["tests"]}]}`。
- `string`：裸 JSON 字符串会渲染为字面文本。

### 一般行为

Codex 通过 `resources/read` 请求已声明的 URI。从 `params._meta["com.openai/codex-statusline-state"]` 读取当前显示的会话线程（thread）的快照。在该 URI 处返回且仅返回一个文本资源，其 MIME 类型为 `application/json`，内容为 JSON 编码的用户界面树。可选的账户和用量字段可能不存在。值为 `null` 的树会清空页脚。

使用 `spacer` 或 `maxLines` 等较新功能之前，请检查渲染客户端的 `app.cli_version`。如果无法确定是否支持，或者不支持，请返回一个字面字符串作为整棵树。不受支持的标签或属性会导致整个响应无效。

使用命名的主题颜色或状态颜色，以适配用户的主题。Codex 接受的用户界面树 JSON 最大为 64 KiB，UTF-8 叶节点文本最大为 16 KiB，非空节点最多为 256 个，深度最大为 16（根节点深度为 0）。

#### 刷新时机与错误

Codex 对快照变更采用 300 ms 的防抖（debounce）处理。即使快照保持不变或持续变化，它也会在上一次成功读取完成后的一秒钟进行刷新。

每次读取尝试的时限为 5 秒。对于超时和应用服务器（app-server）错误，Codex 最多重试两次，依次延迟 1 秒和 2 秒。超时的读取必须在延迟期间返回，Codex 才能开始下一次尝试。无效响应和传输故障会立即停止读取器。发生故障后，在 `/statusline` 中重新选择提供程序以重启读取器。

### 启用并验证

通过已安装的插件安装提供程序，或在已连接的应用服务器主机上注册 stdio 命令。例如，在该主机上运行 `codex mcp add my-statusline -- python3 -u /absolute/path/to/statusline.py`，并使用主机可访问的路径和解释器。如果工作区位于独立的执行器上，请向用户提供要复制到主机的提供程序文件，以及要在该主机上运行的命令。在已连接的应用服务器上的 `/experimental` 中启用**自定义状态行（Custom status line）**，然后重启终端用户界面（TUI）。

使用具有代表性的快照测试 `tools/list` 和 `resources/read`。添加服务器后，在其工作区中开始新对话以连接该服务器。打开 `/statusline`，选择**选择状态行提供程序（Choose a status line provider）**，然后选择该提供程序。验证切换线程时，显示的输入是否随之变化。如果发现过程失败，请先关闭提供程序选择器，再按 F2 查看清单和服务器查找警告。如果发现过程已完成但缺少该提供程序，请检查 `tools/list` 中的入口点元数据。编辑 Python 文件后，重启其 stdio 进程以加载更改。