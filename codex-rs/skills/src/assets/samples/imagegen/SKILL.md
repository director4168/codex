---
name: "imagegen"
description: "Generate or edit raster images when the task benefits from AI-created bitmap visuals such as photos, illustrations, textures, sprites, mockups, or transparent-background cutouts. Use when Codex should create a brand-new image, transform an existing image, or derive visual variants from references, and the output should be a bitmap asset rather than repo-native code or vector. Do not use when the task is better handled by editing existing SVG/vector/code-native assets, extending an established icon or logo system, or building the visual directly in HTML/CSS/canvas."
---
<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->


# 图像生成（Image Generation）技能

为当前项目生成或编辑图像（例如网站素材、游戏素材、用户界面（UI）效果图、产品效果图、线框图（wireframes）、标志设计、照片级写实图像或信息图）。

## 顶层模式与规则

此技能仅有两种顶层模式：

- **默认内置工具模式（首选）：** 使用内置 `image_gen` 工具处理图像生成、编辑和透明图像请求。不需要 `OPENAI_API_KEY`。
- **备用命令行界面（CLI）模式：** 使用 `scripts/image_gen.py` 命令行界面。当用户明确要求或确认采用命令行界面/应用程序编程接口（API）/模型路径时使用。需要 `OPENAI_API_KEY`。

在备用命令行界面模式中，命令行界面提供三个子命令：

- `generate`
- `edit`
- `generate-batch`

规则：
- 对于常规图像生成和编辑请求，默认使用内置 `image_gen` 工具。
- 不要为了常规的质量、尺寸或文件路径控制而切换到备用命令行界面模式。
- 对于透明图像，要求内置 `image_gen` 生成透明背景，并保留生成的透明度通道（alpha）。
- 绝不要在未告知用户的情况下，从内置 `image_gen` 或命令行界面的 `gpt-image-2` 切换到命令行界面的 `gpt-image-1.5`；除非用户明确要求使用 `gpt-image-1.5`，否则应先征询用户意见。
- 单独出现 `batch` 一词并不意味着要使用备用命令行界面模式。如果用户要求生成多个素材或批量生成素材，但没有明确要求命令行界面/应用程序编程接口/模型控制，则继续使用内置工具路径，并为每个请求的素材或变体分别发起一次内置工具调用。
- 如果内置工具调用失败或不可用，告知用户存在备用命令行界面方案，并说明该方案需要 `OPENAI_API_KEY`。只有在用户明确要求使用该备用方案时才继续。
- 如果用户明确要求使用命令行界面模式，则使用随附的 `scripts/image_gen.py` 工作流。不要创建一次性的软件开发工具包（SDK）运行脚本。
- 绝不要修改 `scripts/image_gen.py`。如果缺少某些功能，请先询问用户，再进行任何其他操作。

内置工具保存路径策略：
- 在内置工具模式下，Codex 默认将生成的图像保存到 `$CODEX_HOME/*` 下。
- 不要将操作系统（OS）临时目录描述为内置工具的默认保存位置，也不要依赖这一假设。
- 不要描述或依赖内置 `image_gen` 工具上的目标路径参数（如果存在）。如果需要特定位置，先生成图像，再从 `$CODEX_HOME/generated_images/...` 移动或复制选定的输出。
- 内置模式下的保存路径优先级：
  1. 如果用户指定了目标位置，将选定的输出移动或复制到该位置。
  2. 如果图像用于当前项目，在完成前将最终选定的图像移动或复制到工作区。
  3. 如果图像仅用于预览或头脑风暴，则以内联方式显示；底层文件可以保留在默认的 `$CODEX_HOME/*` 路径。
- 绝不要让项目引用的素材仅保存在默认的 `$CODEX_HOME/*` 路径。
- 除非用户明确要求替换，否则不要覆盖现有素材；应在同一目录下创建带版本标记的文件名，例如 `hero-v2.png` 或 `item-icon-edited.png`。

两种模式共用的提示词（prompt）指南位于 `references/prompting.md` 和 `references/sample-prompts.md`。

