<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 命令行界面（CLI）参考（`scripts/image_gen.py`）

本文件仅适用于回退（fallback）CLI 模式。仅在用户明确要求使用 `scripts/image_gen.py` / CLI / 应用程序编程接口（API）/ 模型控制选项时，或在用户明确确认透明输出请求应使用 `gpt-image-1.5` 的真正透明输出回退路径后，阅读本文件。

`generate-batch` 是此回退路径中的一个 CLI 子命令。它不是该技能（skill）的顶层模式。
用户请求中出现 `batch` 一词，本身并不代表用户选择使用 CLI。

## 此 CLI 的功能
- `generate`：根据提示词（prompt）生成新图像
- `edit`：编辑一张或多张现有图像
- `generate-batch`：在用户明确选择 CLI/API/模型控制选项后，从 JSONL 文件运行多个生成任务

实际 API 调用需要**网络访问权限** + `OPENAI_API_KEY`。`--dry-run` 不需要。

## 快速开始（适用于任意代码仓库）
为技能 CLI 设置一个稳定的路径（`CODEX_HOME` 默认为 `~/.codex`）：

```
export CODEX_HOME="${CODEX_HOME:-$HOME/.codex}"
export IMAGE_GEN="$CODEX_HOME/skills/.system/imagegen/scripts/image_gen.py"
```

使用该环境的包管理器将依赖项安装到其中。在由 uv 管理的环境中，仍首选 `uv pip install ...`。

## 快速开始

试运行（dry-run）（不调用 API；不需要网络；不需要 `openai` 包）：

```bash
python "$IMAGE_GEN" generate \
  --prompt "Test" \
  --out output/imagegen/test.png \
  --dry-run
```

注意：
- 单次试运行会打印 API 请求载荷（payload）和计算出的输出路径。
- 代码仓库内的最终产物应存放在 `output/imagegen/` 下。

生成（需要 `OPENAI_API_KEY` + 网络）：

```bash
python "$IMAGE_GEN" generate \
  --prompt "A cozy alpine cabin at dawn" \
  --size 1024x1024 \
  --out output/imagegen/alpine-cabin.png
```

编辑：

```bash
python "$IMAGE_GEN" edit \
  --image input.png \
  --prompt "Replace only the background with a warm sunset" \
  --out output/imagegen/sunset-edit.png
```

## 使用限制
- 激活正确的环境后，直接使用随附的 CLI（`python "$IMAGE_GEN" ...`）。
- **不要**创建一次性运行脚本（例如 `gen_images.py`），除非用户明确要求自定义封装程序（wrapper）。
- **绝不要修改** `scripts/image_gen.py`。如果缺少某项功能，请先询问用户，再进行任何其他操作。
- 不要擅自从 CLI `gpt-image-2` 或内置 `image_gen` 降级到 CLI `gpt-image-1.5`；除非用户明确要求使用 `gpt-image-1.5`，否则请先询问。

## 默认值
- 模型：`gpt-image-2`
- 此 CLI 支持的模型系列：GPT Image 模型（`gpt-image-*`）
- 尺寸：`auto`
- 质量：`medium`
- 输出格式：`png`
- 默认单次输出路径：`output/imagegen/output.png`
- 背景：除非设置了 `--background`，否则不指定

## gpt-image-2 尺寸与模型使用指南

`gpt-image-2` 是新 CLI 回退任务的默认模型。

- 使用 `--quality low` 进行快速草稿、缩略图和快速迭代。
- 对于最终素材、密集文本、图表、对主体身份一致性敏感的编辑以及高分辨率输出，使用 `--quality medium`、`--quality high` 或 `--quality auto`。
- 正方形图像通常生成最快。使用 `--size 1024x1024` 生成快速正方形草稿。
- 如果用户要求 4K 规格输出，横向使用 `--size 3840x2160`，纵向使用 `--size 2160x3840`。
- 不要对 `gpt-image-2` 传入 `--input-fidelity`；该模型始终以高保真度（high fidelity）处理图像输入。
- 不要对 CLI `gpt-image-2` 使用 `--background transparent`；除非用户明确要求使用 `gpt-image-1.5`，否则在使用该模型前请先询问。

常用的 `gpt-image-2` 尺寸：
- `1024x1024`
- `1536x1024`
- `1024x1536`
- `2048x2048`
- `2048x1152`
- `3840x2160`
- `2160x3840`
- `auto`

`gpt-image-2` 尺寸限制：
- 最长边 `<= 3840px`
- 两条边均为 `16px` 的倍数
- 长边与短边之比 `<= 3:1`
- 总像素数介于 `655,360` 和 `8,294,400` 之间
- 总像素数超过 `2560x1440` 的输出属于实验性功能

快速草稿：

```bash
python "$IMAGE_GEN" generate \
  --prompt "A product thumbnail of a matte ceramic mug on a stone surface" \
  --quality low \
  --size 1024x1024 \
  --out output/imagegen/mug-draft.png
```

最终 2K 横向图像：

```bash
python "$IMAGE_GEN" generate \
  --prompt "A polished landing-page hero image of a matte ceramic mug on a stone surface" \
  --quality high \
  --size 2048x1152 \
  --out output/imagegen/mug-hero.png
```

4K 横向图像：

```bash
python "$IMAGE_GEN" generate \
  --prompt "A detailed architectural visualization at golden hour" \
  --size 3840x2160 \
  --quality high \
  --out output/imagegen/architecture-4k.png
```

真正透明输出回退请求：

除非用户明确要求使用 `gpt-image-1.5`，否则在使用此命令前请先请求确认。

