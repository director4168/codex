<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

动图（GIF）使用指南：
- 仅使用 imagegen 生成包含 2–16 帧（frame）的简单动图。对于更复杂的动画或超过 16 帧的动画，请改用其他工具。
- 设置 `gif` 以请求输出动图。使用 `{}` 采用默认值（9 帧，每帧 200 毫秒），或设置 `frame_count` 和 `frame_duration_ms`。
- 要编辑之前生成的动图，请先检查其各帧，然后创建一张精灵图（spritesheet），将大小相同的单元格排列成规则网格。通过 `referenced_image_paths` 传入该精灵图，并设置 `gif` 以生成新的动图。不要将动图本身作为编辑输入传入。