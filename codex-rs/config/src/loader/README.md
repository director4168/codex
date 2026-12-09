<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# `codex-config` 加载器（loader）

本模块是**加载和描述 Codex 配置层（configuration layers）**（用户配置、命令行界面（CLI）/会话覆盖项（overrides）、云端托管配置、托管配置以及移动设备管理（MDM）托管的偏好设置）的权威入口，并用于生成：

- **合并后的有效** TOML 配置。
- **逐键来源（per-key origins）**元数据（metadata）（对于给定的键，哪个层“胜出”）。
- **逐层版本（per-layer versions）**（稳定指纹（fingerprints）），用于乐观并发（optimistic concurrency）/冲突检测（conflict detection）。

## 公共接口（Public surface）

从 `codex_config::loader` 导出：

- `load_config_layers_state(fs, codex_home, cwd_opt, cli_overrides, options, thread_config_loader) -> ConfigLayerStack`
- `ConfigLayerStack`
  - `effective_config() -> toml::Value`
  - `origins() -> HashMap<String, ConfigLayerMetadata>`
  - `layers_high_to_low() -> impl Iterator<Item = &ConfigLayerEntry>`
  - `with_user_config(user_config) -> ConfigLayerStack`
- `ConfigLayerEntry`（单个层的 `{name, config, version, disabled_reason}`；`name` 携带来源元数据）
- `ConfigLoadOptions`（面向用户的加载行为，例如严格配置验证）
- `LoaderOverrides`（用于托管配置来源的测试/覆盖钩子（hooks））
- `merge_toml_values(base, overlay)`（供其他位置使用的公共辅助函数）

## 分层模型（Layering model）

优先级规则为**上层覆盖下层**：

1. `LegacyManagedConfigTomlFromMdm`（由移动设备管理下发的 `managed_config.toml`，目前正逐步淘汰）
2. `LegacyManagedConfigTomlFromFile`（`managed_config.toml`，目前正逐步淘汰）
3. `SessionFlags`（命令行覆盖项，以点分路径（dotted-path）TOML 写入的形式应用）
4. `Project` 配置（`.codex/config.toml`）
5. `User` 配置档（profile）配置（如果存在）
6. `User` 配置（`config.toml`）
7. `EnterpriseManaged` 云端托管配置包层
8. `System` 配置（`/etc/codex/config.toml` 或 Windows 系统配置路径）

`ConfigLayerStack` 在内部以相反顺序存储各层：优先级最低的在前，
优先级最高的在后，因此在折叠合并（fold）时，后面的层会覆盖前面的层。
由 `thread_config_loader` 提供的线程配置条目，会根据其转换后的
`ConfigLayerSource` 优先级插入。

项目根目录发现和项目信任判定使用适用的非项目层，
其中包括按正常优先级参与的旧版托管文件配置和移动设备管理配置。
在最终的层栈中，托管层仍位于项目层和会话层之上。
执行器本地读取使用其自身的系统、基础用户和旧版托管来源；
不包含云端配置、选定的配置档或会话标志（session flags）。

带有 `disabled_reason` 的层仍会提供给用户界面（UI），但在
计算有效配置和来源元数据时会被忽略。这正是
`ConfigLayerStack::effective_config()` 所实现的行为。

## 典型用法

大多数调用方需要有效配置及其元数据：

```rust
use codex_config::LoaderOverrides;
use codex_config::NoopThreadConfigLoader;
use codex_config::loader::load_config_layers_state;
use codex_exec_server::LOCAL_FS;
use codex_utils_absolute_path::AbsolutePathBuf;
use toml::Value as TomlValue;

let cli_overrides: Vec<(String, TomlValue)> = Vec::new();
let cwd = AbsolutePathBuf::current_dir()?;
let layers = load_config_layers_state(
    LOCAL_FS.as_ref(),
    &codex_home,
    Some(cwd),
    &cli_overrides,
    LoaderOverrides::default(),
    &NoopThreadConfigLoader,
).await?;

let effective = layers.effective_config();
let origins = layers.origins();
let layers_for_ui = layers.layers_high_to_low().collect::<Vec<_>>();
```

## 内部结构

实现按职责拆分：

- `state.rs`：公共类型（`ConfigLayerEntry`、`ConfigLayerStack`）以及合并/来源查询的便捷方法。
- `layer_io.rs`：读取 `config.toml`、托管配置和托管偏好设置输入。
- `project_discovery.rs`：用于项目根目录发现和信任判定的共享托管配置组合逻辑。
- `overrides.rs`：命令行点分路径覆盖项 → TOML“会话标志”层。
- `merge.rs`：递归 TOML 合并。
- `fingerprint.rs`：稳定的逐层哈希（hashing）和逐键来源遍历。
- `macos.rs`：托管偏好设置集成（仅限 macOS）。