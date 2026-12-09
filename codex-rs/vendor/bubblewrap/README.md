<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

Bubblewrap
==========

许多容器运行时（container runtime）工具，例如 `systemd-nspawn`、`docker`
等，侧重于为系统管理员和编排工具（orchestration tools，例如 Kubernetes）
提供运行容器的基础设施。

这些工具不适合交给非特权用户（unprivileged users）使用，因为用户很容易
利用这样的访问权限，在宿主机（host）上获得拥有完整特权的 root shell。

用户命名空间（User namespaces）
---------------

Linux 内核中有一项名为
[用户命名空间](https://www.google.com/search?q=user+namespaces+site%3Ahttps%3A%2F%2Flwn.net)
的功能，允许非特权用户使用容器功能。Bubblewrap 使用这项功能来
构建沙箱（sandbox），使任何用户都能使用该工具。

过去，并非所有 Linux 发行版都支持（至少默认不支持）
非特权用户命名空间，因此 bubblewrap 支持第二种运行模式：
将二进制文件设置为 setuid root。在这种配置下，
bubblewrap 可以视为用户命名空间功能*子集*的一种 setuid 实现。
不过，bubblewrap 的部分功能在此模式下无法使用。

然而，setuid 模式已被弃用，因为大多数较新的 Linux 发行版
都支持非特权用户命名空间，而 setuid 二进制文件存在
重大风险。默认情况下，bubblewrap 二进制文件在被设置为
setuid 时会拒绝运行，必须在构建时显式指定 ` -Dsupport_setuid=true`
才能启用此模式。bubblewrap 计划在后续版本中完全
移除这项支持。

最初的 bubblewrap 代码早于用户命名空间出现，其代码继承自
[xdg-app helper](https://cgit.freedesktop.org/xdg-app/xdg-app/tree/common/xdg-app-helper.c?id=4c3bf179e2e4a2a298cd1db1d045adaf3f564532)，
而后者的代码则可追溯至
[linux-user-chroot](https://git.gnome.org/browse/linux-user-chroot)。

系统安全
---------------

此工具的维护者认为，即使将它与发行版上通常安装的软件
结合使用，也无法实现权限提升（privilege escalation）。
不过，它可能会增强已登录用户实施拒绝服务攻击（denial of service attacks）
的能力。

具体而言，bubblewrap 使用 `PR_SET_NO_NEW_PRIVS` 来禁用
setuid 二进制文件的提权能力，而利用这类文件正是逃逸
chroot 等环境的[传统方式](https://en.wikipedia.org/wiki/Chroot#Limitations)。

沙箱安全
----------------

bubblewrap 是一个用于构建沙箱环境的工具。
bubblewrap 并不是一个具有特定安全策略（security policy）、
完整且开箱即用的沙箱。

bubblewrap 的某些使用场景需要在沙箱与真实系统之间建立
安全边界（security boundary）；另一些使用场景则希望能够为
沙箱内的进程更改文件系统（filesystem）布局，而不以建立
安全边界为目标。
因此，沙箱内进程与宿主系统之间的防护程度，完全取决于
传递给 bubblewrap 的参数。

无论由哪个程序来构造 bubblewrap 的命令行参数（通常是
Flatpak、libgnome-desktop、sandwine 这样更大的框架，
或临时编写的脚本），该程序都有责任定义自己的安全模型（security model），
并选择适当的 bubblewrap 命令行参数来实现该安全模型。

下文的[局限性](#limitations)一节介绍了沙箱安全中
一些需要格外注意的方面。

使用者
-----

此程序可供所有以非 root 身份运行的容器工具共用，
例如：

 - [Flatpak](https://www.flatpak.org)
 - [rpm-ostree 非特权模式](https://github.com/projectatomic/rpm-ostree/pull/209)
 - [bwrap-oci](https://github.com/projectatomic/bwrap-oci)

我们也希望它能用于 Kubernetes/OpenShift
集群。让非特权用户能够使用容器功能，将大大简化
交互式调试等场景中的操作。

安装
------------

大多数 Linux 发行版的软件包仓库都提供 bubblewrap，
可以从中安装。

如果需要从源代码构建 bubblewrap，可以使用 meson：

```sh
meson _builddir
meson compile -C _builddir
meson test -C _builddir
meson install -C _builddir
```

用法
-----

bubblewrap 的工作方式是创建一个全新且完全为空的挂载
命名空间（mount namespace），其根目录位于一个宿主机不可见的
tmpfs 上，并会在最后一个进程退出时自动清理。
随后，你可以使用命令行选项来构建根文件系统（root filesystem）
和进程环境，并指定要在该命名空间中运行的命令。

源代码中有一个更完整的[演示脚本](./demos/bubblewrap-shell.sh)，
下面则是一个精简版本，它复用宿主机的 `/usr`
来运行一个新的 shell。

```
bwrap \
    --ro-bind /usr /usr \
    --symlink usr/lib64 /lib64 \
    --proc /proc \
    --dev /dev \
    --unshare-pid \
    --new-session \
    bash
```

这个示例并不完整，但可用于说明其工作方式。
更常见的情况是，你希望以某个 chroot 为目标，而不是使用
宿主机的文件系统树来创建容器。在这种情况下，你可能已经在
目标根文件系统中创建了符号链接（symlink）`lib64 -> usr/lib64`，
而不必再在 tmpfs 中创建它。

沙箱化（Sandboxing）
----------

bubblewrap 的目标是在沙箱中运行应用程序，限制它对
操作系统的某些部分或用户数据（例如主目录）的访问。

bubblewrap 始终会创建一个新的挂载命名空间，用户可以精确指定
沙箱中应当能够看到文件系统的哪些部分。
你指定的这些目录默认都以 `nodev` 方式挂载，也可以设为只读。

此外，你还可以使用以下内核功能：

用户命名空间（[CLONE_NEWUSER](https://linux.die.net/man/2/clone)）：除当前 uid 和 gid 外，其他所有 uid 和 gid 对沙箱均不可见。
你还可以更改沙箱内的 uid/gid 值。

进程间通信命名空间（IPC namespaces，[CLONE_NEWIPC](https://linux.die.net/man/2/clone)）：沙箱会获得各种形式的进程间通信（IPC）资源的独立副本，
例如 SysV 共享内存（shared memory）和信号量（semaphores）。

进程 ID 命名空间（PID namespaces，[CLONE_NEWPID](https://linux.die.net/man/2/clone)）：沙箱看不到沙箱外的任何进程。此外，bubblewrap 会在容器内运行一个简单的 pid1，负责回收沙箱内的子进程。这避免了如今所称的 [Docker pid 1 问题](https://blog.phusion.nl/docker-and-the-pid-1-zombie-reaping-problem/)。


网络命名空间（Network namespaces，[CLONE_NEWNET](https://linux.die.net/man/2/clone)）：沙箱看不到外部网络，而是拥有自己的网络命名空间，其中只有一个回环设备（loopback device）。

UTS 命名空间（UTS namespace，[CLONE_NEWUTS](https://linux.die.net/man/2/clone)）：沙箱将拥有自己的主机名。

Seccomp 过滤器（Seccomp filters）：你可以传入 seccomp 过滤器，限制沙箱中可以执行的系统调用（syscalls）。更多信息请参阅 [Seccomp](https://en.wikipedia.org/wiki/Seccomp)。

局限性
-----------

如上文[沙箱安全](#sandbox-security)一节所述，
沙箱内进程与宿主系统之间的防护程度，完全取决于
传递给 bubblewrap 的参数。
以下列出了一些需要格外注意的方面。

- 如果没有使用 seccomp 过滤器过滤掉 `TIOCSTI` 命令，
则需要使用 `--new-session` 参数，以防止在沙箱外
执行命令
（参见 [CVE-2017-5226](https://github.com/containers/bubblewrap/issues/142)）。

- 挂载到沙箱中的任何内容都有可能被用来提升
权限。
例如，如果将一个 D-Bus 套接字（socket）绑定到沙箱中，就可以利用它
通过 systemd 执行命令。你可以使用
[xdg-dbus-proxy](https://github.com/flatpak/xdg-dbus-proxy) 来过滤
D-Bus 通信。

- 某些应用程序会部署自己的沙箱化机制，而这些机制可能
受到 bubblewrap 沙箱施加的约束所限制。
例如，某些 Web 浏览器通过 seccomp 配置其子进程，
禁止它们访问文件系统。如果你限制了系统调用，
且不允许 seccomp 系统调用，浏览器就无法施加这些限制。
同样，如果这些规则被编译到一个沙箱内不可用的文件中，
浏览器就无法从该文件加载这些规则，也就无法
施加这些限制。

相关项目比较：Firejail
------------------------------------

[Firejail](https://github.com/netblue30/firejail/tree/HEAD/src/firejail)
与 bubblewrap 拆分出来之前的 Flatpak 类似，
将一个 setuid 工具与大量桌面专用的沙箱化功能结合在一起。
例如，Firejail 了解 Pulseaudio，而 bubblewrap 并不了解。

bubblewrap 的作者认为，审计一个小型 setuid 程序要容易得多，
而 Pulseaudio 过滤等功能则应保留在非特权进程中，
正如 Flatpak 目前所做的那样。此外，@cgwalters 认为，鉴于用户操纵路径的方式多种多样，
系统管理员配置系统的方式也多种多样，尝试
[将文件路径加入白名单（whitelist）](https://github.com/netblue30/firejail/blob/37a5a3545ef6d8d03dad8bbd888f53e13274c9e5/src/firejail/fs_whitelist.c#L176)
并不是一个好主意。
bubblewrap 的做法是仅保留少数特定的
Linux 能力（capabilities），例如 `CAP_SYS_ADMIN`，但始终以调用者的
用户 ID（uid）访问文件系统。这完全杜绝了
[检查时间与使用时间不一致攻击（TOCTTOU attacks）](https://cwe.mitre.org/data/definitions/367.html)
等攻击。

相关项目比较：Sandstorm.io
----------------------------------------

[Sandstorm.io](https://sandstorm.io/) 需要使用非特权用户
命名空间（unprivileged user namespaces）来建立沙箱（sandbox），不过也可以很容易地对其进行改造，
使其在 setuid 模式下运行。@cgwalters 认为他们的代码
相当不错，但统一使用 bubblewrap 仍可能有意义。
然而，@kentonv（来自 Sandstorm）认为，虽然这一做法
原则上合理，但目前切换成本超过了实际收益。
未来可以重新评估这一决定，但目前并未
积极推进此事。

相关项目比较：runc/binctr
----------------------------------------

[runC](https://github.com/opencontainers/runc) 目前正在努力
支持[无根容器（rootless containers）](https://github.com/opencontainers/runc/pull/774)，
使安装 runC、创建和管理容器的过程中
都不需要 `setuid` 或任何其他特权
（使用非特权用户命名空间，而不是 `setuid`）。
不过，runC 的标准使用模式类似于
[systemd nspawn](https://www.freedesktop.org/software/systemd/man/systemd-nspawn.html)，
都是旨在由 root 调用的工具。

bubblewrap 的作者认为，runc 和 systemd-nspawn 在
设计时并未考虑以 setuid 方式运行，距离支持这种模式还很远。
不过，有了无根容器，runC 将能够满足 bubblewrap
所支持的某些使用场景（还额外具备作为标准化且
完整的 OCI 运行时（runtime）的优势）。

[binctr](https://github.com/jfrazelle/binctr) 只是
runC 的一个封装，因此也继承了它的所有设计权衡。

这个名字是怎么回事？！
----------------------

选择 bubblewrap 这个名字，是为了表达：
该工具作为应用程序的父进程运行（因此在某种意义上包裹着应用程序），并在
应用程序周围创建一个保护层（即沙箱）。

![](bubblewrap.jpg)

（气泡膜里的猫，作者：[dancing_stupidity](https://www.flickr.com/photos/27549668@N03/)）