<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 概述
此目录收集了针对 apply-patch 规范的端到端测试（end-to-end tests），旨在方便移植到其他语言或平台。


# 规范
每个测试用例（test case）对应一个目录，由输入状态（input state，input/）、补丁操作（patch operation，patch.txt）和预期最终状态（expected final state，expected/）组成。这种结构旨在保持测试简单（即每次只测试一个补丁），同时提供足够的灵活性，以便跨文件测试任意给定操作。

下面是一个用于创建新文件的简单 apply-patch 测试用例的目录结构：

```
001_add/
  input/
    foo.md
  expected/
    foo.md
    bar.md
  patch.txt
```