// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! Warning identities survive replay and preserve complete transcript details.

use super::*;
use pretty_assertions::assert_eq;

#[test]
fn translated_startup_warning_preserves_server_identity() {
    let original = "`--dangerously-bypass-hook-trust` is enabled. Enabled hooks may run without review for this invocation.";
    let cell = StartupWarningsCell::new(vec![original.to_string()]);
    let entries = cell.warning_entries();
    assert_eq!(entries[0].id, WarningId::Message(original.to_string()));
    assert!(entries[0].details.contains("未经审查便执行"));
    let rendered = cell
        .transcript_lines(100)
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(rendered.contains("已启用"));
    assert!(!rendered.contains("Enabled hooks"));
}

#[test]
fn usage_warnings_render_in_both_transcripts_including_composites() {
    let message = "Only 8% of your 5h limit remains. Run /status for details.";
    let usage = new_visible_warning_event(message.into());
    let diagnostic = new_warning_event(message.into());
    let composite = CompositeHistoryCell::new(vec![
        Box::new(PlainHistoryCell::new(vec!["Earlier output".into()])),
        Box::new(new_warning_event("Hidden diagnostic".into())),
        Box::new(new_visible_warning_event(message.into())),
    ]);
    assert_eq!(usage.warning_entries(), diagnostic.warning_entries());
    for mode in [HistoryRenderMode::Rich, HistoryRenderMode::Raw] {
        let visible = usage.display_hyperlink_lines_for_mode(/*width*/ 28, mode);
        let expected = match mode {
            HistoryRenderMode::Rich => usage.transcript_hyperlink_lines(/*width*/ 28),
            HistoryRenderMode::Raw => plain_hyperlink_lines(usage.raw_lines()),
        };
        assert_eq!(visible, expected);
        if matches!(mode, HistoryRenderMode::Rich) {
            assert_eq!(usage.compact_hyperlink_lines(/*width*/ 28), visible);
        }
        assert!(
            diagnostic
                .display_hyperlink_lines_for_mode(/*width*/ 28, mode)
                .is_empty()
        );
        assert_eq!(
            composite.display_hyperlink_lines_for_mode(/*width*/ 28, mode),
            [
                vec![
                    HyperlinkLine::from("Earlier output"),
                    HyperlinkLine::from("")
                ],
                visible
            ]
            .concat(),
        );
    }
}

#[test]
fn warning_count_deduplicates_messages_mcp_summaries_and_composites() {
    let cells: Vec<Arc<dyn HistoryCell>> = vec![
        Arc::new(new_warning_event("Repeated warning".into())),
        Arc::new(StartupWarningsCell::new(vec!["Repeated warning".into()])),
        Arc::new(StartupWarningsCell::mcp(
            vec!["MCP alpha failed".into()],
            ["alpha".into()],
            /*failure_reason*/ None,
        )),
        Arc::new(StartupWarningsCell::mcp(
            vec!["MCP startup incomplete".into()],
            ["alpha".into()],
            /*failure_reason*/ None,
        )),
        Arc::new(CompositeHistoryCell::new(vec![Box::new(
            new_warning_event("Another warning".into()),
        )])),
    ];
    assert_eq!(warning_count(&cells), 3);
    assert_eq!(
        warning_entries(&cells),
        vec![
            WarningEntry {
                id: WarningId::Message("Repeated warning".into()),
                source: "警告".into(),
                details: "Repeated warning".into()
            },
            WarningEntry {
                id: WarningId::McpServer("alpha".into()),
                source: "MCP · alpha".into(),
                details: "MCP alpha failed\n\nMCP startup incomplete".into()
            },
            WarningEntry {
                id: WarningId::Message("Another warning".into()),
                source: "警告".into(),
                details: "Another warning".into()
            },
        ]
    );
    let replay = [cells.clone(), cells.clone()].concat();
    assert_eq!(warning_count(&replay), 3);
    assert_eq!(warning_entries(&replay), warning_entries(&cells));
    assert_eq!(warning_count(&[]), 0);
    assert!(
        cells
            .iter()
            .all(|cell| cell.compact_hyperlink_lines(/*width*/ 40).is_empty())
    );
    assert!(cells.iter().all(|cell| {
        cell.display_lines_for_mode(/*width*/ 40, HistoryRenderMode::Raw)
            .is_empty()
    }));
    assert!(cells.iter().all(|cell| !cell.raw_lines().is_empty()));
}

