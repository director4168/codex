// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! Catalog and accessors for keymap actions shown by `/keymap`.
//!
//! The catalog declaration generates both the UI-facing descriptors and the
//! matching root-config accessors. Each entry ties together the config path,
//! user-facing context label, stable action name, short description, and
//! optional feature gate used by the picker and action menu.
//!
//! Runtime lookups reuse the inventory owned by [`crate::keymap`]. A catalog
//! action must remain both writable in `TuiKeymap` and readable from the shared
//! runtime inventory.

use std::collections::BTreeSet;

use codex_config::types::KeybindingsSpec;
use codex_config::types::TuiKeymap;
use crossterm::event::KeyEvent;

use crate::keymap::RuntimeKeymap;
use crate::keymap::bindings_for_action;

#[derive(Clone, Copy, Debug)]
pub(super) struct KeymapActionDescriptor {
    /// Config context segment, such as `composer` in `tui.keymap.composer.submit`.
    pub(super) context: &'static str,
    /// Human-readable group label shown in the picker.
    pub(super) context_label: &'static str,
    /// Config action segment, such as `submit` in `tui.keymap.composer.submit`.
    pub(super) action: &'static str,
    /// Short user-facing explanation of what the action does.
    pub(super) description: &'static str,
    /// Feature required before the action appears in `/keymap`.
    required_feature: Option<KeymapActionFeature>,
}

#[derive(Clone, Copy, Debug)]
enum KeymapActionFeature {
    FastMode,
    MultiBackend,
    Workspace,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct KeymapActionFilter {
    pub(crate) fast_mode_enabled: bool,
    pub(crate) multi_backend_enabled: bool,
    pub(crate) workspace_enabled: bool,
}

impl KeymapActionDescriptor {
    pub(super) fn is_visible(self, filter: KeymapActionFilter) -> bool {
        match self.required_feature {
            None => true,
            Some(KeymapActionFeature::FastMode) => filter.fast_mode_enabled,
            Some(KeymapActionFeature::MultiBackend) => filter.multi_backend_enabled,
            Some(KeymapActionFeature::Workspace) => filter.workspace_enabled,
        }
    }
}

macro_rules! required_feature {
    () => {
        None
    };
    ($feature:ident) => {
        Some(KeymapActionFeature::$feature)
    };
}

macro_rules! define_keymap_actions {
    (
        $(
            $context:ident $context_label:literal {
                $(
                    $action:ident $( [$required_feature:ident] )? => $description:literal,
                )*
            }
        )*
    ) => {
        pub(super) const KEYMAP_ACTIONS: &[KeymapActionDescriptor] = &[
            $(
                $(
                    KeymapActionDescriptor {
                        context: stringify!($context),
                        context_label: $context_label,
                        action: stringify!($action),
                        description: $description,
                        required_feature: required_feature!($($required_feature)?),
                    },
                )*
            )*
        ];

        /// Return the mutable root-config binding slot for one catalog action.
        ///
        /// The returned `Option<KeybindingsSpec>` distinguishes three states that the
        /// editor must preserve: absent means use fallback/default resolution, `Some`
        /// with one or more keys is a custom binding, and `Some(Many([]))` is an
        /// explicit unbind.
        pub(super) fn binding_slot<'a>(
            keymap: &'a mut TuiKeymap,
            context: &str,
            action: &str,
        ) -> Option<&'a mut Option<KeybindingsSpec>> {
            match (context, action) {
                $(
                    $(
                        (stringify!($context), stringify!($action)) => {
                            Some(&mut keymap.$context.$action)
                        }
                    )*
                )*
                _ => None,
            }
        }
    };
}

