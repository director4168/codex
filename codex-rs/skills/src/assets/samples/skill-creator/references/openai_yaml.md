<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# openai.yaml 字段（完整示例及说明）

`agents/openai.yaml` 是一种产品专用的扩展配置（config），供机器/运行框架（harness）读取，而非供智能体（agent）读取。其他产品专用配置也可以存放在 `agents/` 文件夹中。

## 完整示例

```yaml
interface:
  display_name: "Optional user-facing name"
  short_description: "Optional user-facing description"
  icon_small: "./assets/small-400px.png"
  icon_large: "./assets/large-logo.svg"
  brand_color: "#3B82F6"
  default_prompt: "Optional surrounding prompt to use the skill with"

dependencies:
  tools:
    - type: "mcp"
      value: "github"
      description: "GitHub MCP server"
      transport: "streamable_http"
      url: "https://api.githubcopilot.com/mcp/"

policy:
  allow_implicit_invocation: true
```

## 字段说明与约束

顶层约束：

- 所有字符串值都要加引号。
- 键名不要加引号。
- 对于 `interface.default_prompt`：根据技能（skill）生成一条有帮助的简短起始提示词（prompt）示例，通常为 1 句话。必须以 `$skill-name` 的形式明确提及该技能（例如，“使用 $skill-name-here 起草一份简洁的每周状态更新。”）。

- `interface.display_name`：在用户界面（UI）的技能列表和标签块（chips）中显示的面向用户的标题。
- `interface.short_description`：面向用户的简短界面说明（25–64 个字符），便于快速浏览。
- `interface.icon_small`：小图标资源的路径（相对于技能目录）。默认使用 `./assets/`，并将图标放在技能的 `assets/` 文件夹中。
- `interface.icon_large`：较大标志资源的路径（相对于技能目录）。默认使用 `./assets/`，并将图标放在技能的 `assets/` 文件夹中。
- `interface.brand_color`：用于界面强调元素（例如徽章）的十六进制颜色值。
- `interface.default_prompt`：调用技能时插入的默认提示词片段。
- `dependencies.tools[].type`：依赖项类别。目前仅支持 `mcp`。
- `dependencies.tools[].value`：工具或依赖项的标识符。
- `dependencies.tools[].description`：供人阅读的依赖项说明。
- `dependencies.tools[].transport`：当 `type` 为 `mcp` 时的连接类型。
- `dependencies.tools[].url`：当 `type` 为 `mcp` 时的 MCP 服务器 URL。
- `policy.allow_implicit_invocation`：当值为 false 时，默认不会将该技能注入
  模型上下文（context），但仍可通过 `$skill` 显式调用。
  默认值为 true。