#[test]
fn dynamic_warnings_translate_all_views_and_keep_replay_identity() {
    let messages = [
        (
            "Under-development features enabled: code_mode, example_feature. Under-development features are incomplete and may behave unpredictably. To suppress this warning, set `suppress_unstable_features_warning = true` in /home/用户/my config.toml.",
            "已启用开发中的功能",
            "code_mode, example_feature",
            "/home/用户/my config.toml",
        ),
        (
            "Model metadata for `custom-model` not found. Defaulting to fallback metadata; this can degrade performance and cause issues.",
            "未找到模型",
            "custom-model",
            "备用元数据",
        ),
        (
            "Configured service tier `priority` is not advertised as supported for model `custom-model` and will be omitted from requests.",
            "请求中将省略此档位",
            "priority",
            "custom-model",
        ),
        (
            "Invalid configuration; using defaults.: /home/用户/config.toml: invalid value; provider detail",
            "配置无效",
            "/home/用户/config.toml",
            "invalid value; provider detail",
        ),
    ];
    for (original, translated, value, detail) in messages {
        let startup = StartupWarningsCell::new(vec![original.to_string()]);
        let warning = new_warning_event(original.to_string());
        let visible = new_visible_warning_event(original.to_string());
        for cell in [&startup as &dyn HistoryCell, &warning, &visible] {
            let entries = cell.warning_entries();
            assert_eq!(entries[0].id, WarningId::Message(original.to_string()));
            let raw = cell
                .raw_lines()
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n");
            let rich = cell
                .transcript_lines(500)
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n");
            for rendered in [&entries[0].details, &raw, &rich] {
                for expected in [translated, value, detail] {
                    assert!(
                        rendered.contains(expected),
                        "missing {expected:?}: {rendered}"
                    );
                }
                assert!(!rendered.contains(original));
            }
        }
        let cells: Vec<Arc<dyn HistoryCell>> =
            vec![Arc::new(startup), Arc::new(warning), Arc::new(visible)];
        assert_eq!(warning_count(&cells), 1);
        assert_eq!(warning_entries(&cells).len(), 1);
    }
}

#[test]
fn unknown_warning_and_extended_template_preserve_every_byte() {
    for original in [
        " My provider warning: /home/用户/config.toml\n  quota=17; retry later. ",
        "Model metadata for `custom-model` not found. Defaulting to fallback metadata; this can degrade performance and cause issues. Additional provider warning.",
    ] {
        assert_eq!(crate::zh_cn::warning_text(original), original);
        assert_eq!(
            new_warning_event(original.into()).warning_entries()[0].details,
            original
        );
        assert_eq!(
            StartupWarningsCell::new(vec![original.into()]).warning_entries()[0].details,
            original
        );
    }
}

#[test]
fn translated_deprecation_preserves_identity_and_configuration_keys() {
    let summary = "`[features].shell_zsh_fork` is deprecated and ignored.";
    let details = "The patched zsh backend has been removed. Shell commands now use the standard shell executor. Remove `shell_zsh_fork` from [features] in config.toml or profile configuration files.";
    let cell = new_deprecation_notice(summary.into(), Some(details.into()));
    assert_eq!(
        cell.warning_entries()[0].id,
        WarningId::Message(summary.into())
    );
    let raw = cell
        .raw_lines()
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    let rich = cell
        .transcript_lines(500)
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    for rendered in [raw, rich, cell.warning_entries()[0].details.clone()] {
        assert!(rendered.contains("已弃用并被忽略"));
        assert!(rendered.contains("标准 shell 执行器"));
        assert!(rendered.contains("[features].shell_zsh_fork"));
        assert!(rendered.contains("config.toml"));
        assert!(!rendered.contains("is deprecated"));
    }
}
