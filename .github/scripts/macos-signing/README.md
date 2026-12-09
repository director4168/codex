<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 预配（Provisioned）命令行工具（CLI）的签名身份

预配 CLI 有两个刻意分开的标识符：

| 用途                               | 标识符                      |
| ------------------------------------- | ------------------------------- |
| 代码签名标识符（Code-signing identifier） | `codex`                         |
| 包标识符（Bundle identifier）           | `com.openai.codex.cli`          |
| 预配应用 ID（App ID）和钥匙串组（keychain group） | `<TeamID>.com.openai.codex.cli` |

代码签名标识符保留了对现有登录钥匙串（login keychain）条目的访问权限，这些条目的访问规则要求使用原始 CLI 身份。为 CLI 添加应用包（app bundle）不得改变该标识符。包标识符、应用 ID、授权项（entitlements）、预配描述文件（profile）和获批证书仍须各自独立验证。本机验证（native-verification）密钥使用预配钥匙串组；它们不会取代现有登录钥匙串的凭据访问规则。

即使更改新二进制文件的指定要求（designated requirement），使其接受这两个标识符，也无法让它满足现有条目对 `codex` 的要求。由以 `com.openai.codex.cli` 身份签名的二进制文件创建的条目属于另一种兼容性情况：恢复使用 `codex` 并不会自动授予对这些条目的访问权限。

签名后端在为应用包签名时，必须遵循显式指定的 `--binary-identifier`。封装程序（wrapper）对应用包签名一次；rcodesign 对其元数据和资源进行签名封存，同时保留 `codex` 作为主可执行文件的身份。发布工具的制品 URI（artifact URI）和 SHA-256 摘要固定在签名环境配置中。

## 发布验证

启用 `CODEX_PROVISIONED_MACOS_CANDIDATE` 后，当两种架构的软件包均通过现有的签名、授权项、预配描述文件、架构、公证票据装订（stapling）、门禁（Gatekeeper）和软件包冒烟检查（package-smoke checks）后，标签发布流程会自动发布预配归档文件和带版本号的 `codex-provisioned` 清单（manifest）。如果已启用的预配构建未通过验证，则会阻止发布。

签名驱动程序测试使用生成的凭据和桩化（stubbed）的本机工具。这些测试涵盖签名命令契约和失败处理。身份变更后的实际钥匙串访问和凭据恢复需要进行运行时测试；这些单元测试无法确认该行为。