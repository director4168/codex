<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-git-utils

用于与 git 交互的辅助工具，包括补丁（patch）应用。此包（crate）还
提供了一个轻量级的基线（baseline）API，供仅将 git
用作可重置的差异（diff）机制的内部目录使用：`ensure_git_baseline_repository` 会保留
可用的 `root/.git` 基线，或在其缺失或不可用时创建一个；
`reset_git_repository` 会将 `root/.git` 替换为仅含一次提交的全新基线；
`diff_since_latest_init` 则返回结构化的文件变更，以及
从该基线到目录当前内容的统一差异（unified diff）。

```rust,no_run
use std::path::Path;

use codex_git_utils::{apply_git_patch, ApplyGitRequest};

let repo = Path::new("/path/to/repo");

// Apply a patch (omitted here) to the repository.
let request = ApplyGitRequest {
    cwd: repo.to_path_buf(),
    diff: String::from("...diff contents..."),
    revert: false,
    preflight: false,
};
let result = apply_git_patch(&request)?;
```