// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! Destination and filename prompts for on-demand transcript exports.

use super::*;
use crate::app_event::TranscriptExportDestination;
use crate::bottom_pane::popup_consts::picker_hint_line_for_keymap;

impl ChatWidget {
    pub(super) fn show_transcript_export_popup(&mut self) {
        self.show_selection_view(SelectionViewParams {
            header: Box::new(
                Paragraph::new(vec![
                    Line::from("导出对话".bold()),
                    Line::from("将完整对话保存为 Markdown".dim()),
                ])
                .wrap(Wrap { trim: false }),
            ),
            footer_hint: Some(picker_hint_line_for_keymap(&self.bottom_pane.list_keymap())),
            items: vec![
                SelectionItem {
                    name: "复制到剪贴板".to_string(),
                    description: Some("复制完整的 Markdown 对话记录".to_string()),
                    is_disabled: cfg!(target_os = "android"),
                    actions: vec![Box::new(|tx| {
                        tx.send(AppEvent::ExportTranscript {
                            destination: TranscriptExportDestination::Clipboard,
                        });
                    })],
                    dismiss_on_select: true,
                    ..Default::default()
                },
                SelectionItem {
                    name: "保存到文件".to_string(),
                    description: Some("选择 Markdown 文件名".to_string()),
                    actions: vec![Box::new(|tx| {
                        tx.send(AppEvent::OpenTranscriptExportFilePrompt {
                            alternative_to: None,
                        });
                    })],
                    dismiss_on_select: true,
                    ..Default::default()
                },
            ],
            ..SelectionViewParams::picker()
        });
        self.defer_input_until_settings_applied();
        self.request_redraw();
    }

    pub(crate) fn show_transcript_export_conflict(&mut self, conflict: crate::app::ExportConflict) {
        let alternative_to = conflict.path.clone();
        self.show_selection_view(SelectionViewParams {
            title: Some("文件已存在".to_string()),
            subtitle: Some(conflict.path.display().to_string()),
            footer_hint: Some(picker_hint_line_for_keymap(&self.bottom_pane.list_keymap())),
            items: vec![
                SelectionItem {
                    name: "选择其他名称".to_string(),
                    actions: vec![Box::new(move |tx| {
                        tx.send(AppEvent::OpenTranscriptExportFilePrompt {
                            alternative_to: Some(alternative_to.clone()),
                        });
                    })],
                    dismiss_on_select: true,
                    ..Default::default()
                },
                SelectionItem {
                    name: "替换".to_string(),
                    is_disabled: !conflict.can_replace(),
                    actions: vec![Box::new(move |tx| {
                        tx.send(AppEvent::ExportTranscript {
                            destination: TranscriptExportDestination::ReplaceFile(conflict.clone()),
                        });
                    })],
                    dismiss_on_select: true,
                    ..Default::default()
                },
                SelectionItem {
                    name: "取消".to_string(),
                    dismiss_on_select: true,
                    ..Default::default()
                },
            ],
            ..SelectionViewParams::picker()
        });
        self.request_redraw();
    }

    pub(crate) fn show_transcript_export_file_prompt(&mut self) {
        let filename = self.thread_id().map_or_else(
            || "codex-session.md".to_string(),
            |thread_id| format!("codex-session-{thread_id}.md"),
        );
        self.prompt_for_export_filename(filename);
    }

    pub(crate) fn show_transcript_checkpoint_prompt(&mut self, path: &Path) {
        let stem = path.file_stem().unwrap_or_default();
        let mut suffix = 2;
        let filename = loop {
            let mut name = stem.to_os_string();
            name.push(format!("-{suffix}"));
            if let Some(extension) = path.extension() {
                name.push(".");
                name.push(extension);
            }
            let candidate = path.with_file_name(name);
            if candidate.symlink_metadata().is_err() {
                break candidate.to_string_lossy().into_owned();
            }
            suffix += 1;
        };
        self.prompt_for_export_filename(filename);
    }

    fn prompt_for_export_filename(&mut self, filename: String) {
        let tx = self.app_event_tx.clone();
        let view = CustomPromptView::new(
            "保存对话".to_string(),
            "输入文件名，然后按 Enter".to_string(),
            filename,
            /*context_label*/ None,
            Box::new(move |filename| {
                tx.send(AppEvent::ExportTranscript {
                    destination: TranscriptExportDestination::File(PathBuf::from(filename)),
                });
            }),
        );
        self.bottom_pane.show_text_prompt(view);
        self.request_redraw();
    }
}
