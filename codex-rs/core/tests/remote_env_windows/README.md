<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# Windows 远程环境（remote-environment）测试

这个仅支持 Bazel 的 `test_codex` 集成测试（integration test）在固定版本的 Wine 下运行 Windows exec-server 测试夹具（fixture），并测试常规模型工具调用（tool-call）和远程执行（remote-execution）路径。

## 运行测试

```sh
bazel test \
  //codex-rs/core/tests/remote_env_windows:smoke-test \
  --test_output=errors
```

无需系统安装 Wine。每个进程都会获得全新的 `WINEPREFIX` 和隔离的 wineserver。

## 当前限制

- 尚未覆盖 ConPTY/TTY 行为。
- Wine 在运行时加载共享对象（shared objects）和 PE DLL，因此宿主机仍须提供声明的兼容 glibc 版本。
- 为简化起见，该目标（target）有意仅限于 x86-64。如果发现值得测试的 aarch64 特有行为，可以扩展支持范围。