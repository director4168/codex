<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 沙箱完整性（Sandbox integrity）：范围与审查约定

运行时完整性检查（runtime integrity checks）已在共享运行器（runner）入口点暂停。命令执行期间，不得
进行依赖发现（dependency discovery）、策略准备、检查或遥测（telemetry）。目前保留检查器（checker）实现及隔离测试；
暂停期间忽略命令启动失败/超时集成测试。

启用后，这些检查仅发送遥测数据。检查发现和准备错误不得
改变沙箱构建、权限、审批或命令执行。
支持的后端（backend）为 Seatbelt、bubblewrap 和 MXC；旧版 Windows 不在范围内。

## 职责

- 后端提供完整的依赖清单（dependency inventory），并解释请求的
  原始文件系统策略（filesystem policy）：解析命令临时目录和 MXC 卷（volume），
  并在强制执行会展开通配模式（glob）的情况下，复用后端的拒绝通配模式展开逻辑。
- 运行器准备依赖事实（dependency facts），并针对每个依赖调用各个检查器。
  检查器保持独立，不依赖清单和遥测。
  阻塞工作在阻塞线程池（blocking pool）中运行，调用方超时为五秒。
  超时使用现有的检查指标（metric）（`dependency=preparation`、`outcome=error`、
  `error_kind=timeout`）。迟到的结果会被丢弃；取消阻塞任务
  或其扫描器子进程的处理留待后续实现。
- 遥测从策略、依赖事实和检查器
  结果中派生取值范围有限的标签（tag）。绝不发送路径、环境变量值或错误文本。
  缺少指标客户端时，仅禁用数据发送，绝不禁用检查本身。
  使用进程全局指标客户端；嵌入 Codex 的程序中单独注入的客户端
  不在本阶段的范围内。

## 有意采用的近似处理

遵循基本的读/写/拒绝规则。不要重建原生强制执行机制，也不要
审计操作系统访问控制列表（OS ACLs）。后端的额外保护可能产生误报（false positive）；
额外的写入授权（例如 Seatbelt 临时工作区访问权限）可能产生漏报（false negative）。
后端的通配模式/符号链接（symlink）细节以及可写的硬链接（hard link）别名尚未
得到完整建模。单独的通配模式扫描可能与强制执行时的快照不同。
指标描述的是观察到的检查器结果，而非准确性或遗漏的违规行为。

这些是本阶段接受的限制，并非要求复制后端
实现。请按此范围进行审查。显式策略
处理、执行器上下文（executor context）或报告方面的回归问题仍须处理；这并不意味着
对误报或漏报一概免责。

## 检查适用条件

在准备或遥测之前跳过 `SandboxOverride::EscalatedSandboxWithRestrictions`：
这些已获批准的提权仅保留拒绝读取限制。
普通配置中带有拒绝规则的 `:root = write` 策略仍须接受检查。
不要根据策略的形式推断其是否已获批准。