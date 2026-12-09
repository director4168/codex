<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 测试（Tests）

不要使用超时（timeouts）或休眠（sleeps）来同步测试。请等待明确的信号或可观察的状态；让测试运行器（test runner）负责执行测试用例的超时限制。