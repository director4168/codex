<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 记忆（Memories）

此目录负责可复用的记忆包（crate）以及记忆流水线（pipeline）文档。

阶段 1（Phase 1）和阶段 2（Phase 2）的运行时编排（runtime orchestration）仍位于 `codex-core` 中的
`codex-rs/core/src/memories/` 下。

## 包

- `codex-rs/memories/read`（`codex-memories-read`）负责读取路径（read path）：
  记忆开发者指令注入（developer-instruction injection）、记忆引用解析（citation parsing），以及
  读取使用情况的遥测分类（telemetry classification）。
- `codex-rs/memories/write`（`codex-memories-write`）负责写入路径（write path）：
  阶段 1 和阶段 2 的提示词渲染（prompt rendering）、文件系统产物（artifact）辅助工具、
  工作区差异（workspace diff）辅助工具，以及扩展资源清理。

## 提示词模板（Prompt Templates）

记忆提示词模板与使用它们的包放在一起：

- 不带日期的模板文件是运行时使用的权威最新版本：
  - `read/templates/memories/read_path.md`
  - `write/templates/memories/stage_one_system.md`
  - `write/templates/memories/stage_one_input.md`
  - `write/templates/memories/consolidation.md`
- 在 `codex` 中，直接编辑这些不带日期的模板文件。
- 带日期的快照副本（snapshot-copy）工作流用于独立的 `openai/project/agent_memory/write` 执行框架（harness）仓库，而非此处。

## 运行时机

流水线在根会话（root session）启动时触发，且仅在满足以下条件时运行：

- 会话不是临时会话（ephemeral session）
- 已启用记忆功能
- 会话不是子智能体会话（sub-agent session）
- 状态数据库（state DB）可用

它在后台异步运行，并按顺序执行两个阶段：先阶段 1，再阶段 2。

## 阶段 1：交互轨迹提取（Rollout Extraction，按线程进行）

阶段 1 查找近期符合条件的交互轨迹，并从每条轨迹中提取结构化记忆。

系统使用启动时认领规则（startup claim rules）从状态数据库中选择符合条件的交互轨迹。实际而言，这意味着
流水线只考虑满足以下条件的交互轨迹：

- 来自允许的交互式会话来源
- 位于配置的时间范围内
- 已空闲足够长时间（避免对仍活跃或刚产生的交互轨迹进行总结）
- 尚未被其他正在运行的阶段 1 工作进程（worker）占用
- 未超出启动时的扫描/认领限额（限制每次启动的工作量）

执行内容：

- 从状态数据库中认领数量受限的一组交互轨迹作业（job）（启动时认领）
- 筛选交互轨迹内容，仅保留与记忆相关的响应项（response item）
- 将每条交互轨迹发送给模型（并行执行，设有并发上限）
- 预期获得包含以下内容的结构化输出：
  - 详细的 `raw_memory`
  - 精简的 `rollout_summary`
  - 可选的 `rollout_slug`
- 对生成的记忆字段中的机密信息进行脱敏
- 将成功的输出作为阶段 1 输出存回状态数据库

并发 / 协调：

- 阶段 1 并行运行多个提取作业（具有固定的并发上限），因此启动时的记忆生成可以同时处理多条交互轨迹。
- 每个作业在处理前都会在状态数据库中取得租约（lease）/被认领，从而避免并发工作进程或多次并发启动之间出现重复工作。
- 失败的作业会被标记为需要重试退避（retry backoff），以便稍后重试，而不是陷入高频重试循环（hot-looping）。

作业结果：

- `succeeded`（已生成记忆）
- `succeeded_no_output`（运行有效，但未生成有用内容）
- `failed`（在数据库中进行重试退避/租约处理）

阶段 1 负责将各条交互轨迹转换为由数据库存储的记忆记录。

## 阶段 2：全局整合（Global Consolidation）

阶段 2 将最新的阶段 1 输出整合到文件系统记忆产物中，然后运行专用的整合智能体（consolidation agent）。

执行内容：

- 在访问记忆根目录之前，先认领唯一的全局阶段 2 锁（确保同一时刻只有一个整合过程
  检查或修改工作区）
