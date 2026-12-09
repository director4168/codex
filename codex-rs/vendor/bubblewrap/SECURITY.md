<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

## bubblewrap 项目的安全与信息披露政策（Security and Disclosure Information Policy）

bubblewrap 项目遵循 Containers 项目的[安全与信息披露政策](https://github.com/containers/common/blob/HEAD/SECURITY.md)。

### 系统安全

如果 bubblewrap 被设置为 setuid root，那么其目标是：不允许恶意本地用户执行任何在允许非特权用户（unprivileged users）创建新用户命名空间（user namespaces）的内核（kernel）上无法执行的操作。
例如，[CVE-2020-5291](https://github.com/containers/bubblewrap/security/advisories/GHSA-j2qp-rvxj-43vj)
被视为 bubblewrap 的安全漏洞（security vulnerability）。

如果 bubblewrap 未被设置为 setuid root，那么它就不是用户与操作系统（OS）之间的安全边界（security boundary），因为 bubblewrap 能执行的任何操作，恶意用户同样可以通过编写自己的、功能等同于 bubblewrap 的工具来执行。

自 0.11.2 起，除非使用 `-Dsupport_setuid=true` 选项编译，否则 setuid root 支持默认禁用。在此模式下，如果二进制文件（binary）被设置为 setuid，bubblewrap 将拒绝运行。对于以这种方式构建的二进制文件，可以安全地忽略任何被描述为仅影响 setuid 模式的 bubblewrap CVE。这是打包 bubblewrap 的推荐方式。

### 沙箱（Sandbox）安全

bubblewrap 是用于构建沙箱环境的工具包（toolkit）。
bubblewrap 并不是一个完整、现成且具有特定安全策略（security policy）的沙箱。

bubblewrap 的某些使用场景需要在沙箱与真实系统之间建立安全边界；其他使用场景则希望能够为沙箱内的进程更改文件系统（filesystem）的布局，但并不旨在建立安全边界。
因此，沙箱内进程与宿主系统（host system）之间的防护级别完全由传递给 bubblewrap 的参数决定。

无论哪个程序负责为 bubblewrap 构造命令行参数（command-line arguments）（通常是 Flatpak、libgnome-desktop、sandwine 之类的较大型框架，或临时编写的脚本），它都有责任定义自己的安全模型（security model），并选择适当的 bubblewrap 命令行参数来实现该安全模型。

例如，
[CVE-2017-5226](https://github.com/flatpak/flatpak/security/advisories/GHSA-7gfv-rvfx-h87x)
（其中，Flatpak 应用可以使用 `TIOCSTI` ioctl 向父终端发送输入）被视为 Flatpak 的漏洞，而不是 bubblewrap 的漏洞。