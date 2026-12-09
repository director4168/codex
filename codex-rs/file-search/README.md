<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex_file_search

适用于 Codex 的快速模糊文件搜索（fuzzy file search）工具。

底层使用 <https://crates.io/crates/ignore>（`ripgrep` 也使用此库）遍历目录（同时遵循 `.gitignore` 等规则），生成待搜索的文件列表，然后使用 <https://crates.io/crates/nucleo-matcher> 将用户提供的 `PATTERN` 与文件集合进行模糊匹配（fuzzy matching）。