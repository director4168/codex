<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 图像 API（Image API）快速参考

本文件仅适用于回退命令行界面（CLI）模式。仅当用户明确要求使用 `scripts/image_gen.py` / CLI / API / 模型控制选项，或用户明确确认透明输出请求应使用 `gpt-image-1.5` 的真正透明回退路径时，才使用本文件。

这些参数描述的是图像 API 和随附 CLI 的回退功能接口。不要假定它们是内置 `image_gen` 工具的常规参数。

## 适用范围
- 此回退 CLI 适用于 GPT Image 模型（`gpt-image-2`、`gpt-image-1.5`、`gpt-image-1` 和 `gpt-image-1-mini`）。
- 内置 `image_gen` 工具与回退 CLI 提供的控制选项并不相同。

## 模型概览

| 模型 | 质量（Quality） | 输入保真度（Input fidelity） | 分辨率（Resolutions） | 推荐用途 |
| --- | --- | --- | --- | --- |
| `gpt-image-2` | `low`、`medium`、`high`、`auto` | 对输入图像始终采用高保真度；不要设置 `input_fidelity` | `auto` 或满足下方约束的灵活尺寸 | 新 CLI/API 工作流的默认选择：高质量生成与编辑、包含大量文字的图像、照片级真实感、图像合成、对身份一致性敏感的编辑，以及注重减少重试次数的工作流 |
| `gpt-image-1.5` | `low`、`medium`、`high`、`auto` | `low`、`high` | `1024x1024`、`1024x1536`、`1536x1024`、`auto` | 真正透明背景的回退方案，以及向后兼容的工作流 |
| `gpt-image-1` | `low`、`medium`、`high`、`auto` | `low`、`high` | `1024x1024`、`1024x1536`、`1536x1024`、`auto` | 旧版兼容 |
| `gpt-image-1-mini` | `low`、`medium`、`high`、`auto` | `low`、`high` | `1024x1024`、`1024x1536`、`1536x1024`、`auto` | 对成本敏感的批量草稿，以及重要性较低的预览 |

## gpt-image-2 尺寸

`gpt-image-2` 接受 `auto`，或满足以下所有约束的任意 `WIDTHxHEIGHT` 尺寸：

- 最大边长必须小于或等于 `3840px`。
- 两条边的长度都必须是 `16px` 的整数倍。
- 长边与短边之比不得超过 `3:1`。
- 总像素数必须至少为 `655,360`，且不超过 `8,294,400`。

常用尺寸：

| 标签 | 尺寸 | 备注 |
| --- | --- | --- |
| 正方形 | `1024x1024` | 常用的快速默认尺寸 |
| 横向 | `1536x1024` | 标准横向尺寸 |
| 纵向 | `1024x1536` | 标准纵向尺寸 |
| 2K 正方形 | `2048x2048` | 更大的正方形输出 |
| 2K 横向 | `2048x1152` | 宽屏输出 |
| 4K 横向 | `3840x2160` | 宽屏 4K 输出 |
| 4K 纵向 | `2160x3840` | 竖屏 4K 输出 |
| 自动 | `auto` | 默认尺寸 |

正方形图像通常生成速度最快。如需 4K 规格的输出，请使用 `3840x2160` 或 `2160x3840`。

## 端点（Endpoints）
- 生成：`POST /v1/images/generations`（`client.images.generate(...)`）
- 编辑：`POST /v1/images/edits`（`client.images.edit(...)`）

## GPT Image 模型的核心参数
- `prompt`：文本提示词（Prompt）
- `model`：图像模型
- `n`：图像数量（1-10）
- `size`：`gpt-image-2` 默认为 `auto`；仅 `gpt-image-2` 允许使用灵活的 `WIDTHxHEIGHT` 尺寸；较早的 GPT Image 模型使用 `1024x1024`、`1536x1024`、`1024x1536` 或 `auto`
- `quality`：`low`、`medium`、`high` 或 `auto`
- `background`：生成输出的透明度行为（`transparent`、`opaque` 或 `auto`）；这与提示词中的视觉场景/背景不是一回事
- `output_format`：`png`（默认）、`jpeg`、`webp`
- `output_compression`：0-100（仅限 jpeg/webp）
- `moderation`：`auto`（默认）或 `low`

## 编辑专用参数
- `image`：一张或多张输入图像。对于 GPT Image 模型，最多可以提供 16 张图像。
- `mask`：可选的蒙版（Mask）图像
- `input_fidelity`：仅支持此参数的模型可使用 `low` 或 `high`；不要为 `gpt-image-2` 设置此参数

关于 `input_fidelity` 的模型特定说明：
- `gpt-image-2` 对输入图像始终采用高保真度，不支持设置 `input_fidelity`。
- `gpt-image-1` 和 `gpt-image-1-mini` 会保留所有输入图像的内容，但第一张图像会获得更丰富的纹理和更精细的细节。
- `gpt-image-1.5` 会以更高保真度保留前 5 张输入图像的内容。

## 透明背景

`gpt-image-2` 目前不支持图像 API 的 `background=transparent` 参数。在明确启用的 CLI/API 回退模式下，如果可以接受纯色色度键（Chroma key）背景，加上使用 `python "${CODEX_HOME:-$HOME/.codex}/skills/.system/imagegen/scripts/remove_chroma_key.py"` 在本地提取透明度通道（Alpha），则继续使用 `gpt-image-2`。

只有在用户明确确认该回退方案后，才通过 CLI 使用 `gpt-image-1.5`，并设置 `background=transparent` 以及支持透明度的输出格式（如 `png` 或 `webp`）；但如果用户已经要求使用 `gpt-image-1.5`、`scripts/image_gen.py` 或 CLI 回退，则无需再次确认。如果用户要求真正/原生透明、主体过于复杂而无法干净地移除色度键背景，或本地背景移除未通过验证，请解释其中的权衡，并在切换前征求用户同意。

## 输出
- `data[]` 列表，其中每张图像都有对应的 `b64_json`
- 随附的 `scripts/image_gen.py` CLI 会为你解码 `b64_json` 并写入输出文件。

## 限制与注意事项
- 输入图像和蒙版必须小于 50MB。
- 当用户要求修改现有图像时，请使用编辑端点。
- 蒙版处理由提示词引导；不保证形状完全精确。
- 大尺寸和高质量会增加延迟与成本。
- 对于快速草稿、缩略图和快速迭代，请使用 `quality=low`。对于最终素材、密集文字、示意图、对身份一致性敏感的编辑或高分辨率输出，请使用 `medium` 或 `high`。
- 在支持 `input_fidelity` 的模型上，采用高输入保真度可能会显著增加输入词元（Token）用量。
- 如果请求因所选 GPT Image 模型不支持某个特定选项而失败，只有在该选项并非用户必需时，才可去掉该选项并手动重试。如果需要真正透明的 CLI 输出，请在切换到 `gpt-image-1.5` 前征求用户同意，而不是去掉 `background=transparent`；但如果用户已经明确选择该回退方案，则无需再次确认。

## 重要边界
- `quality`、`input_fidelity`、显式蒙版、`background`、`output_format` 及相关参数都是仅适用于回退模式的执行控制选项。
- 不要假定它们是内置 `image_gen` 工具的参数。