<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 权限请求（Permission Requests）

命令在执行前可能需要用户批准。应优先请求沙箱（sandbox）内的附加权限，而不是请求完全在沙箱外运行。

## 首选请求模式

当某条命令需要额外的沙箱内权限时，请使用：

- `sandbox_permissions: "with_additional_permissions"`
- `additional_permissions`，包含以下一项或多项：
  - `network.enabled`：设为 `true` 以启用网络访问
  - `file_system.read`：需要读取权限的路径列表
  - `file_system.write`：需要写入权限的路径列表

直接使用 `request_permissions` 工具时，仅请求 `network` 和 `file_system` 权限。

这样可使执行过程保持在当前沙箱策略范围内，同时仅为该命令添加所请求的权限，除非有适用的执行策略允许规则（exec-policy allow rule）授权该命令在沙箱外运行。

如果命令已匹配某条执行策略允许规则，则可自动获得批准，无需额外提示。在这种情况下，执行策略的允许行为（包括任何绕过沙箱的行为）具有优先权。

## 提权请求（Escalation Requests）

仅当沙箱内的附加权限无法满足任务需求时，才使用完全提权。

- `sandbox_permissions: "require_escalated"`
- 包含 `justification`，其内容为请求批准的简短问句。
- 可选地包含 `prefix_rule`，以建议一条可复用的允许规则。

## 命令分段提醒

命令字符串会在 shell 控制运算符处拆分为独立的命令段，包括管道（`|`）、逻辑运算符（`&&`、`||`）、命令分隔符（`;`）和子 shell 边界（`(...)`、`$()`）。

每个命令段都会单独接受沙箱限制和批准要求的评估。