<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

bubblewrap 0.11.2
=================

发布日期：2026-04-23

缺陷修复：

  * 在 setuid 模式下，不再以可转储（dumpable）状态运行设置过程中的低权限部分，
    因为该状态允许进程被 ptrace 跟踪，可能导致问题。
    此漏洞编号为 CVE-2026-41163，由 François Diakhate 报告。

功能增强：

  * 新增构建选项 `-Dsupport_setuid`，设置为 false（默认值）时，
    会禁用对 setuid 的支持。使用此设置构建的二进制文件
    如果被设置为 setuid，将拒绝运行。我们建议以这种方式构建
    常规的 bubblewrap 二进制文件，这样就可以安全地
    忽略任何仅影响 setuid 模式的安全问题。

bubblewrap 0.11.1
=================

发布日期：2026-03-21

缺陷修复：

  * 重置 `SIGCHLD` 的信号处置方式（disposition），使 bwrap 在由忽略该信号的进程
    （例如 Erlang 或 volumeicon）启动时，恢复正常的子进程（subprocess）管理
    (#705, Joel Pelaez Jorge)

  * 使用 `--userns 0`、`--userns2 0` 或 `--pidns 0` 时，不再忽略这些选项
    (#731, Daniel Cazares)。
    请注意，对于这些用途，仍建议使用编号 ≥ 3 的文件描述符（fd），
    以避免与容器（container）内的命令将继承的 stdin、stdout、stderr
    混淆。

  * 修复一条错误消息中的语法问题 (#694, J. Neuschäfer)

  * 修复文档中的一个失效链接 (#729, Aaron Brooks)

内部变更：

  * 在 Github Actions 配置中启用用户命名空间（user namespaces），修复使用较新版本 Ubuntu 时
    出现的持续集成（CI）回归问题 (#728, Joel Pelaez Jorge)

  * 使注释更清晰 (#737, Simon McVittie)

bubblewrap 0.11.0
=================

发布日期：2024-10-30

依赖项：

  * 移除 Autotools 构建系统。现在构建时需要
    Meson ≥ 0.49.0。(#625, Hugo Osvaldo Barrera)

  * 对于 bash-completion 用户，建议使用 bash-completion ≥ 2.10。
    使用较旧的 bash-completion 时，bubblewrap 可能会将补全文件安装到
    `${prefix}` 之外，除非使用 `-Dbash_completion_dir=…` 覆盖该位置。

功能增强：

  * 新增 `--overlay`、`--tmp-overlay`、`--ro-overlay` 和 `--overlay-src`
    选项，允许创建叠加挂载（overlay mounts）。
    当 bubblewrap 以 setuid 方式安装时，此功能不可用。
    (#412, #663; Ryan Hendrickson, William Manley, Simon McVittie)

  * 新增 `--level-prefix` 选项，生成的输出可由
    `logger --prio-prefix` 和 `systemd-cat --level-prefix=1` 等工具解析
    (#646, Simon McVittie)

缺陷修复：

  * 对文件或套接字（socket）进行输入/输出（I/O）操作时处理 `EINTR` (#657, Simon McVittie)

  * 不再对套接字控制消息数据的对齐方式作出假设
    (#637, Simon McVittie)

  * 消除部分 Meson 弃用警告 (#647, @Sertonix)

  * 将文档中的 URL 更新为 https (#566, @TotalCaesar659)

  * 改进测试与 busybox 的兼容性 (#627, @Sertonix)

  * 改进与 Meson < 1.3.0 的兼容性 (#664, Simon McVittie)

内部变更：

  * 统一使用 `<stdbool.h>` 处理布尔值 (#660, Simon McVittie)

  * 避免 `-Wshadow` 编译器警告 (#661, Simon McVittie)

  * 更新 Github Actions 配置 (#658, Simon McVittie)

----

另请参阅 <https://github.com/containers/bubblewrap/releases>