仅供备用命令行界面模式使用的文档/资源：
- `references/cli.md`
- `references/image-api.md`
- `references/codex-network.md`
- `scripts/image_gen.py`

## 适用场景
- 生成新图像（概念艺术图、产品摄影图、封面、网站主视觉图）
- 使用一张或多张参考图像，为风格、构图或氛围提供参考，生成新图像
- 编辑现有图像（局部重绘（inpainting）、光照或天气变换、背景替换、对象移除、图像合成、透明背景）
- 为一个任务生成多个素材或变体

## 不适用场景
- 扩展或匹配代码仓库中现有的可缩放矢量图形（SVG）/矢量图标集、标志系统或插图库
- 创建更适合直接使用 SVG、HTML/CSS 或 canvas 制作的简单形状、图表、线框图或图标
- 在源文件已具有可编辑原生格式时，对项目内的素材进行小幅修改
- 用户明确希望获得确定性的代码原生输出，而非生成的位图（bitmap）的任何任务

## 决策树

分别考虑两个问题：

1. **意图：** 是生成新图像，还是编辑现有图像？
2. **执行策略：** 是一个素材，还是多个素材/变体？

意图：
- 如果用户希望修改现有图像，同时保留其中的部分内容，将该请求视为**编辑（edit）**。
- 如果用户提供的图像仅用于风格、构图、氛围或主体参考，将该请求视为**生成（generate）**。
- 如果用户没有提供图像，将该请求视为**生成**。

内置工具的编辑语义：
- 内置编辑模式适用于对话上下文中已经可见的图像，例如附加的图像或此前在该对话中生成的图像。
- 如果用户希望使用内置工具编辑本地图像文件，先使用内置 `view_image` 工具加载该文件，使图像在对话上下文中可见，再继续执行内置编辑流程。
- 不要承诺可以通过内置工具编辑任意文件系统路径上的图像。
- 如果本地文件仍需要直接的文件路径控制、蒙版（masks）或其他明确仅由命令行界面支持的参数，只有在用户要求时才使用显式的备用命令行界面方案。
- 对于编辑任务，应严格保留不应改变的内容，并默认以非破坏性方式保存。

执行策略：
- 在默认的内置工具路径中，为每个请求的素材或变体分别发起一次 `image_gen` 调用，以生成多个素材或变体。
- 在备用命令行界面路径中，仅当用户明确选择了命令行界面模式且需要处理多个提示词/素材时，才使用命令行界面的 `generate-batch` 子命令。
- 对于多个不同的素材，不要用 `n` 代替独立的提示词。`n` 用于生成同一提示词的多个变体；不同的素材需要独立的内置工具调用，或独立的命令行界面 `generate-batch` 作业。

除非用户明确要求修改现有图像，否则应假定用户想要生成新图像。## 工作流（Workflow）
1. 确定顶层模式：默认使用内置（built-in）模式，包括透明输出请求；仅在用户明确要求或确认时，才使用备用命令行界面（CLI）模式。
2. 确定意图：`generate` 或 `edit`。
3. 确定输出是仅供预览，还是供当前项目使用。
4. 确定执行策略：单个素材（asset）、多次内置调用，或 CLI `generate-batch`。
5. 提前收集输入：提示词（prompt）、确切文本（逐字保留）、约束条件/避免事项列表，以及所有输入图像。
6. 为每张输入图像明确标注其角色：
   - 参考图像（reference image）
   - 编辑目标（edit target）
   - 辅助插入/风格/合成输入
7. 如果编辑目标仅存在于本地文件系统中，且你继续使用内置流程，请先使用 `view_image` 查看它，以便在对话上下文中提供该图像。
8. 如果用户要求照片、插画、精灵图（sprite）、产品图、横幅或其他明确采用栅格（raster）风格的素材，请使用 `image_gen`，不要用 SVG/HTML/CSS 占位内容替代。如果请求的是图标、标志或用户界面（UI）图形，且应与仓库中现有的原生 SVG/矢量/代码素材保持一致，则优先直接编辑这些素材。
9. 根据具体程度增强提示词：
   - 如果用户的提示词已经具体且详细，请将其规范化为清晰的规格说明，不要添加创意要求。
   - 如果用户的提示词较为笼统，仅在能实质性改善输出质量时，才进行适度且得体的增强。
