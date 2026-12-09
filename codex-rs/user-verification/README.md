<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 原生硬件测试（Native hardware test）

`tests/hardware.rs` 使用真实的持久化安全隔区（Secure Enclave）密钥测试 macOS 提供程序（provider）：创建并重新加载密钥、验证签名、取消认证请求，以及使用同一密钥为新的质询（challenge）签名。默认情况下会跳过此测试。

请在已录入指纹且屏幕盖打开的实体触控 ID（Touch ID）Mac 上运行。使用现有的**隔离开发应用（isolated development app）**，该应用须具有有效的预置描述文件（provisioning profile）和钥匙串共享（Keychain Sharing）授权（entitlements），并使用其 Apple 开发（Apple Development）签名身份（signing identity）。
此测试不使用钱包（Wallet）账户，也不会提交购买请求。每次只运行一个实例；它会保留 `codex-user-verification-hardware-test` 密钥命名空间（namespace），并在测试前后移除该命名空间中的密钥。

在仓库根目录中，将 `TEMPLATE_APP` 设置为该已签名的开发 `.app` 的路径，将 `SIGNING_IDENTITY` 设置为其签名身份，然后在 Bash 中运行以下命令。仅对运行器（runner）签名是不够的：测试可执行文件本身也需要预置描述文件和授权。

```bash
set -euo pipefail
: "${TEMPLATE_APP:?Set the path to the isolated signed development app}"
: "${SIGNING_IDENTITY:?Set its Apple Development identity}"
run_dir=$(mktemp -d)
app="$run_dir/HardwareTest.app"
(cd codex-rs && cargo build --locked -p codex-user-verification --test hardware \
  --message-format=json) > "$run_dir/build.jsonl"
binary=$(jq -r 'select(.reason == "compiler-artifact" and .target.name == "hardware" and .executable != null) | .executable' "$run_dir/build.jsonl")
mkdir -p "$app/Contents/MacOS"
cp "$binary" "$app/Contents/MacOS/hardware"
cp "$TEMPLATE_APP/Contents/Info.plist" "$app/Contents/Info.plist"
cp "$TEMPLATE_APP/Contents/embedded.provisionprofile" "$app/Contents/embedded.provisionprofile"
/usr/libexec/PlistBuddy -c 'Set :CFBundleExecutable hardware' "$app/Contents/Info.plist"
codesign -d --xml --entitlements - "$TEMPLATE_APP" > "$run_dir/entitlements.plist"
codesign --force --options runtime --entitlements "$run_dir/entitlements.plist" \
  --sign "$SIGNING_IDENTITY" "$app"
codesign --verify --strict "$app"
echo "Test bundle: $app"
"$app/Contents/MacOS/hardware" --ignored --exact \
  persisted_key_signing_cancellation_and_retry --nocapture --test-threads=1
```

在首次出现提示时使用触控 ID，然后移开手指。不要对**取消**提示执行任何操作，观察它是否出现并自行关闭。在**重试签名**提示出现时认证一次。断言（assertion）通过即表示两次签名、取消结果和密钥移除均已验证；确认可见提示确实消失是测试中需要操作人员完成的部分。提前中断会导致测试失败，而不会被视为取消。

如果发出取消请求十秒后仍未返回，看门狗（watchdog）会以失败状态退出，而不是一直挂起。强制退出后，停止所有残留的测试进程，并使用同一个已签名的应用包（bundle）移除预留密钥：

```bash
CODEX_HARDWARE_TEST_CLEANUP=1 "$app/Contents/MacOS/hardware" --ignored --exact \
  persisted_key_signing_cancellation_and_retry --nocapture --test-threads=1
```

此测试覆盖原生提供程序。它不测试 app-server 路由（routing）、用户界面（UI）状态、合盖后的恢复，或托管式钱包流程的完成。