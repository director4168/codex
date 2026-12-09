<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# Codex 软件开发工具包（SDK）

将 Codex 智能体（agent）嵌入你的工作流和应用中。

TypeScript 软件开发工具包封装了 `@openai/codex` 中的 `codex` 命令行接口（CLI）。它会启动命令行接口进程，并通过 stdin/stdout 交换 JSONL 事件。

## 安装

```bash
npm install @openai/codex-sdk
```

需要 Node.js 18+。

## 快速入门

```typescript
import { Codex } from "@openai/codex-sdk";

const codex = new Codex();
const thread = codex.startThread();
const turn = await thread.run("Diagnose the test failure and propose a fix");

console.log(turn.finalResponse);
console.log(turn.items);
```

在同一个 `Thread` 实例上反复调用 `run()`，即可继续该对话。

```typescript
const nextTurn = await thread.run("Implement the fix");
```

### 流式响应（Streaming responses）

`run()` 会缓冲事件，直到当前轮次（turn）结束。若要响应中间进度——工具调用、流式响应和文件变更通知——请改用 `runStreamed()`，它会返回一个生成结构化事件的异步生成器（async generator）。

```typescript
const { events } = await thread.runStreamed("Diagnose the test failure and propose a fix");

for await (const event of events) {
  switch (event.type) {
    case "item.completed":
      console.log("item", event.item);
      break;
    case "turn.completed":
      console.log("usage", event.usage);
      break;
  }
}
```

### 结构化输出（Structured output）

Codex 智能体可以生成符合指定模式（schema）的 JSON 响应。你可以在每个轮次中以普通 JSON 对象的形式提供模式。

```typescript
const schema = {
  type: "object",
  properties: {
    summary: { type: "string" },
    status: { type: "string", enum: ["ok", "action_required"] },
  },
  required: ["summary", "status"],
  additionalProperties: false,
} as const;

const turn = await thread.run("Summarize repository status", { outputSchema: schema });
console.log(turn.finalResponse);
```

你也可以使用 [`zod-to-json-schema`](https://www.npmjs.com/package/zod-to-json-schema) 包，并将 `target` 设置为 `"openAi"`，从 [Zod 模式](https://github.com/colinhacks/zod) 创建 JSON 模式。

```typescript
const schema = z.object({
  summary: z.string(),
  status: z.enum(["ok", "action_required"]),
});

const turn = await thread.run("Summarize repository status", {
  outputSchema: zodToJsonSchema(schema, { target: "openAi" }),
});
console.log(turn.finalResponse);
```

### 附加图像

当你需要在文本之外附加图像时，请提供结构化输入条目。文本条目会拼接成最终的提示词（prompt），而图像条目则通过 `--image` 传递给 Codex 命令行接口。

```typescript
const turn = await thread.run([
  { type: "text", text: "Describe these screenshots" },
  { type: "local_image", path: "./ui.png" },
  { type: "local_image", path: "./diagram.jpg" },
]);
```

### 恢复现有会话线程（thread）

会话线程会持久化存储在 `~/.codex/sessions` 中。如果你丢失了内存中的 `Thread` 对象，可以使用 `resumeThread()` 重建它并继续。

```typescript
const savedThreadId = process.env.CODEX_THREAD_ID!;
const thread = codex.resumeThread(savedThreadId);
await thread.run("Implement the fix");
```

### 工作目录控制

Codex 默认在当前工作目录中运行。为避免不可恢复的错误，Codex 要求工作目录是一个 Git 仓库。你可以在创建会话线程时传入 `skipGitRepoCheck` 选项，以跳过 Git 仓库检查。

```typescript
const thread = codex.startThread({
  workingDirectory: "/path/to/project",
  skipGitRepoCheck: true,
});
```

### 控制 Codex 命令行接口环境

默认情况下，Codex 命令行接口会继承 Node.js 进程的环境。在实例化 `Codex` 客户端时提供可选的 `env` 参数，
即可完全控制命令行接口接收哪些变量——这对于 Electron 应用等沙箱化宿主环境很有用。

```typescript
const codex = new Codex({
  env: {
    PATH: "/usr/local/bin",
  },
});
```

软件开发工具包仍会在你提供的环境基础上注入其必需的变量（例如 `CODEX_API_KEY`）。如果你设置了
`baseUrl`，软件开发工具包会将其作为 `--config openai_base_url=...` 覆盖项传入。

### 传递 `--config` 覆盖项

使用 `config` 选项可提供额外的 Codex 命令行接口配置覆盖项。软件开发工具包接受一个 JSON 对象，将其展平为
点分路径（dotted paths），并将值序列化为 TOML 字面量（literals），然后通过多个 `--config key=value` 标志传入。

```typescript
const codex = new Codex({
  config: {
    show_raw_agent_reasoning: true,
    sandbox_workspace_write: { network_access: true },
  },
});
```

对于无法用点分路径表示的配置键，请通过 `configOverrides` 传递原始 TOML 覆盖项。每个条目
都会作为单独的 `--config` 参数原样转发，而不会修改 `CODEX_HOME`：

```typescript
const codex = new Codex({
  config: { default_permissions: "audit" },
  configOverrides: ['permissions.audit.filesystem={":root"="read","/path/to/project/.env"="deny"}'],
});
```

原始覆盖项在结构化 `config` 覆盖项之后应用，并且优先于后者。由软件开发工具包管理的设置（例如
`baseUrl`）以及会话线程专属选项会在随后应用，且具有更高优先级。

## 开发软件开发工具包

在 `sdk/typescript` 目录下运行 `pnpm typecheck`，即可检查源代码、测试和示例，
而无需构建软件开发工具包。该命令使用 `tsrs`，即 TypeScript 7.1 的 Rust 移植版本。
`pnpm build` 使用 Microsoft 的原生 TypeScript 7.1 编译器来检查并生成
打包后的声明文件。`pnpm lint` 运行 Oxlint。若要运行示例，请先构建
软件开发工具包，并使用仓库的 Node.js 24 运行时。

`pnpm test` 会在启动 Jest 之前执行一次类型检查，因此每个工作进程（worker）只需转译
它加载的文件。若要持续进行类型检查，请在运行 `pnpm test:watch` 的同时
运行 `pnpm typecheck --watch`。