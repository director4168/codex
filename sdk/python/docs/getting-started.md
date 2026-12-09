<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 快速入门

本指南将帮助你安装并运行已发布的 OpenAI Codex Python 软件开发工具包（SDK），
并在一个对话线程（thread）中进行多轮交互。

## 1. 安装

安装 SDK：

```bash
pip install openai-codex
```

要求：

- Python `>=3.10`
- 已有的 Codex 账户会话，或使用下述登录流程之一

SDK 会自动安装与其匹配的 `openai-codex-cli-bin` 运行时依赖。
SDK 稳定版与对应的 Codex 命令行界面（CLI）稳定版保持同步。

## 2. 按需进行身份验证

现有的 Codex 身份验证信息会自动复用。如需通过浏览器登录 ChatGPT：

```python
from openai_codex import Codex

with Codex() as codex:
    login = codex.login_chatgpt()
    print(login.auth_url)
    print(login.wait().success)
```

如需使用设备码（device code）登录：

```python
with Codex() as codex:
    login = codex.login_chatgpt_device_code()
    print(login.verification_url, login.user_code)
    print(login.wait().success)
```

如需使用 API 密钥（API key）登录：

```python
with Codex() as codex:
    codex.login_api_key("sk-...")
    print(codex.account().account)
```

## 3. 运行一个轮次

```python
from openai_codex import Codex, Sandbox

with Codex() as codex:
    thread = codex.thread_start(sandbox=Sandbox.workspace_write)
    result = thread.run("Say hello in one sentence.")

    print("Thread:", thread.id)
    print("Text:", result.final_response)
    print("Items:", len(result.items))
```

`Thread.run(...)` 会启动一个轮次（turn），等待其完成，然后返回
`TurnResult`。普通字符串是 `TextInput(...)` 的简写形式。

当你需要通过 `TurnHandle` 进行流式处理（streaming）、引导（steering）
或中断正在进行的轮次时，请使用 `Thread.turn(...)`。

对于来自其他智能体（agent）、工具或应用程序的**不可信内容（untrusted content）**，请传入
[`ExternalMessage`](api-reference.md#externalmessage)。它保留工具级权限，
不会构成用户授权或批准。普通字符串和 `TextInput` 表示用户输入。

## 4. 选择沙箱访问权限

使用同一个枚举（enum）设置初始线程的沙箱（sandbox）访问权限，以及后续轮次的覆盖设置：

```python
from openai_codex import Codex, Sandbox

with Codex() as codex:
    thread = codex.thread_start(sandbox=Sandbox.workspace_write)
    thread.run("Make the requested changes.")
    review = thread.run("Review the diff only.", sandbox=Sandbox.read_only)
```

可用的预设：

- `Sandbox.read_only`：允许读取文件，但不允许写入。
- `Sandbox.workspace_write`：允许读取文件，并在工作区（workspace）及
  配置的可写根目录内写入；这是在工作区中执行任务时的常规默认设置。
- `Sandbox.full_access`：运行时不限制文件系统访问。

省略 `sandbox=` 时，Codex 会使用其配置的默认值。轮次的覆盖设置
也会应用于该线程中的后续轮次。

## 5. 继续一个线程

```python
from openai_codex import Codex

with Codex() as codex:
    thread = codex.thread_start()
    thread.run("Summarize Rust ownership in two bullets.")
    result = thread.run("Now explain it to a Python developer.")
    print(result.final_response)
```

如需稍后恢复已存储的线程：

```python
with Codex() as codex:
    thread = codex.thread_resume("thr_123")
    print(thread.run("Continue where we left off.").final_response)
```

## 6. 使用异步客户端

```python
import asyncio

from openai_codex import AsyncCodex, Sandbox


async def main() -> None:
    async with AsyncCodex() as codex:
        thread = await codex.thread_start(sandbox=Sandbox.workspace_write)
        result = await thread.run("Continue where we left off.")
        print(result.final_response)


asyncio.run(main())
```

## 7. 获取帮助

Python 内置的文档工具涵盖了 SDK 精心设计的对外接口：

```python
import openai_codex
from openai_codex import Codex, CodexConfig

help(openai_codex)
help(Codex)
help(CodexConfig)
```

```bash
python -m pydoc openai_codex
```

## 基于此仓库进行开发

使用已检出源码的贡献者可以从仓库安装开发依赖：

```bash
cd sdk/python
uv sync --group dev
source .venv/bin/activate
```

## 后续阅读

- [API 参考](https://github.com/openai/codex/blob/main/sdk/python/docs/api-reference.md)
- [常见问题（FAQ）](https://github.com/openai/codex/blob/main/sdk/python/docs/faq.md)
- [可运行的示例](https://github.com/openai/codex/blob/main/sdk/python/examples/README.md)