<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 执行轨迹（Rollout trace）

只有写入诊断轨迹包（diagnostic trace bundle）的那个 Codex 二进制文件（binary）才能运行其
归约器（reducer）。不同二进制文件之间不具备重放兼容性，即使是版本号完全相同的构建也不例外。

- 修改原始事件（raw event）或载荷（payload）时，应同步更新其写入器（writer）、归约器以及受影响的
  测试夹具（fixtures）。不要添加迁移逻辑、旧版解析器，也不要为其他
  二进制文件的轨迹添加测试。回退逻辑（fallback）必须针对当前写入器能够产生的情形，例如
  录制在两个事件之间中断。
- 将 `state.json` 视为面向消费方的接口（API），将 `manifest.json` 中的身份元数据（identity metadata）
  视为轨迹包发现接口。每次更改 `state.json` 的模式（schema）时，包括
  更改在原始事件和归约后状态（reduced state）中均会序列化的类型时，都必须递增
  `REDUCED_TRACE_SCHEMA_VERSION`，并考虑对
  消费方的向后兼容性。允许进行破坏性更改。仅涉及原始数据的更改不需要
  递增归约后状态的版本号。