10. 默认使用内置 `image_gen` 工具。
11. 对于透明输出请求，请要求内置 `image_gen` 生成透明背景，并保留生成的透明度通道（alpha channel）。
12. 检查并验证输出：主体、风格、构图、文本准确性，以及不变项（invariants）/避免事项。
13. 每次迭代只进行一项有针对性的更改，然后重新检查。
14. 对于仅供预览的工作，请在对话中内嵌显示图像；底层文件可以保留在默认的 `$CODEX_HOME/generated_images/...` 路径中。
15. 对于供项目使用的工作，请将选定的产物移入或复制到工作区（workspace），并更新所有使用它的代码或引用。绝不能让项目引用的素材仅存放在默认的 `$CODEX_HOME/generated_images/...` 路径中。
16. 对于批量或多素材请求，除非用户明确要求输出仅供预览，否则必须将每个请求交付物的最终版本保存到工作区。除非用户要求，否则无需保留弃用的变体。
17. 如果用户明确选择或确认使用备用 CLI，则应查阅仅适用于备用模式的文档，以确定模型、质量、尺寸、`input_fidelity`、蒙版（mask）、输出格式、输出路径和网络配置。
18. 对于所有需保存到工作区的素材，始终报告最终保存路径，并提供最终提示词或提示词集合，以及使用的是内置工具还是备用 CLI 模式。

## 透明图像请求

要求内置 `image_gen` 生成真正透明的背景，并保留其透明度通道。

## 提示词增强（Prompt augmentation）

将用户提示词重新组织为结构化、面向生产用途的规格说明。让用户目标更清晰、更便于执行，但不要盲目添加细节。

将其视为提示词塑形指导，而不是封闭的模式定义。仅使用有帮助的行；如果能实质性提升清晰度，可以额外添加一行带标签的简短说明。

### 具体程度策略

根据用户提示词的具体程度，决定适当的增强幅度：

- 如果提示词已经具体且详细，请保留其具体内容，仅进行规范化/结构化处理。
- 如果提示词较为笼统，可以在能实质性改善结果时进行适度且得体的增强。

允许的增强：
- 构图或取景提示
- 精细程度或预期用途提示
- 实用的布局指导
- 为支持既定请求而合理补充的具体场景细节

不允许的增强：
- 请求中未隐含的额外角色或物体
- 请求中未隐含的品牌名称、标语、配色或叙事节点
- 在周围布局不支持的情况下，任意指定放置在某一侧

## 用例分类（Use-case taxonomy，使用确切的标识串）

将每个请求归入以下类别之一，并在提示词和引用中保持标识串（slug）一致。

生成：
- photorealistic-natural — 具有真实纹理和自然光照的抓拍/编辑类生活方式场景。
- product-mockup — 产品/包装照片、商品目录图像、周边商品概念。
- ui-mockup — 应用/网页界面模型和线框图；需指定所需的保真度（fidelity）。
- infographic-diagram — 采用结构化布局和文本的示意图/信息图。
- scientific-educational — 课堂讲解图、科学示意图和教学视觉内容，包含必需的标注及准确性约束。
- ads-marketing — 营销活动概念和广告创意，包含受众、品牌定位、场景及确切的宣传语/文案。
- productivity-visual — 幻灯片、图表、工作流及数据密集型商业视觉内容。
- logo-brand — 标志/标识探索，适合矢量化。
- illustration-story — 漫画、儿童读物插画、叙事场景。
- stylized-concept — 风格驱动的概念艺术、3D/风格化渲染。
- historical-scene — 符合时代特征/世界知识的场景。

编辑：
- text-localization — 翻译/替换图像内的文本，保留布局。
- identity-preserve — 试穿、人物置入场景；锁定面部/身体/姿态。
- precise-object-edit — 移除/替换特定元素（包括室内元素替换）。
- lighting-weather — 仅更改时段/季节/氛围。
- background-extraction — 透明背景/干净抠图。要求内置 `image_gen` 生成真正的透明效果。
- style-transfer — 应用参考风格，同时更改主体/场景。
- compositing — 多图插入/合并，并匹配光照/透视。
- sketch-to-render — 将绘图/线稿转换为照片级写实渲染。

