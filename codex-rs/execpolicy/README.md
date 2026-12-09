<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-execpolicy

## 概述

- 围绕 `prefix_rule(pattern=[...], decision?, justification?, match?, not_match?)` 和 `host_executable(name=..., paths=[...])` 构建的策略引擎（Policy engine）和命令行界面（CLI）。
- 此版本涵盖 execpolicy 语言的前缀规则（prefix rule）子集，以及宿主可执行文件元数据（host executable metadata）；后续将提供更丰富的语言功能。
- 词元（token）按顺序匹配；任何 `pattern` 元素都可以是一个列表，用于表示备选项。`decision` 默认为 `allow`；有效值为：`allow`、`prompt`、`forbidden`。
- `justification` 是可选的人类可读说明，用于解释规则存在的原因。它可用于任意 `decision`，并可能在不同上下文中显示（例如审批提示或拒绝消息）。使用 `decision = "forbidden"` 时，请在适当情况下在 `justification` 中包含推荐的替代方案（例如，``"使用 `jj` 代替 `git`。"``）。
- `match` / `not_match` 提供在加载时进行验证的调用示例（可将其视为单元测试）；示例可以是词元数组或字符串（字符串使用 `shlex` 拆分为词元）。
- 命令行界面始终输出评估结果的 JSON 序列化表示。

## 策略形式

- 前缀规则使用 Starlark 语法：

```starlark
prefix_rule(
    pattern = ["cmd", ["alt1", "alt2"]], # ordered tokens; list entries denote alternatives
    decision = "prompt",                 # allow | prompt | forbidden; defaults to allow
    justification = "explain why this rule exists",
    match = [["cmd", "alt1"], "cmd alt2"],           # examples that must match this rule
    not_match = [["cmd", "oops"], "cmd alt3"],       # examples that must not match this rule
)
```

- 宿主可执行文件元数据可选择性地限制哪些绝对路径可以
  通过基名（basename）规则进行解析：

```starlark
host_executable(
    name = "git",
    paths = [
        "/opt/homebrew/bin/git",
        "/usr/bin/git",
    ],
)
```

- 匹配语义：
  - execpolicy 始终优先尝试对第一个词元进行精确匹配。
  - 禁用宿主可执行文件解析时，`/usr/bin/git status` 仅匹配第一个词元为 `/usr/bin/git` 的规则。
  - 启用宿主可执行文件解析时，如果没有精确匹配的规则，execpolicy 可以从 `/usr/bin/git` 回退到针对 `git` 的基名规则。
  - `host_executable()` 声明将基名回退限制在其列出的绝对路径内。声明适用于命令的基名和匹配规则中的程序名；如果两者都有声明，则该路径必须出现在两个列表中。
  - 没有适用的声明时，允许基名回退。

## 命令行界面

- 在 Codex CLI 中，运行 `codex execpolicy check` 子命令并指定一个或多个策略文件（例如 `src/default.rules`），以检查命令：

```bash
codex execpolicy check --rules path/to/policy.rules git status
```

- 要为程序的绝对路径启用基名回退，请传入 `--resolve-host-executables`：

```bash
codex execpolicy check \
  --rules path/to/policy.rules \
  --resolve-host-executables \
  /usr/bin/git status
```

- 传入多个 `--rules` 标志可合并规则，并按提供的顺序进行评估；使用 `--pretty` 可输出格式化的 JSON。
- 开发期间，也可以直接运行独立的开发用二进制程序：

```bash
cargo run -p codex-execpolicy -- check --rules path/to/policy.rules git status
```

- 结果示例：
  - 匹配：`{"matchedRules":[{...}],"decision":"allow"}`
  - 无匹配：`{"matchedRules":[]}`

## 响应结构

```json
{
  "matchedRules": [
    {
      "prefixRuleMatch": {
        "matchedPrefix": ["<token>", "..."],
        "decision": "allow|prompt|forbidden",
        "resolvedProgram": "/absolute/path/to/program",
        "justification": "..."
      }
    }
  ],
  "decision": "allow|prompt|forbidden"
}
```

- 没有规则匹配时，`matchedRules` 为空数组，并省略 `decision`。
- `matchedRules` 列出其前缀与命令匹配的每条规则；`matchedPrefix` 是实际匹配到的精确前缀。
- 除非某个可执行文件的绝对路径通过基名回退匹配成功，否则省略 `resolvedProgram`。
- 最终生效的 `decision` 取所有匹配结果中最严格的级别（`forbidden` > `prompt` > `allow`）。

注意：`execpolicy` 命令仍处于预览阶段。API 未来可能发生破坏性变更（breaking changes）。

在 `prefix_rule` 上设置 `canonical_matching=True`，即可对前缀中的每个词元（包括备选项）使用 Unicode 规范无大小写匹配（Unicode canonical caseless matching）。例如，`["bash", "run"]` 可匹配 `bAſh RUN`，而包含 `café` 的规则也可匹配后接组合尖音符的 `CAFE`。这种方式直接比较提供的词元，不会在文件系统中解析可执行文件。默认情况下，前缀规则严格区分大小写。