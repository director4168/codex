更新日志（changelog）可在[发布页面](https://github.com/openai/codex/releases)查看。

## 尚未发布

- 修复统一执行（unified exec）无法创建进程（process）时命令生命周期事件（command lifecycle events）缺失的问题，同时保留审批拒绝和沙箱（sandbox）重试行为。感谢 @Marvinthebored（[#44557](https://github.com/openai/codex/issues/44557)）。