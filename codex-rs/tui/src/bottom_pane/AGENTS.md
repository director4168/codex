<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 终端用户界面（TUI）底部面板（状态机（state machines））

修改此文件夹中的粘贴突发（paste-burst）或聊天编辑器（chat-composer）状态机时，请同步更新文档：

- 更新相关模块文档（`chat_composer.rs` 和/或 `paste_burst.rs`），使其始终以清晰易读、自顶向下的方式说明当前行为。
- 保持实现与文档字符串（docstrings）一致，除非差异是有意为之且已记录在文档中。

实际检查：

- 编辑后，检查文档是否仅提及代码中实际存在的应用程序编程接口（API）和行为（尤其是 Enter/换行处理路径以及 `disable_paste_burst` 的语义）。