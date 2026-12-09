<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# Python 软件开发工具包（SDK）示例

每个示例文件夹都包含可运行的版本：

- `sync.py`（公共同步接口（public sync surface）：`Codex`）
- `async.py`（公共异步接口（public async surface）：`AsyncCodex`）

所有示例均有意仅使用 `openai_codex` 和 `openai_codex.types`
公开导出的 SDK 接口。

对于纯文本轮次（turn），示例使用普通字符串；对于多模态（multimodal）
或结构化输入列表，则使用类型化输入对象（typed input objects）。

对于来自其他智能体（agent）、工具或应用程序的不可信内容，请使用 `ExternalMessage`。
它保留工具级权限（tool-level authority），不会赋予用户授权或批准；示例 16 会先确立用户的任务。

## 前置条件

- Python `>=3.10`
- 为用于运行示例的同一个 Python 解释器安装 SDK

安装已发布的 SDK：

```bash
python -m pip install openai-codex
```

SDK 会安装其固定版本的 `openai-codex-cli-bin` 运行时（runtime）依赖。
固定的运行时版本由 SDK 包依赖指定。

## 从检出的代码运行

使用这些已纳入版本控制的脚本的贡献者应在 `sdk/python` 中安装开发依赖：

```bash
uv sync --group dev
source .venv/bin/activate
```

这些示例会通过引导过程（bootstrap）从 `sdk/python/src` 导入本地 SDK。如果尚未安装固定版本的
运行时，引导过程会为当前使用的解释器安装匹配的运行时包，并在完成后清理临时文件。

## 运行示例

在 `sdk/python` 中运行：

```bash
python examples/<example-folder>/sync.py
python examples/<example-folder>/async.py
```

已纳入版本控制的示例会自动使用本地 SDK 源码树。

## 推荐的首次运行

```bash
python examples/01_quickstart_constructor/sync.py
python examples/01_quickstart_constructor/async.py
```

## 索引

- `01_quickstart_constructor/`
  - 首次运行 / 基本健全性检查（sanity check）
- `02_turn_run/`
  - 检查完整的轮次输出字段
- `03_turn_stream_events/`
  - 流式处理一个轮次，并显示精简的精选事件视图
- `04_models_and_metadata/`
  - 发现所连接运行时的可见模型
- `05_existing_thread/`
  - 恢复一个实际存在的会话线程（thread）（在脚本中创建）
- `06_thread_lifecycle_and_controls/`
  - 会话线程生命周期 + 控制调用
- `07_image_and_text/`
  - 图像数据 URL（data URL）+ 文本多模态轮次
- `08_local_image_and_text/`
  - 使用生成的临时示例图像，执行本地图像 + 文本多模态轮次
- `09_async_parity/`
  - 功能对等（parity）风格的同步流程（异步功能对等实现见其他示例）
- `10_error_handling_and_retry/`
  - 过载重试模式 + 类型化错误处理结构
- `11_cli_mini_app/`
  - 交互式聊天循环
- `12_turn_params_kitchen_sink/`
  - 使用精选的高级 `turn(...)` 配置生成结构化输出（structured output）
- `13_model_select_and_turn_params/`
  - 列出模型，选择最高级别的模型及其支持的最高推理强度（reasoning effort），运行轮次，打印消息和用量
- `14_turn_controls/`
  - 分别演示 `steer()` 和 `interrupt()`，并提供简洁摘要
- `15_login_and_account/`
  - 浏览器登录句柄（handle）的生命周期、取消操作和账户检查
- `16_external_message/`
  - 在用户授权的任务中处理不可信的外部通知