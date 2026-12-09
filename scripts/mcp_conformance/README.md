<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# MCP 客户端一致性（client conformance）

此目录使用官方模型上下文协议（Model Context Protocol）客户端一致性测试套件，测试实际的 Codex 可执行文件。测试覆盖随产品发布的旧版、中间版本 `2025-11-25` 和现代版本 `2026-07-28` 协议、本地主机（localhost）HTTP、标准输入/输出（stdio）、OAuth，以及额外的传输与安全回归测试夹具（regression fixtures）。

官方上游测试套件固定为
`modelcontextprotocol/conformance@49103de6ed70804e940637bf3e9e29e4a3f54e64`。
请使用仓库 `.nvmrc` 中指定的 Node.js 版本，以及 Python 3.10 或更高版本。

## 运行一致性门禁（conformance gate）

首先安装锁定的工作区（workspace）依赖并构建 Codex：

```bash
pnpm install --frozen-lockfile
cargo build --locked --manifest-path codex-rs/Cargo.toml -p codex-cli --bin codex
```

在已发布版本的 Codex 仓库检出目录中运行：

```bash
python3 scripts/mcp_conformance/run_codex_compliance.py \
  codex-rs/target/debug/codex \
  --conformance-cli node_modules/@modelcontextprotocol/conformance/dist/index.js \
  --baseline-report scripts/mcp_conformance/regression-baseline-v1.json \
  --report /tmp/codex-mcp-conformance.json
```

作为位置参数传入的可执行文件路径也可以指向已构建的 Codex 二进制文件。
`--conformance-cli` 用于选择通过锁文件（lockfile）安装的、版本精确确定的上游 JavaScript 运行器（runner），而不是在测试期间下载不断变化的版本。

## 基线（baseline）的含义

`regression-baseline-v1.json` 是一份经过审查的精简快照，记录了上游修订版本、必需的协议版本、HTTP 和标准输入/输出传输方式、已启用的现代功能、OAuth 覆盖范围，以及各个通过和失败的检查项标识。

仅当满足以下条件时，门禁才会成功退出：

- 上游测试套件和现代功能与已提交的基线一致。
- 实际测试了随产品发布的旧版、中间版本和现代版本协议。
- 实际运行了必需的 HTTP、标准输入/输出和身份验证场景。
- 之前通过的每个检查项仍然通过。
- 没有新增的失败检查项。

现有的已知失败项仍会显示在完整的 JSON 报告中。具体而言，`success` 表示是否完全符合上游一致性要求，而 `regressionGate.success` 表示是否通过“无新增回归”的合并门禁；门禁不会将现有失败项重新标记为通过。

从经过审查的完整报告中创建精简基线，无需再次访问上游测试套件：

```bash
python3 scripts/mcp_conformance/run_codex_compliance.py \
  /absolute/path/to/codex \
  --baseline-report /absolute/path/to/full-conformance-report.json \
  --extract-baseline /tmp/mcp-conformance-regression-baseline-v1.json
```

也可以在一次完整的一致性测试运行中添加 `--write-baseline /tmp/mcp-conformance-regression-baseline-v1.json`。
请审查每一处基线变更；不要通过重新生成基线来掩盖回归问题。

## 运行生产审查器（production reviewer）回归门禁

独立的审查器门禁会在随产品发布、旧版和现代版本这三种协议模式下，测试真实的 Codex app-server。它覆盖标准输入/输出和本地主机 HTTP、精确整数工具与信息征询（elicitation）模式（schema）、有界多轮请求、格式错误的发现响应 ID、重复的分页游标、服务器发送事件（SSE）分帧与保活，以及目录边界。在已发布版本的 Codex 仓库检出目录中运行：

```bash
python3 scripts/mcp_conformance/review_regressions.py \
  /absolute/path/to/codex \
  --mode all \
  --baseline-report scripts/mcp_conformance/review-regression-baseline-v1.json \
  --report /tmp/codex-mcp-review-regressions.json
```

一份基于 main 分支生成的完整基线会记录全部 186 个真实检查项的标识，以及全部 21 个必需用例。现有失败项仍会在完整报告中明确显示；`regressionGate.success: true` 表示没有新增失败或缺失的检查项。改进项记录在 `fixedChecks` 下。门禁绝不会将现有失败项归类为通过的检查项。

从经过审查的完整生产报告中提取精简且具有确定性的审查器基线，无需重新运行客户端：

```bash
python3 scripts/mcp_conformance/review_regressions.py \
  /absolute/path/to/codex \
  --baseline-report /absolute/path/to/full-review-regressions.json \
  --extract-baseline /tmp/review-regression-baseline-v1.json
```

请审查每一次基线更新。不要通过重新生成基线来隐藏回归问题。

## 运行测试夹具自测

```bash
env PYTEST_DISABLE_PLUGIN_AUTOLOAD=1 \
  python3 -m pytest -q scripts/mcp_conformance
```

## 运行必需的 SDK 集成测试

现有的必需软件开发工具包（SDK）工作流会运行完整的 Python 测试夹具自测。
其 TypeScript 作业会构建实际的 Codex 可执行文件，设置 `CODEX_EXEC_PATH`，安装固定版本的上游一致性测试运行器，并运行官方带身份验证的一致性测试套件和独立的生产审查器回归矩阵。
这两个门禁都不能跳过。要在本地复现这项专项集成测试，请运行：

```bash
CODEX_EXEC_PATH=/absolute/path/to/codex \
  pnpm --filter @openai/codex-sdk test -- \
  --runInBand tests/mcpConformance.test.ts
```