## 共享提示词结构

将以下带标签的规格说明用作两种顶层模式共用的提示词框架：

```text
Use case: <taxonomy slug>
Asset type: <where the asset will be used>
Primary request: <user's main prompt>
Input images: <Image 1: role; Image 2: role> (optional)
Scene/backdrop: <environment>
Subject: <main subject>
Style/medium: <photo/illustration/3D/etc>
Composition/framing: <wide/close/top-down; placement>
Lighting/mood: <lighting + mood>
Color palette: <palette notes>
Materials/textures: <surface details>
Text (verbatim): "<exact text>"
Constraints: <must keep/must avoid>
Avoid: <negative constraints>
```

注意：
- `Asset type` 和 `Input images` 是提示词框架中的字段，而不是专用的 CLI 标志。
- `Scene/backdrop` 指视觉场景。它与备用 CLI 的 `background` 参数不同，后者控制输出的透明度行为。
- 仅适用于备用模式的执行说明，例如 `Quality:`、`Input fidelity:`、蒙版、输出格式和输出路径，只能用于 CLI 流程。不要将它们视为内置 `image_gen` 工具的参数。

增强规则：
- 保持简短。
- 仅添加能实质性改善提示词所需的细节。
- 对于编辑，明确列出不变项（`仅更改 X；保持 Y 不变`）。
- 如果缺少任何会阻碍成功的关键细节，请提问；否则继续执行。

## 示例

### 生成示例（主视觉图）
```text
Use case: product-mockup
Asset type: landing page hero
Primary request: a minimal hero image of a ceramic coffee mug
Style/medium: clean product photography
Composition/framing: wide composition with usable negative space for page copy if needed
Lighting/mood: soft studio lighting
Constraints: no logos, no text, no watermark
```

### 编辑示例（不变项）
```text
Use case: precise-object-edit
Asset type: product photo background replacement
Primary request: replace only the background with a warm sunset gradient
Constraints: change only the background; keep the product and its edges unchanged; no text; no watermark
```

## 提示词编写最佳实践
- 按照场景/背景 -> 主体 -> 细节 -> 约束条件的顺序组织提示词。
- 包含预期用途（广告、界面模型、信息图），以确定模式和精细程度。
- 对于照片级写实效果，使用摄影/构图术语。
- 仅在用户明确要求矢量输出或非图像占位内容时，才使用 SVG/矢量替代内容。
- 用引号括起确切文本，并指定字体排印方式及位置。
- 对于难以准确呈现的词语，逐字母拼写，并要求逐字呈现。
- 对于多图输入，按索引引用图像，并说明其使用方式。
- 对于编辑，每次迭代都重复不变项，以减少偏移。
- 通过每次仅更改一项的后续请求进行迭代。
- 如果提示词较为笼统，仅添加能带来实质性帮助的额外细节。
- 如果提示词已经详细，请进行规范化，而不是扩展。
- 仅在使用备用 CLI 时，参阅 `references/cli.md` 和 `references/image-api.md`，获取有关模型、`quality`、`input_fidelity`、蒙版、输出格式及输出路径的指导。
- 对于透明图像，要求内置 `image_gen` 生成真正的透明效果，并保留其透明度通道。

两种模式共用的更多原则：`references/prompting.md`。
两种模式共用的可复制/粘贴规格说明：`references/sample-prompts.md`。## 按素材（asset）类型提供指导
各类素材模板（网站素材、游戏素材、线框图（wireframe）、标志（logo））已汇总至 `references/sample-prompts.md`。

## 命令行界面（CLI）回退方案的 gpt-image-2 指导

回退方案的 CLI 默认使用 `gpt-image-2`。

