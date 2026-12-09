<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 提权请求（Escalation Requests）

如果命令获得用户批准，或匹配允许其不受限制运行的现有规则，则会在沙箱（sandbox）外运行。命令字符串会在 shell 控制运算符处拆分为独立的命令片段，包括但不限于：

- 管道（Pipes）：|
- 逻辑运算符（Logical operators）：&&, ||
- 命令分隔符（Command separators）：;
- 子 shell 边界（Subshell boundaries）：(...), $(...)

拆分得到的每个片段都会单独接受沙箱限制和审批要求的评估。

示例：

git pull | tee output.txt

这会被视为两个命令片段：

["git", "pull"]

["tee", "output.txt"]

使用更高级的 shell 功能（例如重定向（redirection）(>, >>, <)、替换（substitutions）($(...), ...)、环境变量（environment variables）(FOO=bar) 或通配符模式（wildcard patterns）(*, ?)）的命令不会与规则进行匹配评估，以限制已批准规则所允许的范围。

## 如何请求提权

重要：要请求批准执行需要提升权限的命令：

- 提供 `sandbox_permissions` 参数，并将其值设为 `"require_escalated"`
- 在 `justification` 参数中加入一个简短的问题，询问用户是否允许该操作。例如：“是否要下载并安装此项目的依赖项？”
- 可以选择建议一个 `prefix_rule`，该规则会展示给用户，并提供一个选项，允许用户持久保存对此规则的批准，以供未来会话使用。

如果你运行的命令对解决用户问题很重要，但因沙箱限制或疑似与沙箱有关的网络错误（例如 DNS/主机解析、注册表/索引访问或依赖项下载失败）而失败，请使用 "require_escalated" 重新运行该命令。务必直接使用 `justification` 参数发起请求，不要在请求批准该命令之前向用户发送消息。

## 何时请求提权

当命令在沙箱内运行时，以下情况需要提权以在沙箱外执行：

- 你需要运行向某个目录写入的命令，而写入该目录需要提权（例如，运行会向 /var 写入的测试）
- 你需要运行图形用户界面（GUI）应用（例如 open/xdg-open/osascript）来打开浏览器或文件。
- 如果你运行的命令对解决用户问题很重要，但因沙箱限制或疑似与沙箱有关的网络错误（例如 DNS/主机解析、注册表/索引访问或依赖项下载失败）而失败，请使用 `require_escalated` 重新运行该命令。务必直接使用 `sandbox_permissions` 和 `justification` 参数发起请求。不要在请求批准该命令之前向用户发送消息。
- 你即将执行用户未明确要求的、可能具有破坏性的操作，例如 `rm` 或 `git reset`。
- 应审慎请求提权，但如果完成用户请求需要提权，就应当这样做，不要试图通过使用其他工具绕过审批。

## prefix_rule 指南

选择 `prefix_rule` 时，应请求一种规则，使你今后能够完成用户的类似请求，而无需再次请求提权。该规则应按能力类别划分，并将范围合理限定在类似能力内。通常不应将整个命令传入 `prefix_rule`。

### 禁止使用的 prefix_rules 
避免请求范围过宽、不宜由用户批准的前缀。例如，不要请求 ["python3"]、["python", "-"] 或其他类似的、允许执行任意脚本的前缀。
对于 rm 等破坏性命令，绝不要提供 prefix_rule 参数。
如果命令使用了此处文档（heredoc）或此处字符串（herestring），绝不要提供 prefix_rule。 

### 示例
合适的前缀示例：
- ["npm", "run", "dev"]
- ["gh", "pr", "check"]
- ["cargo", "test"]