define_keymap_actions! {
    global "全局" {
        change_host [MultiBackend] => "更改新对话的运行位置。",
        focus_main_composer [Workspace] => "聚焦主对话输入框。在控制中心中，匹配的智能体快捷键优先。",
        focus_sidebar_tabs [Workspace] => "打开侧栏标签页选择器。",
        focus_sidebar_content [Workspace] => "聚焦旁支对话；已聚焦时将其隐藏。",
        hide_pane [Workspace] => "隐藏当前聚焦的侧栏面板。",
        close_sidebar_tab [Workspace] => "关闭当前侧栏标签页。",
        sidebar_up [Workspace] => "切换到上一个侧栏标签页。",
        sidebar_down [Workspace] => "切换到下一个侧栏标签页。",
        focus_pane_left [Workspace] => "聚焦父对话。",
        focus_pane_right [Workspace] => "聚焦已打开的旁支对话。",
        minimize_pane_width [Workspace] => "将当前面板宽度最小化。",
        maximize_pane_width [Workspace] => "将当前面板宽度最大化。",
        equalize_pane_widths [Workspace] => "使可见面板等宽。",
        resize_panes [Workspace] => "进入键盘调整分隔线模式。",
        move_divider_left [Workspace] => "侧面板聚焦时向左移动分隔线。",
        move_divider_right [Workspace] => "侧面板聚焦时向右移动分隔线。",
        toggle_pane_zoom [Workspace] => "放大或恢复当前面板。",
        open_agents => "打开并聚焦控制中心。匹配的智能体快捷键在那里优先。",
        open_transcript => "打开对话记录浮层。",
        find_transcript => "在完整对话记录中查找文本。",
        // Keep the new warnings action out of shared-config writes until older strict readers
        // accept it. Its built-in shortcuts remain available.
        focus_activity => "聚焦对话记录中的活动组，以展开或折叠详情。",
        open_external_editor => "在外部编辑器中打开当前草稿。",
        copy => "将智能体最近的回复复制到剪贴板。",
        clear_terminal => "清除终端界面。",
        toggle_vim_mode => "开启或关闭输入框的 Vim 模式。",
        toggle_fast_mode [FastMode] => "开启或关闭快速模式。",
        toggle_raw_output => "切换原始回滚模式。",
        toggle_side_conversation => "在旁支对话与父对话之间切换。",
        leader => "设置共享前缀快捷键使用的前导键。",
    }
    chat "对话" {
        interrupt_turn => "中断当前轮次。",
        decrease_reasoning_effort => "降低推理强度。",
        increase_reasoning_effort => "提高推理强度。",
        previous_permission_mode => "切换到上一个可用权限模式。",
        next_permission_mode => "切换到下一个可用权限模式。",
        edit_queued_message => "依次切换到后续问题，然后编辑最后一条排队消息。",
        prompt_stack_back => "向前切换问题，直到返回输入框。",
        skip_question => "跳过当前问题。",
        toggle_voice => "开始或停止语音对话。",
        open_presets => "运行或保存可复用的输入。",
        toggle_voice_mute => "将语音麦克风静音或取消静音。",
        scroll_up => "向上滚动一行。",
        scroll_down => "向下滚动一行。",
    }
    composer "输入框" {
        submit => "提交当前输入框草稿。",
        queue => "任务运行时将草稿加入队列。",
        toggle_shortcuts => "显示或隐藏输入框快捷键浮层。",
        history_search_previous => "打开历史搜索或跳转到上一个匹配项。",
        history_search_next => "跳转到下一个历史搜索匹配项。",
        undo => "撤销最近的输入框编辑。",
        redo => "重做最近的输入框编辑。",
    }
    editor "编辑器" {
        insert_newline => "在编辑器中插入换行。",
        move_left => "向左移动光标。",
        move_right => "向右移动光标。",
        move_up => "向上移动光标。",
        move_down => "向下移动光标。",
        move_word_left => "移动到上一个单词开头。",
        move_word_right => "移动到下一个单词末尾。",
        move_line_start => "移动到行首。",
        move_line_end => "移动到行尾。",
        delete_backward => "删除左侧一个字素。",
        delete_forward => "删除右侧一个字素。",
        delete_backward_word => "删除前一个单词。",
        delete_forward_word => "删除后一个单词。",
        kill_line_start => "从光标位置删除到行首。",
        kill_whole_line => "删除当前行。",
        kill_line_end => "从光标位置删除到行尾。",
        yank => "粘贴删除缓冲区内容。",
    }
    vim_normal "Vim 普通模式" {
        enter_insert => "在光标处进入插入模式。",
        append_after_cursor => "在光标后进入插入模式。",
        append_line_end => "在行尾进入插入模式。",
        insert_line_start => "在首个非空白字符处进入插入模式。",
        open_line_below => "在下方新建一行并进入插入模式。",
        open_line_above => "在上方新建一行并进入插入模式。",
        enter_replace_mode => "进入替换模式并覆盖字符。",
        move_left => "在 Vim 普通模式中向左移动。",
        move_right => "在 Vim 普通模式中向右移动。",
        move_up => "在 Vim 普通模式中向上移动或调出更早历史。",
        move_down => "在 Vim 普通模式中向下移动或调出更新历史。",
        move_word_forward => "移动到下一个单词开头。",
        move_word_backward => "移动到上一个单词开头。",
        move_word_end => "移动到当前或下一个单词末尾。",
        move_line_start => "移动到行首。",
        move_line_end => "移动到行尾。",
        find_forward => "在当前行查找下一个指定字符。",
        find_backward => "在当前行查找上一个指定字符。",
        till_forward => "停在当前行下一个指定字符之前。",
        till_backward => "停在当前行上一个指定字符之后。",
        jump_top => "跳转到缓冲区首行。",
        jump_bottom => "跳转到缓冲区末行。",
        delete_char => "删除光标处的字符。",
        replace_char => "替换光标处的字符。",
        repeat_last_change => "重复上一次完整编辑。",
        substitute_char => "删除光标处字符并进入插入模式。",
        delete_to_line_end => "从光标位置删除到行尾。",
        change_to_line_end => "修改光标至行尾的内容并进入插入模式。",
        yank_line => "复制整行。",
        paste_after => "粘贴到光标后。",
        start_delete_operator => "开始删除操作，等待移动指令。",
        start_yank_operator => "开始复制操作，等待移动指令。",
        start_change_operator => "开始修改操作，等待移动指令或文本对象。",
        undo => "撤销上一次完整编辑。",
        redo => "重做上一次撤销的编辑。",
        cancel_operator => "取消待执行的 Vim 操作符。",
    }
    vim_search "Vim 搜索" {
        forward => "在当前缓冲区向前搜索。",
        backward => "在当前缓冲区向后搜索。",
        next => "重复已确认的搜索。",
        previous => "沿相反方向重复搜索。",
    }
    vim_operator "Vim 操作符" {
        delete_line => "重复删除操作符，删除整行。",
        yank_line => "重复复制操作符，复制整行。",
        motion_left => "操作范围向左移动。",
        motion_right => "操作范围向右移动。",
        motion_up => "操作范围向上移动。",
        motion_down => "操作范围向下移动。",
        motion_word_forward => "操作范围移动到下一个单词开头。",
        motion_word_backward => "操作范围移动到上一个单词开头。",
        motion_word_end => "操作范围移动到单词末尾。",
        motion_line_start => "操作范围移动到行首。",
        motion_line_end => "操作范围移动到行尾。",
        motion_find_forward => "操作范围移动到当前行下一个指定字符。",
        motion_find_backward => "操作范围移动到当前行上一个指定字符。",
        motion_till_forward => "停在当前行下一个指定字符之前。",
        motion_till_backward => "停在当前行上一个指定字符之后。",
        motion_jump_top => "操作范围移动到缓冲区首行。",
        motion_jump_bottom => "操作范围移动到缓冲区末行。",
        select_inner_text_object => "选择内部文本对象。",
        select_around_text_object => "选择包含边界的文本对象。",
        cancel => "取消待执行的操作符。",
    }
    vim_text_object "Vim 文本对象" {
        word => "以当前单词为目标。",
        big_word => "以当前 WORD（非空白字符段）为目标。",
        parentheses => "以所在圆括号为目标。",
        brackets => "以所在方括号为目标。",
        braces => "以所在花括号为目标。",
        double_quote => "以所在双引号为目标。",
        single_quote => "以所在单引号为目标。",
        backtick => "以所在反引号为目标。",
        cancel => "取消待选择的文本对象。",
    }
    pager "分页器" {
        scroll_up => "向上滚动一行。",
        scroll_down => "向下滚动一行。",
        page_up => "向上滚动一页。",
        page_down => "向下滚动一页。",
        half_page_up => "向上滚动半页。",
        half_page_down => "向下滚动半页。",
        jump_top => "跳转到开头。",
        jump_bottom => "跳转到末尾。",
        close => "关闭分页器浮层。",
        close_transcript => "关闭对话记录浮层。",
        find => "在对话分页器中查找文本。",
        mark_markdown => "在对话记录选择模式中标记 Markdown 块。",
    }
    list "列表" {
        move_up => "列表选区上移。",
        move_down => "列表选区下移。",
        move_left => "在列表选择器中向左移动。",
        move_right => "在列表选择器中向右移动。",
        page_up => "列表选区上移一页。",
        page_down => "列表选区下移一页。",
        jump_top => "跳转到列表第一项。",
        jump_bottom => "跳转到列表最后一项。",
        accept => "确认当前列表选项。",
        cancel => "取消并关闭选择视图。",
    }
    agents "智能体" {
        next_group => "选择下一组的第一个任务。",
        previous_group => "选择上一组的第一个任务。",
        resume => "打开会话恢复选择器。",
        search => "搜索可用的智能体任务。",
        new_task => "在所选检出目录中打开新会话。",
        new_worktree => "从项目默认分支创建工作树并打开新会话。",
        fork => "为所选对话创建分支并打开新会话。",
        rename => "重命名所选任务。",
        stop => "停止所选的运行中任务。",
        archive => "归档所选任务及其子智能体。",
        delete => "永久删除所选任务及其子智能体。",
        hide => "隐藏所选任务，直到明确恢复。",
        toggle_grouping => "按项目、目录、状态或模型循环切换任务分组。",
    }
    approval "审批" {
        open_fullscreen => "全屏打开审批详情。",
        open_thread => "在可用时打开审批来源会话。",
        approve => "批准主要选项。",
        approve_for_session => "在可用时批准整个会话。",
        approve_for_prefix => "在可用时通过执行策略前缀批准。",
        deny => "在可用时选择明确拒绝选项。",
        decline => "拒绝并提供调整指导。",
        cancel => "取消信息征询请求。",
    }
}

