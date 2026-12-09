<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# OpenAI Codex Python 软件开发工具包（SDK）

构建 Python 应用程序，启动 Codex 会话线程（thread）、执行轮次（turn）、流式传输进度，
并控制工作区（workspace）访问权限。

## 安装

安装 SDK：

```bash
pip install openai-codex
```

## 快速入门

如果已有 Codex 身份验证（authentication）信息，
SDK 会复用这些信息：

```python
from openai_codex import Codex

with Codex() as codex:
    thread = codex.thread_start()
    result = thread.run("Explain this repository in three bullets.")
    print(result.final_response)
```

`thread.run(...)` 返回一个 `TurnResult`，其中包含最终响应、
收集到的条目（item）以及词元（token）用量。

## 身份验证

现有的 Codex 身份验证信息会被自动复用。要显式启动 ChatGPT
浏览器登录：

```python
from openai_codex import Codex

with Codex() as codex:
    login = codex.login_chatgpt()
    print(login.auth_url)
    print(login.wait().success)
```

使用设备代码（device code）登录：

```python
with Codex() as codex:
    login = codex.login_chatgpt_device_code()
    print(login.verification_url, login.user_code)
    login.wait()
```

使用 API 密钥（API key）登录：

```python
with Codex() as codex:
    codex.login_api_key("sk-...")
```

## 内置帮助

使用 Python 的标准文档工具 `help(openai_codex)`、`help(Codex)` 或
`python -m pydoc openai_codex`。

## 文档

- [入门指南](https://github.com/openai/codex/blob/main/sdk/python/docs/getting-started.md)
- [API 参考](https://github.com/openai/codex/blob/main/sdk/python/docs/api-reference.md)
- [不可信的外部消息（Untrusted external messages）](https://github.com/openai/codex/blob/main/sdk/python/docs/api-reference.md#externalmessage)
- [常见问题（FAQ）](https://github.com/openai/codex/blob/main/sdk/python/docs/faq.md)
- [示例](https://github.com/openai/codex/blob/main/sdk/python/examples/README.md)

此软件包采用
[仓库的 Apache License 2.0 许可证](https://github.com/openai/codex/blob/main/LICENSE)。