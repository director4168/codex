<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 线程存储（Thread Store）

`codex-thread-store` 是 Codex 线程的存储边界。它定义了 `ThreadStore` 特征（trait），并提供本地和内存实现。其他存储实现可以位于此仓库之外。

## 职责

- `ThreadStore::append_items` 是用于追加原始规范历史（canonical history）的应用程序编程接口（API）。它不会根据条目内容推断元数据（metadata）。
- `ThreadStore::update_thread_metadata` 是唯一的线程元数据写入接口。它接受单一的字面量元数据补丁（metadata patch）结构，无论调用方是在应用用户或接口发起的变更，还是在应用存储层之上根据已追加历史推导出的事实。
- `LiveThread` 是活动会话持久化（persistence）的首选接口。它拥有一个线程专属的元数据同步辅助组件，应用运行记录（rollout）持久化策略，追加规范历史，然后通过 `ThreadStore::update_thread_metadata` 发送元数据补丁。
- `ThreadManager` 通过统一入口路由已加载线程（loaded thread）和冷线程（cold thread）的元数据变更。已加载线程使用其 `LiveThread`；冷线程则直接访问存储。
- `LocalThreadStore` 通过 `codex-rollout` JSONL 文件持久化历史，并在 SQLite 状态数据库可用时通过该数据库持久化可查询的元数据。本地显式元数据变更还会保持 JSONL/名称索引（name-index）兼容性，以便继续读取旧版或不使用 SQLite 的本地存储。
- `RolloutRecorder` 是本地 JSONL 写入器。它为 `ThreadStore::append_items` 写入已经规范化的条目；对于活动线程存储中的追加操作，它不再决定元数据更新。
- `core/session` 创建或恢复 `LiveThread` 句柄（handle），无需知道持久化是由本地文件还是其他存储支持的。

## 方向

新的元数据观察语义应位于 `ThreadStore` 之上。存储负责持久化显式元数据字段，而原始历史追加操作仍然只涉及历史。