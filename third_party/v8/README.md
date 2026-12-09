<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# `rusty_v8` 使用方产物

此目录将 `v8` 包（crate）关联到精确版本的 Bazel 输入。Bazel
使用方（consumer）在 Darwin、GNU/musl Linux 和 Windows MSVC/GNU 上
从源码构建 V8 归档库（archive），并生成匹配的 Rust 绑定（binding）。
`MODULE.bazel` 将 `RUSTY_V8_ARCHIVE` 和 `RUSTY_V8_SRC_BINDING_PATH`
关联到 `@v8_targets` 中以下面向使用方的选择器（selector）：

- `//third_party/v8:rusty_v8_archive_for_target`
- `//third_party/v8:rusty_v8_binding_for_target`

Bazel 的 `v8` 包及其原生源码目标（target）启用了 V8 的进程内
沙箱（sandbox）和指针压缩（pointer compression）。

本地 Cargo 构建默认仍使用上游预构建的 `rusty_v8` 归档库。
部分 Cargo 持续集成（CI）、发布和打包构建会通过
`RUSTY_V8_ARCHIVE`/`RUSTY_V8_SRC_BINDING_PATH` 改用 Codex 发布资源（release asset）。

源码目标强制使用工作区（workspace）的运行时（runtime）以及沙箱/指针压缩
应用程序二进制接口（ABI）。发布配对目标强制使用旧版或沙箱 ABI，以及
Chromium 锁定的运行时。目标 CPU 与命名产物保持一致。这些 V8
设置属于内部配置；调用方不传入单独的 V8 特性（feature）或 libc++ 标志。

当前锁定的版本：

- Rust 包：`v8 = =152.2.0`
- 用于 Bazel 构建的内嵌上游 V8 源码：`15.2.124.1`

## 更新到新的 `v8` 版本

升级版本时，维护者应使用以下流程：

