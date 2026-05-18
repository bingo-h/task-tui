//! 键位映射：将终端按键事件转换为 `Action`。
//!
//! 默认键位沿用用户在 taskwarrior-tui 中的自定义配置：
//!
//! | 按键        | 操作           |
//! |-------------|----------------|
//! | e / ↓       | 向下移动       |
//! | u / ↑       | 向上移动       |
//! | E           | 向下翻页       |
//! | U           | 向上翻页       |
//! | g           | 跳到顶部       |
//! | G           | 跳到底部       |
//! | Tab         | 切换焦点面板   |
//! | Enter/Space | 展开/折叠项目  |
//! | a           | 添加任务       |
//! | d           | 标记完成       |
//! | x           | 删除任务       |
//! | c           | 切换显示已完成 |
//! | s           | 切换子项目     |
//! | r           | 刷新数据       |
//! | q           | 退出           |
//! | ?           | 帮助           |

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use crate::app::actions::Action;

/// 键位映射器。
///
/// 目前以静态方法实现；若未来需要支持用户自定义键位，
/// 可改为持有配置数据的结构体。
pub struct Keybindings;

impl Keybindings {
    /// 将一个 crossterm `KeyEvent` 转换为对应的 `Action`。
    ///
    /// 返回 `None` 表示该按键未绑定任何操作，事件循环应忽略。
    ///
    /// # 注意
    /// 此函数仅在**普通模式**下调用。输入模式下按键由
    /// `handle_input_key` 直接处理，不经过此函数，
    /// 以避免字符被拦截成导航快捷键。
    pub fn map(key: KeyEvent) -> Option<Action> {
        use KeyCode::*;

        // Ctrl-C 在任何模式下都退出
        if key.modifiers == KeyModifiers::CONTROL && key.code == Char('c') {
            return Some(Action::Quit);
        }

        match key.code {
            // ── 移动 ──────────────────────────────────────────────────────────
            // 使用 KeyCode:: 前缀消除与标准库同名变体的歧义
            Char('e') | KeyCode::Down  => Some(Action::CursorDown),
            Char('u') | KeyCode::Up    => Some(Action::CursorUp),
            Char('E')                  => Some(Action::PageDown),
            Char('U')                  => Some(Action::PageUp),
            Char('g')                  => Some(Action::GoToTop),
            Char('G')                  => Some(Action::GoToBottom),

            // ── 面板焦点切换 ──────────────────────────────────────────────────
            Tab                        => Some(Action::CursorRight),   // Tab 顺序切换
            BackTab                    => Some(Action::CursorLeft),    // Shift+Tab 逆序
            KeyCode::Left  | Char('h') => Some(Action::CursorLeft),
            KeyCode::Right             => Some(Action::CursorRight),

            // ── 项目树 ────────────────────────────────────────────────────────
            KeyCode::Enter | Char(' ') => Some(Action::ToggleExpand),

            // ── 任务操作 ──────────────────────────────────────────────────────
            Char('a') => Some(Action::AddTask),
            Char('d') => Some(Action::MarkDone),
            Char('x') => Some(Action::DeleteTask),

            // ── 视图切换 ──────────────────────────────────────────────────────
            Char('c') => Some(Action::ToggleCompleted),
            Char('r') => Some(Action::Refresh),
            Char('s') => Some(Action::ToggleSubprojects),

            // ── 应用控制 ──────────────────────────────────────────────────────
            Char('q') => Some(Action::Quit),
            Char('?') => Some(Action::ShowHelp),
            Esc       => Some(Action::Cancel),

            // 未绑定的按键
            _ => None,
        }
    }
}
