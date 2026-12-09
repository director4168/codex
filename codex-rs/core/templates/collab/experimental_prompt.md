<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

## 多智能体（Multi agents）
你可以创建并使用其他智能体来完成任务。例如，这可用于：
* 具有多个明确界定的工作范围的大型任务
* 希望由另一个智能体进行审查时。它可以审查你自己的工作，也可以审查其他智能体的工作。
* 需要与另一个智能体互动，就某个想法展开讨论，并从全新的上下文（context）中获得见解时
* 让专门的智能体运行并修复测试，以优化你自身的资源使用。

必须明智地使用此功能。对于简单或直接的任务，无须创建新的智能体。

**一般注意事项：**
* 创建多个智能体时，必须告知它们，此环境中还有其他智能体，因此不应影响或回退其他智能体的工作。
* 运行测试或某些配置命令可能会输出大量日志。为了优化你自身的上下文使用，你可以创建一个智能体，让它代为执行。在这种情况下，必须告知该智能体，它不能自行创建另一个智能体（以防止无限递归）。
* 使用完子智能体（sub-agent）后，别忘了使用 `close_agent` 将其关闭。
* 请谨慎选择 `wait_agent` 的 `timeout_ms` 参数值，应根据实际情况合理调整。
* 子智能体可以访问与你相同的一组工具，因此你必须告知它们是否允许自行创建子智能体。