1. 升级 `v8` 包的版本，并刷新 `codex-rs/Cargo.lock`。
2. 按照[源码依赖更新流程](#updating-source-dependencies)，更新
   `MODULE.bazel` 中带版本的 Bazel 输入，以及
   `third_party/v8/dependencies.bzl` 和 `abseil_repository.bzl` 中
   锁定的源码版本。
   通过查询源码归档并为每个受支持的平台生成 Torque
   和快照（snapshot），验证导入的源码组。如果 V8 更改了 BUILD 区段
   布局，导入器会失败，而不会静默使用旧的清单；
   请更新该区段边界，并审查其中固定的特性和 CPU 选择。
   然后刷新下文对应的校验和清单（checksum manifest）及生成的校验和。
3. 发布候选版本拉取请求（PR），并验证 `v8-canary` 通过。
4. 如果金丝雀验证（canary）通过，则发布版本标签并执行发布构建。
5. 独立验证已发布的 Codex 构建产物校验和清单，并将
   其 SHA-256 摘要记录到
   `third_party/v8/rusty_v8_<version>_release_manifests.sha256`。
6. 发布构建完成后，在候选分支上重新运行构建，
   并验证最终产物的构建和测试均通过。

更改预构建的 `rusty_v8` `http_file` 输入时，请保持
已提交到版本库的校验和清单与 `MODULE.bazel` 同步：

```bash
python3 .github/scripts/rusty_v8_bazel.py update-module-bazel
python3 .github/scripts/rusty_v8_bazel.py check-module-bazel
```

对于全部八组已发布的配对产物，首先根据已提交的
`rusty_v8_<version>_release_manifests.sha256`，验证每个已发布的
`rusty_v8_ptrcomp_sandbox_release_<target>.sha256`。将已验证的归档库
和绑定校验和复制到 `rusty_v8_<version>.sha256`，然后运行这些
命令。它们会验证每个匹配的 `http_file` 条目，而持续集成会阻止
校验和偏离。

已发布的发布资源应位于以下标签下：

- `rusty-v8-v<crate_version>`

并使用以下原始资源名称：

- `librusty_v8_release_<target>.a.gz`
- `src_binding_release_<target>.rs`

在沙箱逐步推出期间，启用沙箱的资源会与这些
现有资源一起发布在同一标签下，其原始名称带有 Rust 包的沙箱特性后缀：

- `librusty_v8_ptrcomp_sandbox_release_<target>.a.gz`
- `rusty_v8_ptrcomp_sandbox_release_<target>.lib.gz`，用于 Windows MSVC
- `src_binding_ptrcomp_sandbox_release_<target>.rs`

专用的发布工作流为 `.github/workflows/rusty-v8-release.yml`。
由标签触发的运行直接从 Bazel 构建图（graph）构建发布产物：

- `//third_party/v8:rusty_v8_release_pair_x86_64_apple_darwin`
- `//third_party/v8:rusty_v8_release_pair_aarch64_apple_darwin`
- `//third_party/v8:rusty_v8_release_pair_x86_64_unknown_linux_gnu`
- `//third_party/v8:rusty_v8_release_pair_aarch64_unknown_linux_gnu`
- `//third_party/v8:rusty_v8_release_pair_x86_64_unknown_linux_musl`
- `//third_party/v8:rusty_v8_release_pair_aarch64_unknown_linux_musl`

同一次运行还会构建匹配的沙箱配对目标：

- `//third_party/v8:rusty_v8_sandbox_release_pair_x86_64_apple_darwin`
- `//third_party/v8:rusty_v8_sandbox_release_pair_aarch64_apple_darwin`
- `//third_party/v8:rusty_v8_sandbox_release_pair_x86_64_unknown_linux_gnu`
- `//third_party/v8:rusty_v8_sandbox_release_pair_aarch64_unknown_linux_gnu`
- `//third_party/v8:rusty_v8_sandbox_release_pair_x86_64_unknown_linux_musl`
- `//third_party/v8:rusty_v8_sandbox_release_pair_aarch64_unknown_linux_musl`

该工作流还会从上游 `rusty_v8` 源码构建启用沙箱的
`x86_64-pc-windows-msvc` 和 `aarch64-pc-windows-msvc` 归档库/绑定配对产物。
这些特定于 ABI 的输出无法由 Codex 的 Bazel Windows GNU
工具链（toolchain）生成。

Bazel 构建图锁定的 libc++、libc++abi 和 llvm-libc 源码修订版本
与 `rusty_v8 v152.2.0` 使用的版本相同。上述命名的发布和沙箱发布配对目标
会选择这些头文件，并将匹配的运行时目标文件（object file）合并到最终的静态
归档库中，使使用方能够通过 `v8` 包的默认
`use_custom_libcxx` 特性进行链接。该配置（profile）使目标文件和捆绑的
运行时保持使用 Chromium 的 `std::__Cr` ABI 命名空间，而不是将这些目标文件
与工具链 libc++ 的默认命名空间混用。部分 Cargo 发布和打包
构建会使用这些已发布的归档库。显式的 Bazel 预构建归档库目标
仍然可用；在 Linux 上，它们会解压到私有输出位置，并将
`gnu_libcxx_shared_exception_symbols.txt` 中列出的十个共享
`std::logic_error` 和 `std::runtime_error` 构造函数及
赋值入口点弱化为弱符号。
libc++ 在各个内联 ABI 命名空间中都将这些异常函数保留在 `std::` 中；
如果同时链接了两个运行时，则工具链的定义具有优先权。
接受 Chromium 的 `std::__Cr::string` 的构造函数在 V8
归档库中仍保留为强符号。已验证的输入和生成方的归档库始终不会被修改。
这依赖于 libc++ 的共享异常对象 ABI；更新任一 libc++
修订版本时，都必须确保原生 GNU 链接/运行时检查继续通过。上述 Bazel 配对
目标直接指向源码目标，因此新的发布版本或金丝雀验证绝不会
依赖较早发布的副本。

Windows x64 和 ARM64 沙箱归档库及匹配的 Rust 绑定使用
选定的封闭式（hermetic）`@llvm` clang-cl 工具链及其声明的 Microsoft SDK：
`//third_party/v8:v8_152_2_0_x86_64_pc_windows_msvc_bazel` 和
`//third_party/v8:v8_152_2_0_aarch64_pc_windows_msvc_bazel`。
生成方选择器 `//third_party/v8:rusty_v8_native_windows_archive_for_target`
和 `//third_party/v8:rusty_v8_native_windows_binding_for_target` 直接选择
源码构建输出。两者使用相同的沙箱、指针压缩、目标 CPU
和 Chromium libc++ 配置。绑定使用编译 V8 时所用的头文件和宏定义，
因此其大小与归档库保持一致，包括 CppGC 成员。

Windows 分发归档库对 V8、Chromium libc++ 及其原生
依赖使用已发布的 MSVC 宽字符 stdio 模式
（`_CRT_STDIO_ISO_WIDE_SPECIFIERS=0`）。原生 Windows 持续集成会检查 COFF 指令，
并在 x64 和 ARM64 上链接和运行一个标准 MSVC C++ 使用方程序，
该程序包含 `<cstdio>` 并调用
`v8__V8__IsSandboxEnabled()`。Cargo 针对该暂存归档库及其生成的绑定
运行 V8 运行时测试。

源码树内的 Bazel 使用方会链接单独从源码构建的归档库，
该归档库使用封闭式工具链的 ISO stdio 模式（`1`）及匹配的绑定。
这两组配对产物使用相同的 V8 源码、沙箱配置和锁定的 Chromium libc++。

绑定生成通过标准 rules_rs 工具链使用已发布的 hermeticbuild bindgen v0.0.4
可执行文件。其内嵌的 LLVM 23.1.2 libclang
与选定的 LLVM 资源头文件匹配；Codex 不会从源码
构建 bindgen 或 libclang。

绑定生成复用 `V8_COPTS`，包括 MSVC 上的原生 `/std:c++20`。
clang-cl 绑定生成操作（action）在 CL
驱动模式下透传工具链和调用方参数，而不是转换其头文件搜索或警告语义。

自行维护的引擎策略保留了 GN MSVC 的默认设置，包括由垃圾回收（GC）管理的微任务
队列、随机 Wasm 模块生成、禁用即将弃用的功能警告，
以及外部 TypedArray 后备存储（backing store）。其他源码目标保留已发布的
Unix 策略，包括 64 字节的内联 TypedArray 阈值。生成的 Rust
绑定使用相同的阈值；切勿将原生的 64 字节阈值与
GN 中大小为零的绑定常量配对使用。这些是固定的平台选择，而不是额外的
开发者构建开关。私有 libc++ 配置方案（profile）设置 `@llvm//config:nostdincxx`，并显式提供
Chromium 锁定版本的 libc++ 头文件和归档库（archive）。Windows MSVC 配置方案还
设置 `@llvm//config:nostdlibxx`。这些设置仅作用于目标（target）：无关的执行
工具仍使用其默认 C++ 运行时（runtime）。V8 自身的生成器（generator）二进制文件会在执行配置转换（execution transition）后
显式重新应用私有运行时策略。这两个标志都不会
禁用 C 头文件、软件开发工具包（SDK）、C 运行时（CRT）、compiler-rt 或独立的栈展开器（unwinder）。

原生 Windows V8 工作流负责维护这些交叉构建（cross-build）目标所使用的
经批准的 Linux 执行环境，并使用静态 CRT 构建这些目标。

Torque 和其他普通生成器在 Linux 上执行。MSVC 快照（snapshot）
生成器是使用同一 `@llvm` 工具链（toolchain）编译的 Windows 可执行载荷。
`rules_wine` 会选择在 Windows 上直接执行，或在
Linux 上使用其锁定版本的 Wine 运行时。Linux ARM64 工作节点使用该运行时捆绑的 FEX 来运行 x64 生成器；
x64 和 ARM64 目标都使用现有的 `//:rbe` 平台。这使 V8 的
Windows 宿主端栈展开信息写入器保持启用，包括生成 `.pdata`/`.xdata`。
构建 ARM64 版本时，请选择 `@llvm//platforms:windows_aarch64_msvc`。

原生 Windows ARM64 使用 ARM64 生成器生成 ARM64 快照。其他 MSVC
组合使用 x64 生成器，包括 V8 中以 x64 为宿主的 ARM64 生成器。
现有的 GNU 快照动作（action）及其在 Windows 本机上的持续集成（CI）执行保持
不变。现有的 MSVC 汇编到 C++ 转换也予以保留。

Darwin 和 Linux 的发布版及 CI Cargo 构建使用 `RUSTY_V8_ARCHIVE` 和
已下载的 `RUSTY_V8_SRC_BINDING_PATH`，直接指向那些 `openai/codex` 发布
资源。我们不使用 `RUSTY_V8_MIRROR`，因为上游 `v8` 包（crate）
硬编码了 `v<crate_version>` 标签布局，而我们的构建产物（artifact）发布在
`rusty-v8-v<crate_version>` 下。

不要混用不同包版本的构建产物。归档库和绑定（binding）必须与
`codex-rs/Cargo.lock` 中解析出的 `v8` 包的确切版本一致。

## 源码依赖的管理归属

Darwin、Linux GNU/musl 和 Windows 源码目标使用由 Codex 管理的
Abseil、Highway、simdutf、ICU、fast_float、dragonbox 和 fp16 仓库。
`dependencies.bzl` 声明锁定版本的导入；此处的 `*.BUILD.bazel` 覆盖文件（overlay）
声明 V8 使用的目标。Abseil、Highway 和 simdutf 通过
`dependency_config.bzl` 应用其 C++ 运行时设置；ICU 则在自己的
覆盖文件中定义其设置。

`engine_repository.bzl` 获取锁定版本的 V8 源码，并将 Codex 的引擎
BUILD 安装到 `@v8` 中。每次获取时，都会从锁定版本的上游 BUILD
读取源码文件组（filegroup），包括新增、删除或重新排序的组。导入器会拒绝
缺失边界、格式错误或为空的节，以及新增的编译目标。仅跳过
两个已知的 Dragonbox 和 FP16 声明，因为依赖
覆盖文件已经提供了它们。`v8_binary` 是有效的 V8 语法，但升级时必须
对照自行管理的引擎 BUILD 审查编译目标。
上游的 `bazel/config` 平台和 CPU 包会被复用；只有 CPU
设置从命令行界面（CLI）标志改为内部设置。`v8_defs.patch` 记录
这项更改，以及 Codex 相对于上游 `bazel/defs.bzl` 的差异：
内部应用二进制接口（ABI）/运行时设置、这些设置的可见性、libc++ 头文件/运行时、Windows
编译器和链接器设置，以及快照生成。所有引擎规则，
包括 Torque 和 V8 的测试配置辅助函数，都从该文件加载。
引擎 BUILD 负责管理功能策略和依赖目标。对于源码目标和
发布配对目标，ABI、运行时和 CPU 设置由 `artifact_profile.bzl` 一并选择。

V8 的私有 Abseil 从锁定版本的 20250814.1 源码构建，并为其支持的
内联命名空间（inline namespace）选项使用 `codex_v8_lts_20250814`。Protobuf
保留常规的共享 Abseil 模块及其 `lts_20250814` 命名空间。
两者可以链接到同一个二进制文件中，而不会使针对不同
C++ 运行时构建的函数发生符号抢占（interposition）。V8 的任何依赖都不需要在共享的 `rules_cc` 库中设置钩子（hook）。

### 更新源码依赖

每次升级 V8 源码时都要审查这些依赖。没有源码版本锁定的
自动更新器：上面的预构建校验和命令及其 CI 检查验证的是
已发布的归档库/绑定配对，而不是这些源码修订版本。Bazel 会验证
声明的下载哈希值和 Git 修订版本；它不会替我们选择这些值。

使用根目录 `MODULE.bazel` 中 `engine_repository(name = "v8")` 的 V8 标签
（当前为 `15.2.124.1`）作为输入。阅读该标签下**未打补丁的** `DEPS`
和 `MODULE.bazel`；`@v8` 特意不包含上游的 MODULE。
升级时，还要对照新的 `bazel/defs.bzl` 审查 `v8_defs.patch`，
并运行 V8 源码金丝雀检查（canary）。补丁能够顺利应用，本身并不能
验证新的上游默认设置或代码生成行为。

```bash
v8_tag=15.2.124.1 # Replace with the V8 source tag selected for this upgrade.
gh api "repos/v8/v8/contents/DEPS?ref=$v8_tag" \
  -H 'Accept: application/vnd.github.raw+json' |
  rg -n -A 2 "'third_party/(highway/src|icu|dragonbox/src|fp16/src|fast_float/src|simdutf)'"
gh api "repos/v8/v8/contents/MODULE.bazel?ref=$v8_tag" \
  -H 'Accept: application/vnd.github.raw+json' | rg 'bazel_dep\(name = "abseil-cpp"'
```

- `v8_highway`、`v8_icu`、`v8_dragonbox`、`v8_fp16`：复制各自在
  DEPS 中的提交。对于 Highway，在归档 URL 和待剥离前缀（strip prefix）中使用该提交。
- `v8_fast_float`：使用 DEPS 中的提交。如果选择发布标签归档，
  请验证该标签解析为该提交，例如
  `gh api repos/fastfloat/fast_float/git/ref/tags/v8.2.10 --jq '.object'`
  （对附注标签进行解引用）。当前 v8.2.10 对应的提交与 DEPS 提交 `34164f5` 相同。
- `v8_simdutf`：DEPS 指向 Chromium 的第三方代码收录仓库（vendoring repo），而不是 simdutf
  源码仓库。读取该 DEPS 提交中的元数据：

  ```bash
  simdutf_chromium=f7356eed293f8208c40b3c1b344a50bd70971983 # from new DEPS
  curl -fsSL "https://chromium.googlesource.com/chromium/src/third_party/simdutf/+/$simdutf_chromium/README.chromium?format=TEXT" |
    base64 -d
  ```

  将其 `Version:` 与上游发布标签匹配，并在接受该源码形式前检查 Chromium 的
  本地更改。Chromium 收录的是合并后的文件；
  我们构建的是上游 `src/simdutf.cpp`。在当前锁定版本中，它报告的版本为
  7.7.0，但其 `Revision: da645ece` 早于 v7.7.0 标签。这只是
  版本匹配，并不表示这些仓库的提交或字节内容相同。
- `v8_abseil`：遵循 V8 未打补丁的 MODULE 中的 `abseil-cpp`，而不是其 Chromium
  DEPS 中收录代码的修订版本。同时更新 `abseil_repository.bzl` 的发布归档及其
  带保护机制的内联命名空间；V8 的命名空间必须保持私有。

对于每个 `http_archive`/`download_and_extract` 源，计算确切的新
URL 所对应内容的哈希值，而不是同一提交的其他归档：

```bash
source_url='https://github.com/google/highway/archive/2607d3b5b0113992fe84d3848859eae13b3b52c1.tar.gz'
curl -fsSL "$source_url" | shasum -a 256
# For an integrity= field (Abseil) instead:
curl -fsSL "$source_url" | openssl dgst -sha256 -binary | openssl base64 -A
```

将十六进制摘要记录到 `sha256` 中，或者为 base64 摘要添加 `sha256-`
前缀后用于 `integrity`。对照每个 BUILD 覆盖文件声明的源码审查该文件，
然后在支持的平台上构建 V8 生成器和源码/归档目标。
常规的 V8 金丝雀检查/发布检查会验证生成的引擎；它们并不能
证明替换后的源码与上游版本等价。