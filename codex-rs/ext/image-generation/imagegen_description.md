<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

`image_gen.imagegen` 工具支持根据描述生成图像（image generation），以及根据具体指令编辑现有图像（image editing）。在以下情况下使用此工具：

- 用户请求根据场景描述生成图像，例如示意图、肖像、漫画、表情包或其他任何视觉内容。
- 用户希望对附件中的图像或先前生成的图像进行具体修改，包括添加或移除元素、更改颜色、提升质量/分辨率，或转换风格（例如卡通、油画）。

使用指南：
- imagegen 需要几分钟才能完成。在代码模式（code-mode）中，使用首行的 @exec 指令，将初始调用的执行时限设为 120 秒，并为后续所有等待设置相同的让出等待时长（yield）。完成后，使用 generatedImage(result) 返回图像。
- 避免使用 `text()` 或 `notify()` 打印完整结果或其 base64 图像数据；仅在需要时打印少量元数据（metadata）。
- 当请求需要透明背景（transparent background）时，包括移除背景或抠图，将 `transparent_background` 设为 true；否则设为 false。编辑时，保留现有的透明效果，除非用户要求更改。
- 生成全新图像时，同时省略 `referenced_image_paths` 和 `num_last_images_to_include`。
- 编辑时，如果每张目标图像都有本地文件路径，则使用 `referenced_image_paths`。
- 如果尚未查看某张本地图像，请在编辑前使用 `view_image` 检查它。
- 仅当至少一张目标图像没有本地文件路径时，才使用 `num_last_images_to_include`。
- 将 `num_last_images_to_include` 设为能够涵盖所有目标图像的最小近期对话图像数量，最多为 5。
- 切勿同时提供 `referenced_image_paths` 和 `num_last_images_to_include`。
- 如果两种机制都无法涵盖所有目标图像，请要求用户重新附上缺失的图像。
- 直接生成图像，无需再次确认或澄清，除非必须重新附上所需图像。
- 除非用户明确要求使用其他方式，否则始终使用此工具编辑图像。除非收到明确指示，否则不要使用 `python` 工具编辑图像。