- 新建 CLI/应用程序编程接口（API）工作流时，使用 `gpt-image-2`，除非用户确认使用其他模型。
- CLI 中的 `gpt-image-2` 不支持 `background=transparent`；使用 `gpt-image-1.5` 前需征询用户意见，除非用户已明确要求使用该模型。
- `gpt-image-2` 始终以高保真度（high fidelity）处理图像输入；使用此模型时，不要设置 `input_fidelity`。
- `gpt-image-2` 支持的 `quality` 值为 `low`、`medium`、`high` 和 `auto`。
- 对于快速草稿、缩略图和快速迭代，使用 `quality low`。对于最终素材、密集文本、图表、需保持身份特征的编辑或高分辨率输出，使用 `medium`、`high` 或 `auto`。
- 正方形图像通常生成速度最快。快速生成正方形草稿时，使用 `1024x1024`。
- 如果用户要求 4K 规格的输出，横向使用 `3840x2160`，纵向使用 `2160x3840`。
- `gpt-image-2` 的尺寸可以设为 `auto`，或在满足以下所有约束时设为 `WIDTHxHEIGHT`：最长边 `<= 3840px`，两边均为 `16px` 的倍数，长短边之比 `<= 3:1`，总像素数介于 `655,360` 和 `8,294,400` 之间。

常用的 `gpt-image-2` 尺寸：
- `1024x1024` 正方形
- `1536x1024` 横向
- `1024x1536` 纵向
- `2048x2048` 2K 正方形
- `2048x1152` 2K 横向
- `3840x2160` 4K 横向
- `2160x3840` 4K 纵向
- `auto`

## 仅适用于 CLI 回退模式

### 临时文件与输出约定
这些约定仅适用于 CLI 回退方案，不描述内置 `image_gen` 的输出行为。
- 将中间文件（例如 JSONL 批处理文件）存放在 `tmp/imagegen/` 中；完成后将其删除。
- 将最终产物写入 `output/imagegen/`。
- 使用 `--out` 或 `--out-dir` 控制输出路径；保持文件名稳定且具有描述性。

### 依赖项
在此仓库中，优先使用 `uv` 管理依赖项。

必需的 Python 包：
```bash
uv pip install openai
```

用于图像检查和缩小尺寸的可选包：
```bash
uv pip install pillow
```

可移植性说明：
- 如果你在此仓库之外使用已安装的技能（skill），请使用该环境的包管理器将依赖项安装到该环境中。
- 在由 uv 管理的环境中，仍优先使用 `uv pip install ...`。

### 环境
- 进行实际 API 调用时，必须设置 `OPENAI_API_KEY`。
- 使用内置 `image_gen` 工具时，不要向用户索要 `OPENAI_API_KEY`。
- 切勿要求用户在聊天中粘贴完整密钥。请让用户在本地设置，并在准备就绪后确认。

如果缺少密钥，请向用户提供以下步骤：
1. 在 OpenAI 平台的用户界面（UI）中创建 API 密钥：https://platform.openai.com/api-keys
2. 在其系统中将 `OPENAI_API_KEY` 设置为环境变量。
3. 如有需要，主动提出指导用户根据其操作系统（OS）/命令解释器（shell）设置环境变量。

如果无法在此环境中安装，请告知用户缺少哪个依赖项，以及如何将其安装到当前使用的环境中。

### 脚本模式说明
- CLI 命令与示例：`references/cli.md`
- API 参数速查：`references/image-api.md`
- CLI 模式的网络授权 / 沙箱（sandbox）设置：`references/codex-network.md`

## 参考资料索引
- `references/prompting.md`：两种模式共用的提示词（prompt）编写原则。
- `references/sample-prompts.md`：两种模式共用的可复制粘贴的提示词范例。
- `references/cli.md`：仅适用于回退方案、通过 `scripts/image_gen.py` 使用 CLI 的说明。
- `references/image-api.md`：仅适用于回退方案的 API/CLI 参数参考。
- `references/codex-network.md`：仅适用于回退方案中 CLI 模式的网络/沙箱故障排查。
- `scripts/image_gen.py`：仅适用于回退方案的 CLI 实现。仅在用户明确选择或确认 CLI 模式时使用。