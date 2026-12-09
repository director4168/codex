<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 本地文档 MCP 配置与诊断

仅当用户明确要求在受支持的**本地 Codex 客户端（local Codex client）**中配置官方 OpenAI 文档 MCP 服务器（MCP server）或排查其问题时，才使用此流程。在普通文档请求中，缺少文档工具并不意味着用户请求进行配置：应使用根技能（root skill）的官方域名网页回退方案（web fallback）回答，不要进行安装、沙箱权限提升（sandbox escalation）、配置更改或重启。

## 验证受支持的本地配置

1. 如果搜索和获取工具可调用，请使用它们搜索并获取最新的官方 Codex MCP 配置文档。否则，直接搜索并获取相关的官方 OpenAI 文档。
2. 确认文档中记载的端点（endpoint）为 `https://developers.openai.com/mcp`，并在推荐受支持的命令或配置之前，对照最新文档进行验证。
3. 如果最新文档支持，本地 Codex 命令行界面（CLI）的配置方式如下：

   ```sh
   codex mcp add openaiDeveloperDocs --url https://developers.openai.com/mcp
   ```

   文档中记载的等效配置如下：

   ```toml
   [mcp_servers.openaiDeveloperDocs]
   url = "https://developers.openai.com/mcp"
   ```

4. 检查受支持的本地客户端中的 MCP 列表或配置、其启用状态、相关工作区（workspace）/管理员策略，以及文档中记载的任何身份验证（authentication）要求。根据实际命令结果、配置，或可调用的文档工具的搜索/获取结果来验证是否成功；切勿在没有证据的情况下声称已完成安装或可以访问。
5. 仅当最新官方文档或观察到的客户端行为要求时，才建议重启本地客户端或新建本地会话（session）。明确指出需要刷新的是哪个本地客户端。

技能依赖声明、已配置的服务器或本地客户端配置，都无法让工具在已经运行的会话中变为可调用状态。尤其是，编辑托管容器（hosted container）的本地配置，无法将工具安装到宿主系统或模型当前的工具清单中。切勿声称某个本地命令已将服务器安装到当前托管会话中。

只有在用户明确授权相应更改时，才执行本地安装或配置更改。切勿仅为了回答普通文档问题而请求沙箱权限提升、编辑托管环境配置、安装依赖项，或要求用户重启托管会话。