/// Convert a stable action identifier into a display label.
///
/// This is intentionally presentation-only: the returned string must never be
/// parsed back into an action name, because underscores and casing are part of
/// the stable config contract.
pub(crate) fn action_label(action: &str) -> String {
    match action {
        "change_host" => "更改运行位置",
        "focus_main_composer" => "聚焦主输入框",
        "focus_sidebar_tabs" => "侧栏标签页",
        "focus_sidebar_content" => "聚焦侧栏内容",
        "hide_pane" => "隐藏面板",
        "close_sidebar_tab" => "关闭侧栏标签页",
        "sidebar_up" => "上一个侧栏标签页",
        "sidebar_down" => "下一个侧栏标签页",
        "focus_pane_left" => "聚焦左侧面板",
        "focus_pane_right" => "聚焦右侧面板",
        "minimize_pane_width" => "最小面板宽度",
        "maximize_pane_width" => "最大面板宽度",
        "equalize_pane_widths" => "等宽面板",
        "resize_panes" => "调整面板大小",
        "move_divider_left" => "左移分隔线",
        "move_divider_right" => "右移分隔线",
        "toggle_pane_zoom" => "切换面板缩放",
        "open_agents" => "打开智能体控制中心",
        "open_transcript" => "打开对话记录",
        "find_transcript" => "搜索对话记录",
        "focus_activity" => "聚焦活动详情",
        "open_external_editor" => "打开外部编辑器",
        "copy" => "复制回复",
        "clear_terminal" => "清屏",
        "toggle_vim_mode" => "切换 Vim 模式",
        "toggle_fast_mode" => "切换快速模式",
        "toggle_raw_output" => "切换原始输出",
        "toggle_side_conversation" => "切换旁支对话",
        "leader" => "前导键",
        "interrupt_turn" => "中断当前轮次",
        "decrease_reasoning_effort" => "降低推理强度",
        "increase_reasoning_effort" => "提高推理强度",
        "previous_permission_mode" => "上一个权限模式",
        "next_permission_mode" => "下一个权限模式",
        "edit_queued_message" => "编辑排队消息",
        "prompt_stack_back" => "返回上一个问题",
        "skip_question" => "跳过问题",
        "toggle_voice" => "切换语音对话",
        "open_presets" => "打开预设",
        "toggle_voice_mute" => "切换麦克风静音",
        "scroll_up" => "向上滚动",
        "scroll_down" => "向下滚动",
        "submit" => "提交",
        "queue" => "加入队列",
        "toggle_shortcuts" => "显示或隐藏快捷键",
        "history_search_previous" => "上一个历史匹配项",
        "history_search_next" => "下一个历史匹配项",
        "undo" => "撤销",
        "redo" => "重做",
        "insert_newline" => "插入换行",
        "move_left" => "向左移动",
        "move_right" => "向右移动",
        "move_up" => "向上移动",
        "move_down" => "向下移动",
        "move_word_left" => "移至前一个单词",
        "move_word_right" => "移至后一个单词",
        "move_line_start" => "移至行首",
        "move_line_end" => "移至行尾",
        "delete_backward" => "向后删除",
        "delete_forward" => "向前删除",
        "delete_backward_word" => "删除前一个单词",
        "delete_forward_word" => "删除后一个单词",
        "kill_line_start" => "删除至行首",
        "kill_whole_line" => "删除整行",
        "kill_line_end" => "删除至行尾",
        "yank" => "粘贴删除内容",
        "enter_insert" => "进入插入模式",
        "append_after_cursor" => "光标后插入",
        "append_line_end" => "行尾插入",
        "insert_line_start" => "行首插入",
        "open_line_below" => "下方新建一行",
        "open_line_above" => "上方新建一行",
        "enter_replace_mode" => "进入替换模式",
        "move_word_forward" => "下一个单词开头",
        "move_word_backward" => "上一个单词开头",
        "move_word_end" => "单词末尾",
        "find_forward" => "向前查找字符",
        "find_backward" => "向后查找字符",
        "till_forward" => "移至下个字符之前",
        "till_backward" => "移至上个字符之后",
        "jump_top" => "跳到开头",
        "jump_bottom" => "跳到末尾",
        "delete_char" => "删除字符",
        "replace_char" => "替换字符",
        "repeat_last_change" => "重复上次修改",
        "substitute_char" => "替换并插入",
        "delete_to_line_end" => "删除至行尾",
        "change_to_line_end" => "修改至行尾",
        "yank_line" => "复制整行",
        "paste_after" => "粘贴到光标后",
        "start_delete_operator" => "开始删除操作",
        "start_yank_operator" => "开始复制操作",
        "start_change_operator" => "开始修改操作",
        "cancel_operator" => "取消操作符",
        "forward" => "向前搜索",
        "backward" => "向后搜索",
        "next" => "下一个",
        "previous" => "上一个",
        "delete_line" => "删除整行",
        "motion_left" => "范围向左",
        "motion_right" => "范围向右",
        "motion_up" => "范围向上",
        "motion_down" => "范围向下",
        "motion_word_forward" => "范围至下一个单词",
        "motion_word_backward" => "范围至上一个单词",
        "motion_word_end" => "范围至词尾",
        "motion_line_start" => "范围至行首",
        "motion_line_end" => "范围至行尾",
        "motion_find_forward" => "范围至下个字符",
        "motion_find_backward" => "范围至上个字符",
        "motion_till_forward" => "范围至下个字符之前",
        "motion_till_backward" => "范围至上个字符之后",
        "motion_jump_top" => "范围至开头",
        "motion_jump_bottom" => "范围至末尾",
        "select_inner_text_object" => "选择内部文本对象",
        "select_around_text_object" => "选择完整文本对象",
        "cancel" => "取消",
        "word" => "单词",
        "big_word" => "非空白字符段",
        "parentheses" => "圆括号",
        "brackets" => "方括号",
        "braces" => "花括号",
        "double_quote" => "双引号",
        "single_quote" => "单引号",
        "backtick" => "反引号",
        "page_up" => "上一页",
        "page_down" => "下一页",
        "half_page_up" => "向上半页",
        "half_page_down" => "向下半页",
        "close" => "关闭",
        "close_transcript" => "关闭对话记录",
        "find" => "查找",
        "mark_markdown" => "标记 Markdown 块",
        "accept" => "确认",
        "next_group" => "下一组",
        "previous_group" => "上一组",
        "resume" => "恢复会话",
        "search" => "搜索",
        "new_task" => "新建任务",
        "new_worktree" => "新建工作树",
        "fork" => "派生对话",
        "rename" => "重命名",
        "stop" => "停止",
        "archive" => "归档",
        "delete" => "删除",
        "hide" => "隐藏",
        "toggle_grouping" => "切换分组",
        "open_fullscreen" => "全屏打开",
        "open_thread" => "打开会话",
        "approve" => "批准",
        "approve_for_session" => "本次会话均批准",
        "approve_for_prefix" => "按命令前缀批准",
        "deny" => "拒绝",
        "decline" => "拒绝并指导",
        _ => action,
    }
    .to_string()
}