```bash
python "$IMAGE_GEN" generate \
  --model gpt-image-1.5 \
  --prompt "A clean product cutout on a transparent background" \
  --background transparent \
  --output-format png \
  --out output/imagegen/product-cutout.png
```

说明 CLI `gpt-image-2` 不支持 `background=transparent`，因此透明 CLI 输出需要经过确认后回退到 `gpt-image-1.5`。

## 质量、输入保真度（input fidelity）和蒙版（mask）（仅限 CLI 回退）
这些是显式的 CLI 控制选项。它们不是内置 `image_gen` 工具的参数。

- `--quality` 适用于 `generate`、`edit` 和 `generate-batch`：`low|medium|high|auto`
- `--input-fidelity` **仅适用于编辑**，且校验时仅接受 `low|high`；`gpt-image-2` 不支持该参数
- `--mask` **仅适用于编辑**

示例：

```bash
python "$IMAGE_GEN" edit \
  --model gpt-image-1.5 \
  --image input.png \
  --prompt "Change only the background" \
  --quality high \
  --input-fidelity high \
  --out output/imagegen/background-edit.png
```

蒙版注意事项：
- 对于多图像编辑，请重复传入 `--image` 标志。图像顺序有意义，因此请在提示词中按索引和作用描述每张图像。
- CLI 仅接受一个 `--mask`。
- 图像与蒙版必须具有相同的尺寸和格式，且各自均小于 50MB。
- 蒙版必须包含透明度通道（alpha channel）。
- 如果提供多张输入图像，蒙版将应用于第一张图像。
- 蒙版处理由提示词引导；不要承诺蒙版边界能够实现精确的像素级匹配。
- 尽可能使用 PNG 蒙版；脚本会尽力处理蒙版，除文件检查/警告外，不会执行完整的预检验证。
- 在编辑提示词中，重复说明必须保持不变的条件（`仅更改背景；保持主体不变`），以减少偏移。

## 输出处理
- 使用 `tmp/imagegen/` 存放临时 JSONL 输入或临时工作文件。
- 使用 `output/imagegen/` 存放最终输出。
- 如果目标文件已存在，重新运行将失败，除非传入 `--force`。
- `--out-dir` 会将单次运行的文件命名改为 `image_1.<ext>`、`image_2.<ext>`，依此类推。
- 缩小尺寸后的副本默认使用后缀 `-web`，除非另行指定。

## 常见用法

使用增强字段生成：

```bash
python "$IMAGE_GEN" generate \
  --prompt "A minimal hero image of a ceramic coffee mug" \
  --use-case "product-mockup" \
  --style "clean product photography" \
  --composition "wide product shot with usable negative space for page copy" \
  --constraints "no logos, no text" \
  --out output/imagegen/mug-hero.png
```

生成图像，同时写入一个缩小尺寸的副本以加快网页加载：

```bash
python "$IMAGE_GEN" generate \
  --prompt "A cozy alpine cabin at dawn" \
  --size 1024x1024 \
  --downscale-max-dim 1024 \
  --out output/imagegen/alpine-cabin.png
```

并发处理多个提示词进行生成（异步批处理（async batch））：

```bash
mkdir -p tmp/imagegen output/imagegen/batch
cat > tmp/imagegen/prompts.jsonl << 'EOF'
{"prompt":"Cavernous hangar interior with a compact shuttle parked near the center","use_case":"stylized-concept","composition":"wide-angle, low-angle","lighting":"volumetric light rays through drifting fog","constraints":"no logos or trademarks; no watermark","size":"1536x1024"}
{"prompt":"Gray wolf in profile in a snowy forest","use_case":"photorealistic-natural","composition":"eye-level","constraints":"no logos or trademarks; no watermark","size":"1024x1024"}
EOF

python "$IMAGE_GEN" generate-batch \
  --input tmp/imagegen/prompts.jsonl \
  --out-dir output/imagegen/batch \
  --concurrency 5

rm -f tmp/imagegen/prompts.jsonl
```

注意：
- `generate-batch` 需要 `--out-dir`。
- generate-batch 需要 --out-dir。
- 使用 `--concurrency` 控制并发度（默认为 `5`）。
- JSONL 支持按任务覆盖设置（例如 `size`、`quality`、`background`、`output_format`、`output_compression`、`moderation`、`n`、`model`、`out` 以及提示词增强字段）。
- `--n` 为单个提示词生成多个变体；`generate-batch` 用于处理多个不同的提示词。
- 在批处理模式下，每个任务的 `out` 被视为 `--out-dir` 下的文件名。
- 当用户要求交付多个素材时，为每个不同的素材提供一个提示词/任务，并尽可能使用具有语义的文件名。## 命令行界面（CLI）说明
- 支持的尺寸取决于模型。`gpt-image-2` 支持在约束范围内灵活设置尺寸；较早的 GPT Image 模型支持 `1024x1024`、`1536x1024`、`1024x1536` 或 `auto`。
- 命令行界面输出真正透明的图像要求 `output_format` 为 `png` 或 `webp`，且 `gpt-image-2` 不支持此功能。
- 支持 `--prompt-file`、`--output-compression`、`--moderation`、`--max-attempts`、`--fail-fast`、`--force` 和 `--no-augment`。
- 此命令行界面专为 GPT Image 模型设计。请勿假定较早的非 GPT 图像模型的行为也适用于此处。

## 另请参阅
- 回退命令行界面模式的应用程序编程接口（API）参数速查：`references/image-api.md`
- 两种顶层模式共用的提示词（Prompt）示例：`references/sample-prompts.md`
- 回退命令行界面模式的网络/沙箱（Sandbox）说明：`references/codex-network.md`
- 优先使用内置功能的透明图像工作流（Workflow）：`SKILL.md`