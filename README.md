# Codex CLI汉化版

汉化：director_Carter（director4168@163.com）。这是第三方修改版
Codex是OpenAI推出的本地编程智能体，可在终端中协助理解和修改代码
上游项目：https://github.com/openai/codex 。许可为Apache-2.0，第三方组件
各自的许可继续适用；详见 LICENSE、NOTICE 和 [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)

---

## 通用说明

- 要求：glibc 2.39+、OpenSSL 3、libgcc 以及支持中文的UTF-8终端
- 不是Android/Termux、macOS或Windows原生程序
- 配置沿用 `CODEX_HOME`，需要隔离配置时可指定新的目录
- 安装到其他工作区时，可保留整个解压目录，通过程序的绝对路径启动
- 再分发请保留完整许可文件，推荐直接分发此完整tar.lz4包