// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! A compact footer advertises primary actions; help lists the configured task shortcuts.

use super::*;
use crate::key_hint;
use crate::shortcut_help::Group;
use crate::shortcut_help::Shortcut;

impl AgentsOverviewView {
    fn center_list_hint(&self, action: ListAction) -> Option<ShortcutHint> {
        self.keymap.primary_hint(action).filter(|hint| {
            !matches!(hint, ShortcutHint::Single(binding) if [
                &self.agents_keymap.next_group,
                &self.agents_keymap.previous_group,
                &self.agents_keymap.resume,
                &self.agents_keymap.search,
                &self.agents_keymap.new_task,
                &self.agents_keymap.new_worktree,
                &self.agents_keymap.fork,
                &self.agents_keymap.rename,
                &self.agents_keymap.stop,
                &self.agents_keymap.archive,
                &self.agents_keymap.delete,
                &self.agents_keymap.hide,
                &self.agents_keymap.toggle_pin,
                &self.agents_keymap.toggle_grouping,
            ].into_iter().any(|bindings| bindings.contains(binding)))
        })
    }

    pub(super) fn center_filter_hint(&self) -> String {
        [key_hint::plain(KeyCode::Tab), key_hint::shift(KeyCode::Tab)]
            .into_iter()
            .filter(|hint| {
                let (code, modifiers) = hint.parts();
                !self
                    .center_shortcut_keys
                    .is_pressed(KeyEvent::new(code, modifiers))
            })
            .map(|hint| hint.display_label())
            .collect::<Vec<_>>()
            .join("/")
    }

