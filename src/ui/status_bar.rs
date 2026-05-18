//! 底部状态栏渲染。
//!
//! 根据当前输入模式显示不同内容：
//! - 普通模式：显示常用快捷键提示（或临时状态消息）
//! - 输入模式：显示输入框（带光标块）和操作提示

use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::app::state::{AppState, InputMode};
use crate::ui::theme;

/// 渲染底部状态栏。
///
/// 输入模式下渲染输入框；普通模式下渲染快捷键提示或状态消息。
///
/// # 参数
/// - `frame`：渲染帧
/// - `area`：分配给状态栏的矩形区域（通常高度为 1）
/// - `state`：应用状态
pub fn render(frame: &mut Frame, area: Rect, state: &AppState) {
    let line = match state.input_mode {
        InputMode::AddingTask => render_input(state, "添加任务"),
        InputMode::Filtering  => render_input(state, "过滤"),
        InputMode::Normal     => render_hints(state),
    };

    frame.render_widget(
        Paragraph::new(line).style(Style::default().bg(theme::BG_DARK)),
        area,
    );
}

/// 构建输入模式下的输入框行。
///
/// 格式：`添加任务 › <输入内容>█  [Enter] 确认  [Esc] 取消`
///
/// # 参数
/// - `state`：用于读取 `input_buffer`
/// - `label`：输入框前缀标签（如 "添加任务"）
fn render_input(state: &AppState, label: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            format!(" {} › ", label),
            Style::default().fg(theme::YELLOW),
        ),
        Span::styled(state.input_buffer.clone(), Style::default().fg(theme::FG)),
        // 块状光标，提示用户当前处于输入状态
        Span::styled("█", Style::default().fg(theme::BLUE)),
        Span::styled("  [Enter] 确认  [Esc] 取消", theme::style_dim()),
    ])
}

/// 构建普通模式下的快捷键提示行。
///
/// 如果有待显示的状态消息（如"数据已刷新"），优先显示状态消息。
/// 否则显示常用操作的快捷键列表。
fn render_hints(state: &AppState) -> Line<'static> {
    // 优先显示状态消息
    if let Some(msg) = &state.status_message {
        return Line::from(Span::styled(
            format!(" {}", msg),
            Style::default().fg(theme::CYAN),
        ));
    }

    // 快捷键提示列表：(按键, 描述)
    let hints: &[(&str, &str)] = &[
        ("e/u",   "移动"),
        ("Tab",   "切换面板"),
        ("Enter", "展开"),
        ("a",     "添加"),
        ("d",     "完成"),
        ("x",     "删除"),
        ("c",     "切换完成"),
        ("r",     "刷新"),
        ("q",     "退出"),
        ("?",     "帮助"),
    ];

    let mut spans = vec![Span::raw(" ")];
    for (i, (key, desc)) in hints.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled("  ", theme::style_dim()));
        }
        spans.push(Span::styled(
            format!("[{}]", key),
            Style::default().fg(theme::BLUE),
        ));
        spans.push(Span::styled(
            format!(" {}", desc),
            theme::style_dim(),
        ));
    }

    Line::from(spans)
}
