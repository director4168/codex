<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 标题（Headers）、主要文本（Primary text）和次要文本（Secondary text）

- **标题：** 使用 `bold`。对于具有不同标题层级的 Markdown，保留 `#` 符号。
- **主要文本：** 使用默认样式。
- **次要文本：** 对共用的页脚说明和状态行使用 `style::secondary_text_style()`。
  当终端调色板（terminal palette）已知时，它会确定一种清晰可读的柔和前景色（foreground color），
  并清除继承的暗淡和粗体修饰符。其他次要界面区域仍可使用 `dim`。

- **键盘提示（Keyboard hints）：** 使用 `key_hint` 文本片段辅助函数，生成紧凑、统一加粗的快捷键标签
  和清晰可读的次要说明。标签中的 `+`、`/` 和组合键分隔符也应包含在强调范围内。
  `?` 快捷键参考使用清晰可读的强调色（accent color）按键标签，
  不加粗。使用 `·` 分隔输入编辑器页脚中的操作。
  例如，根据 Escape 绑定的显示标签和操作
  `close` 构建 `esc close`。不要在视图或模型稿中直接键入 `Esc`，也不要单独选择按键颜色。

# 前景色

- **默认：** 大多数情况下，使用默认前景色即可。`reset` 可以帮助恢复默认前景色。
- **活动控件和输入强调：** 使用 `style::accent_style()`；
  对于已绘制背景的界面区域上的文本，使用 `style::accent_color_on(background)`。
- **语义状态（Semantic statuses）：** 使用 `style::status_style(StatusTone)`；对于颜色有限的调色板，
  仍以终端自身的 ANSI 颜色作为回退方案。
- **成功和新增：** 使用 ANSI `green`。
- **错误、失败和删除：** 使用 ANSI `red`。
- **Codex：** 使用 ANSI `magenta`。

# 避免事项

- 避免使用未经检查的自定义前景色。对于颜色源自主题的文本，使用 `style::readable_color_on(color, background)`，
  并传入实际绘制在文本后方的背景色。`None` 表示
  终端背景；对比度检查会将颜色降级纳入考量。当
  背景未知时，会保留受支持的主题颜色，而不是进行猜测。
  通用代码渲染器会保留已配置的语法前景色；差异（diff）渲染则会根据
  新增和删除区域的填充色来确定这些前景色。
- 避免使用 ANSI `black` 和 `white` 作为前景色，因为默认终端主题颜色的效果更好。（如需恢复这些默认颜色，可使用 `reset`。）例外情况是，你需要在手动着色的背景上进行对比渲染。
- 避免使用 ANSI `blue` 和 `yellow`，因为目前样式指南未使用它们。优先使用上面提到的前景色。

（`clippy.toml` 中有一些规则，会尝试检测这些问题。）

# 菜单说明

- 内置选项说明和禁用选项解释应尽量简洁，末尾不加
  句号。
- 当说明需要多句话时，保留正常标点，包括最后的句号。
  不要为了合并句子而牺牲清晰度。
- 外部提供的说明应保持原样。