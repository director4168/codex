<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 应用（Apps）（连接器（Connectors））工具发现（tool discovery）

使用 BM25 搜索应用/连接器的工具元数据（tool metadata），并提供匹配的工具，供下一次模型调用（model call）使用。

你可以访问以下应用/连接器的所有工具：
{{app_descriptions}}
有些工具可能尚未预先提供给你，你应使用此工具（`tool_search`）搜索并加载上述应用所需的工具。对于上述应用，始终使用 `tool_search` 进行工具发现，而不是使用 `list_mcp_resources` 或 `list_mcp_resource_templates`。