/// Format an action's active single-key and chord alternatives in config order.
///
/// Duplicate runtime variants that normalize to the same config spec are shown
/// once so compatibility defaults do not appear as separate user choices.
pub(super) fn format_action_binding_summary(
    runtime_keymap: &RuntimeKeymap,
    context: &str,
    action: &str,
) -> String {
    let specs = super::active_binding_specs(runtime_keymap, context, action).unwrap_or_else(|_| {
        bindings_for_action(runtime_keymap, context, action)
            .unwrap_or_default()
            .iter()
            .filter_map(|binding| super::binding_to_config_key_spec(*binding).ok())
            .collect()
    });
    let mut seen = BTreeSet::new();
    let specs = specs
        .into_iter()
        .filter(|spec| seen.insert(spec.clone()))
        .map(|spec| {
            let Some(completion) = spec.strip_prefix("leader ") else {
                return spec;
            };
            let resolved = runtime_keymap
                .chords
                .leader
                .iter()
                .filter_map(|prefix| super::binding_to_config_key_spec(*prefix).ok())
                .map(|prefix| format!("{prefix} {completion}"))
                .collect::<Vec<_>>();
            if resolved.is_empty() {
                format!("{spec}（未激活）")
            } else {
                format!("{spec} ({})", resolved.join(", "))
            }
        })
        .collect::<Vec<_>>();
    if specs.is_empty() {
        "未绑定".to_string()
    } else {
        specs.join(", ")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum KeymapDebugBindingSource {
    Custom,
    CustomGlobal,
    Default,
}

impl KeymapDebugBindingSource {
    pub(super) const fn label(&self) -> &'static str {
        match self {
            Self::Custom => "自定义",
            Self::CustomGlobal => "全局自定义",
            Self::Default => "默认",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct KeymapDebugActionMatch {
    pub(super) context: &'static str,
    pub(super) action: &'static str,
    pub(super) label: String,
    pub(super) description: &'static str,
    pub(super) source: KeymapDebugBindingSource,
}

pub(super) fn matching_actions_for_key_event(
    runtime_keymap: &RuntimeKeymap,
    keymap_config: &TuiKeymap,
    event: KeyEvent,
) -> Vec<KeymapDebugActionMatch> {
    KEYMAP_ACTIONS
        .iter()
        .filter_map(|descriptor| {
            let bindings =
                bindings_for_action(runtime_keymap, descriptor.context, descriptor.action)?;
            bindings
                .iter()
                .any(|binding| binding.is_press(event))
                .then(|| KeymapDebugActionMatch {
                    context: descriptor.context,
                    action: descriptor.action,
                    label: action_label(descriptor.action),
                    description: descriptor.description,
                    source: debug_binding_source(keymap_config, descriptor),
                })
        })
        .collect()
}

fn debug_binding_source(
    keymap_config: &TuiKeymap,
    descriptor: &KeymapActionDescriptor,
) -> KeymapDebugBindingSource {
    let mut keymap_config = keymap_config.clone();
    let Some(slot) = binding_slot(&mut keymap_config, descriptor.context, descriptor.action) else {
        return KeymapDebugBindingSource::Default;
    };
    if slot.is_some() {
        return KeymapDebugBindingSource::Custom;
    }

    let Some(global_slot) = global_fallback_slot(&mut keymap_config, descriptor) else {
        return KeymapDebugBindingSource::Default;
    };
    if global_slot.is_some() {
        KeymapDebugBindingSource::CustomGlobal
    } else {
        KeymapDebugBindingSource::Default
    }
}

fn global_fallback_slot<'a>(
    keymap: &'a mut TuiKeymap,
    descriptor: &KeymapActionDescriptor,
) -> Option<&'a mut Option<KeybindingsSpec>> {
    if descriptor.context != "composer" {
        return None;
    }

    match descriptor.action {
        "submit" => Some(&mut keymap.global.submit),
        "queue" => Some(&mut keymap.global.queue),
        "toggle_shortcuts" => Some(&mut keymap.global.toggle_shortcuts),
        _ => None,
    }
}