- 使用阶段 2 选择规则，从状态数据库加载数量受限的一组阶段 1 输出：
  - 忽略 `last_usage` 超出所配置的
    `max_unused_days` 时间窗口的记忆
  - 对于没有 `last_usage` 的记忆，回退使用 `generated_at`，使新生成且
    从未使用过的记忆仍可被选中
  - 对符合条件的记忆先按 `usage_count` 排序，再按最近的
    `last_usage` / `generated_at` 排序
- 根据认领时的水位标记（watermark）和最新输入时间戳计算完成水位标记
- 同步记忆根目录下的本地记忆产物：
  - `raw_memories.md`（合并后的原始记忆，按线程 ID 稳定升序排列）
  - `rollout_summaries/`（每条选中的交互轨迹对应一个摘要文件）
- 将记忆根目录本身维护为 git 基线（baseline）目录，由 `codex-git-utils`
  在 `~/.codex/memories/.git` 下初始化
- 清理不再被选中的过期交互轨迹摘要
- 清理超出扩展保留时间窗口的记忆扩展资源文件，
  使清理操作体现在工作区差异中
- 在记忆根目录写入 `phase2_workspace_diff.md`，其中包含从上一次成功的阶段 2 基线
  到当前工作树（worktree）的 git 风格差异
- 如果产物同步/清理后记忆工作区没有变化，则将
  作业标记为成功并退出

如果记忆工作区有变化，则继续：

- 启动一个内部整合子智能体
- 使用生成的工作区差异文件路径构建阶段 2 提示词
- 指示智能体查阅 `phase2_workspace_diff.md`，以获取详细的差异上下文
- 在无需审批、禁用网络且仅允许本地写入访问的条件下运行智能体
- 为该智能体禁用 collab（防止递归委派）
- 监控智能体状态，并在其运行期间通过心跳维持全局作业租约
- 在智能体成功完成后重置记忆 git 基线；在重置前
  删除生成的差异文件，确保已删除的内容不会
  留存在提示词产物或不可达的 git 对象中
- 在智能体结束时，在状态数据库中将阶段 2 作业标记为成功/失败

选择与工作区差异行为：

- 成功的阶段 2 运行会将其实际使用的阶段 1 快照精确标记为
  `selected_for_phase2 = 1`，并持久化相应的
  `selected_for_phase2_source_updated_at`
- 阶段 1 的插入或更新（upsert）操作会保留先前的 `selected_for_phase2` 基线，直到
  下一次成功的阶段 2 运行将其重写
- 阶段 2 仅加载当前选中的前 N 个阶段 1 输入，将
  `rollout_summaries/` 直接同步为该选择结果，按线程 ID 稳定升序
  渲染 `raw_memories.md`，以避免使用量排名变化引起的频繁变动，然后通过
  git 风格的工作区差异呈现相对于上一次成功的记忆基线
  发生的新增、修改和删除
- 当选中的输入集为空时，会删除过期的 `rollout_summaries/` 文件，
  并将 `raw_memories.md` 重写为空输入占位内容；
  `MEMORY.md`、`memory_summary.md` 和 `skills/` 等整合输出
  则留待智能体更新

水位标记行为：

- 全局阶段 2 锁不使用数据库水位标记检查是否有未处理变更；是否需要运行智能体
  由 git 工作区是否存在未提交变更决定。
- 全局阶段 2 作业行仍会跟踪输入水位标记，用于记录
  认领作业时已知的最新数据库输入时间戳。
- 阶段 2 使用以下两者中的最大值重新计算 `new_watermark`：
  - 认领时的水位标记
  - 实际加载的阶段 1 输入中最新的 `source_updated_at` 时间戳
- 成功后，阶段 2 将该完成水位标记存入数据库。
- 这可避免记录的完成水位标记倒退，但并不
  决定阶段 2 是否有工作需要执行。

实际而言，此阶段负责刷新磁盘上的记忆工作区，并生成/更新更高层次的整合记忆输出。

## 为何拆分为两个阶段

- 阶段 1 可扩展处理大量交互轨迹，并为每条交互轨迹生成规范化的记忆记录。
- 阶段 2 串行执行全局整合，确保共享记忆产物得到安全且一致的更新。