    pub(super) fn center_help_lines(&self, width: u16) -> Vec<Line<'static>> {
        let mut navigate = Group {
            title: "导航",
            entries: Vec::new(),
        };
        for (action, label) in [
            (ListAction::MoveUp, "向上"),
            (ListAction::MoveDown, "向下"),
            (ListAction::Accept, "打开"),
            (ListAction::PageUp, "上一页"),
            (ListAction::PageDown, "下一页"),
        ] {
            navigate.push(self.center_list_hint(action), label);
        }
        for (action, bindings, list_action, label) in [
            (
                "next_group",
                &self.agents_keymap.next_group,
                ListAction::MoveDown,
                "下一组",
            ),
            (
                "previous_group",
                &self.agents_keymap.previous_group,
                ListAction::MoveUp,
                "上一组",
            ),
        ] {
            let primary = self.agents_keymap.primary_hint(action, bindings);
            let hint = match (self.center_list_hint(list_action), primary) {
                (Some(ShortcutHint::Single(row)), Some(ShortcutHint::Single(group)))
                    if matches!(
                        group.parts(),
                        (
                            KeyCode::Up | KeyCode::Down | KeyCode::Char('j' | 'k'),
                            KeyModifiers::SHIFT
                        )
                    ) && row.parts().1.is_empty() =>
                {
                    let shifted = key_hint::shift(row.parts().0);
                    bindings
                        .contains(&shifted)
                        .then_some(shifted.into())
                        .or(primary)
                }
                _ => primary,
            };
            navigate.push(hint, label);
        }
        navigate
            .entries
            .push(Shortcut::new(key_hint::ctrl(KeyCode::Char('c')), "退出"));
        let mut tasks = Group {
            title: "任务",
            entries: Vec::new(),
        };
        for (action, bindings, label) in [
            ("new_task", &self.agents_keymap.new_task, "新建"),
            (
                "new_worktree",
                &self.agents_keymap.new_worktree,
                "新建工作树",
            ),
            ("resume", &self.agents_keymap.resume, "恢复"),
            ("fork", &self.agents_keymap.fork, "创建分支"),
            ("rename", &self.agents_keymap.rename, "重命名"),
            ("stop", &self.agents_keymap.stop, "停止"),
            ("archive", &self.agents_keymap.archive, "归档"),
            ("hide", &self.agents_keymap.hide, "隐藏"),
            ("delete", &self.agents_keymap.delete, "删除"),
            (
                "toggle_pin",
                &self.agents_keymap.toggle_pin,
                "置顶/取消置顶",
            ),
        ] {
            if (action != "new_worktree" || self.worktrees_enabled)
                && (action != "toggle_pin" || self.can_toggle_selected_pin())
            {
                tasks.push(self.agents_keymap.primary_hint(action, bindings), label);
            }
        }
        let mut view = Group {
            title: "视图",
            entries: Vec::new(),
        };
        let filter = self.center_filter_hint();
        if !filter.is_empty() {
            view.entries.push(Shortcut {
                key: filter,
                action: "筛选",
            });
        }
        for (action, bindings, label) in [
            ("search", &self.agents_keymap.search, "搜索"),
            (
                "toggle_grouping",
                &self.agents_keymap.toggle_grouping,
                "分组",
            ),
        ] {
            view.push(self.agents_keymap.primary_hint(action, bindings), label);
        }
        let mut lines = vec!["任务快捷键".bold().into(), Line::default()];
        lines.extend(crate::shortcut_help::group_lines(
            [navigate, tasks, view],
            width,
        ));
        crate::wrapping::word_wrap_lines(lines, usize::from(width.max(/*other*/ 1)))
    }

    pub(super) fn center_footer_hints(&self) -> Vec<(String, String)> {
        let state = self.state();
        let mut hints = Vec::new();
        let help = state.help_top.is_some();
        let hidden = !help && state.selection_offscreen;
        if hidden
            && let Some(hint) = self.center_list_hint(ListAction::Accept)
            && self.editing_allows_hint(&state, hint)
        {
            hints.push((hint.display_label(), "显示选中项".into()));
        }
        if !help
            && !state.editing_metadata()
            && ![KeyModifiers::NONE, KeyModifiers::SHIFT]
                .into_iter()
                .any(|modifiers| {
                    self.center_shortcut_keys
                        .is_pressed(KeyEvent::new(KeyCode::Char('?'), modifiers))
                })
        {
            hints.push(("?".into(), "帮助".into()));
        }
        if state.searching
            && state.rename_target.is_none()
            && state.connection_notice.is_none()
            && self.search_sort_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE))
        {
            hints.push((
                "Tab".into(),
                format!("排序（{}）", state.search_sort.label()),
            ));
        }
        let cancel = if help {
            self.keymap.primary_hint(ListAction::Cancel)
        } else if state.editing_metadata() || self.can_return_to_chat {
            self.center_list_hint(ListAction::Cancel)
        } else {
            None
        };
        if let Some(hint) = cancel.filter(|hint| self.editing_allows_hint(&state, *hint)) {
            hints.push((hint.display_label(), "返回".into()));
        }
        if !state.editing_metadata() && (!help || state.scroll_limit > 0) {
            let navigation = [ListAction::MoveUp, ListAction::MoveDown]
                .into_iter()
                .filter_map(|action| {
                    if help {
                        self.keymap.primary_hint(action)
                    } else {
                        self.center_list_hint(action)
                    }
                })
                .map(ShortcutHint::display_label)
                .collect::<Vec<_>>()
                .join("/");
            if !navigation.is_empty() {
                hints.push((navigation, if help { "滚动" } else { "移动" }.into()));
            }
        }
        if help || hidden {
            return hints;
        }
        if let Some(hint) = self
            .center_list_hint(ListAction::Accept)
            .filter(|hint| self.editing_allows_hint(&state, *hint))
        {
            let action = match self.selected {
                _ if state.rename_target.is_some() => "重命名",
                index if self.rows.get(index).is_some_and(|row| row.archived) => "恢复并打开",
                _ => "打开",
            };
            hints.push((hint.display_label(), action.into()));
        }
        if !state.editing_metadata()
            && let Some(hint) = self
                .agents_keymap
                .primary_hint("new_task", &self.agents_keymap.new_task)
        {
            hints.push((hint.display_label(), "新建".into()));
        }
        hints
    }
}
