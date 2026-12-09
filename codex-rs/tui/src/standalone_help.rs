// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! Chinese help for the standalone TUI without changing shared CLI definitions.
use std::ffi::OsString;

use clap::Arg;
use clap::ArgAction;
use clap::Command;

pub(super) fn normalize_args(args: impl IntoIterator<Item = OsString>) -> Vec<OsString> {
    let mut positional = false;
    args.into_iter()
        .enumerate()
        .map(|(index, arg)| {
            if index > 0 && arg == "--" {
                positional = true;
            }
            if index > 0 && !positional && arg == "-help" {
                OsString::from("--help")
            } else {
                arg
            }
        })
        .collect()
}

pub(super) fn localize(mut command: Command) -> Command {
    command = command
        .about("Codex 简体中文终端编程助手")
        .long_about("Codex 简体中文终端编程助手。进入项目目录后启动，按界面提示登录并开始工作。")
        .help_template("{about-with-newline}\n用法：{name} [选项] [提示词]\n\n{all-args}{after-help}")
        .after_help("独立程序建议使用 --no-daemon 启动。使用 -h 查看简要帮助，--help 或 -help 查看完整帮助。")
        .disable_help_flag(true)
        .disable_version_flag(true);
    let entries = [
        (
            "raw_overrides",
            "覆盖旧版配置键（已弃用）。优先使用专用参数或 config.toml；嵌套键用点分隔，值按 TOML 解析，解析失败时作为原始字符串。",
        ),
        ("prompt", "开始会话时发送的提示词（可选）。"),
        (
            "strict_config",
            "config.toml 含有当前 Codex 版本无法识别的字段时报告错误。",
        ),
        ("cloud", "在 Codex Cloud 中打开会话。"),
        (
            "cloud_env",
            "通过 --cloud 启动会话时使用指定的已保存云端环境。",
        ),
        ("images", "附加到首次提示词的图片，可指定多个文件。"),
        ("model", "指定智能体使用的模型。"),
        ("oss", "使用本地开源模型提供商。"),
        (
            "oss_provider",
            "指定本地提供商：lmstudio 或 ollama。与 --oss 一起使用但未指定提供商时，使用配置默认值或显示选择界面。",
        ),
        (
            "config_profile_v2",
            "在基础用户配置上叠加 $CODEX_HOME/<name>.config.toml。",
        ),
        (
            "sandbox_mode",
            "执行模型生成的 shell 命令时使用的沙箱策略：read-only（只读）、workspace-write（允许写入工作区）、danger-full-access（完全访问）。",
        ),
        (
            "auto_review",
            "使用 workspace-write 沙箱并自动审查审批请求，仅应用于初始会话。",
        ),
        (
            "dangerously_bypass_approvals_and_sandbox",
            "跳过所有确认并在沙箱外执行命令。极其危险，仅适用于已有外部沙箱隔离的环境。",
        ),
        (
            "bypass_hook_trust",
            "本次运行无需持久化信任即可执行已启用的钩子。危险，仅适用于已审核钩子来源的自动化环境。",
        ),
        ("cwd", "指定工作区根目录。"),
        ("worktree", "在新的受管理 Git 工作树中运行会话。"),
        ("add_dir", "除主工作区之外，额外允许写入的目录。"),
        (
            "approval_policy",
            "指定何时请求人工审批：on-request（由模型决定）、never（不请求审批，执行失败直接返回模型）。",
        ),
        (
            "web_search",
            "启用实时网页搜索，使模型可使用 Responses 的 web_search 工具，无需逐次审批。",
        ),
        (
            "no_alt_screen",
            "禁用备用屏幕，以内联模式运行并保留终端滚动历史。",
        ),
        (
            "no_daemon",
            "直接运行，不使用共享后台服务，即使服务已经运行。",
        ),
    ];
    // Only modify arguments present on this entry point; shared protocol values stay intact.
    let ids: Vec<String> = command
        .get_arguments()
        .map(|arg| arg.get_id().to_string())
        .collect();
    for (id, help) in entries {
        if ids.iter().any(|existing| existing == id) {
            command = command.mut_arg(id, |arg| {
                arg.help(help)
                    .long_help(help)
                    .hide_possible_values(matches!(id, "sandbox_mode" | "approval_policy"))
                    .help_heading(if id == "prompt" { "参数" } else { "选项" })
            });
        }
    }
    command
        .arg(
            Arg::new("help")
                .short('h')
                .long("help")
                .action(ArgAction::Help)
                .help("显示帮助")
                .help_heading("选项"),
        )
        .arg(
            Arg::new("version")
                .short('V')
                .long("version")
                .action(ArgAction::Version)
                .help("显示版本")
                .help_heading("选项"),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;
    use clap::FromArgMatches;

    #[test]
    fn help_is_chinese_and_does_not_leak_shared_docs() {
        let mut cmd = localize(crate::TopCli::command());
        cmd.clone().debug_assert();
        for help in [
            cmd.render_help().to_string(),
            cmd.render_long_help().to_string(),
        ] {
            assert!(help.contains("用法："));
            assert!(help.contains("指定智能体使用的模型"));
            assert!(!help.contains("Possible values"));
            assert!(!help.contains("CLI option that captures"));
            assert!(!help.contains("Open the session"));
            assert!(!help.contains("Print help"));
        }
    }

    #[test]
    fn localized_cli_preserves_typed_values_and_conflicts() {
        let args = localize(crate::TopCli::command())
            .try_get_matches_from([
                "codex",
                "--no-daemon",
                "-a",
                "never",
                "-s",
                "read-only",
                "-m",
                "custom-model",
                "中文提示",
            ])
            .unwrap();
        let cli = crate::TopCli::from_arg_matches(&args).unwrap();
        assert!(cli.inner.no_daemon);
        assert_eq!(cli.inner.model.as_deref(), Some("custom-model"));
        assert_eq!(cli.inner.prompt.as_deref(), Some("中文提示"));
        assert!(matches!(
            cli.inner.approval_policy,
            Some(codex_utils_cli::ApprovalModeCliArg::Never)
        ));
        assert!(
            localize(crate::TopCli::command())
                .try_get_matches_from(["codex", "-a", "never", "--approve-for-me"])
                .is_err()
        );
    }

    #[test]
    fn single_dash_help_alias_respects_positional_separator() {
        let args = normalize_args(["codex", "-help"].map(OsString::from));
        assert_eq!(
            localize(crate::TopCli::command())
                .try_get_matches_from(args)
                .unwrap_err()
                .kind(),
            clap::error::ErrorKind::DisplayHelp
        );
        assert_eq!(
            normalize_args(["codex", "--", "-help"].map(OsString::from)),
            ["codex", "--", "-help"].map(OsString::from)
        );
    }
}
