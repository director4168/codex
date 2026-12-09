<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 桌面锁定时的语音行为

文本用户界面（TUI）检测到操作系统（OS）会话已锁定时，会结束语音通话，即使通话正在连接或重试也不例外。屏幕保护程序运行期间，语音通话会保持开启，直到操作系统报告会话已锁定。解锁后，运行 `/voice` 即可开始新的通话。

在 Linux 上，文本用户界面依据桌面向 logind 报告的锁定状态采取行动。KDE Plasma 可能在无需密码仍可退出屏幕保护程序时就报告已锁定，因此语音通话可能在这段宽限期开始时停止。在无头终端（headless terminal）中，或使用从不报告锁定状态的锁屏程序时，请在离开前使用 `/voice` 结束通话。