//! 帮助弹窗渲染。
//!
//! 按 `?` 键时显示，覆盖在主界面之上。
//! 使用 `Clear` 组件清除弹窗背后的内容，避免透明叠加。

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
};

use crate::ui::theme;

/// 渲染居中显示的帮助弹窗。
///
/// 弹窗大小为终端宽度的 60%，高度的 70%。
/// 使用 `Clear` 清除背后的内容，保证弹窗背景不透明。
///
/// # 参数
/// - `frame`：渲染帧（需要 `frame.area()` 来计算居中位置）
pub fn render(frame: &mut Frame) {
    let area = centred_rect(60, 70, frame.area());

    // 清除弹窗区域后面的内容（否则会透过去）
    frame.render_widget(Clear, area);

    let block = Block::default()
        .title(Span::styled(" 快捷键说明 ", theme::style_title()))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme::BORDER_FOCUS))
        .style(Style::default().bg(theme::BG_POPUP));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    // 将帮助条目转换为行
    let lines: Vec<Line> = HELP_ENTRIES
        .iter()
        .map(|(key, desc)| {
            if key.is_empty() {
                // 空 key 表示分组标题，用青色加粗显示
                Line::from(Span::styled(
                    format!(" {}", desc),
                    Style::default().fg(theme::CYAN).add_modifier(Modifier::BOLD),
                ))
            } else {
                // 普通条目：左侧蓝色按键，右侧普通描述
                Line::from(vec![
                    Span::styled(
                        format!("  {:14}", key),
                        Style::default().fg(theme::BLUE),
                    ),
                    Span::styled(desc.to_string(), Style::default().fg(theme::FG)),
                ])
            }
        })
        .collect();

    let p = Paragraph::new(lines)
        .alignment(Alignment::Left)
        .style(Style::default().bg(theme::BG_POPUP));

    frame.render_widget(p, inner);
}

/// 计算在给定区域内居中的矩形。
///
/// # 参数
/// - `percent_x`：弹窗宽度占父区域宽度的百分比
/// - `percent_y`：弹窗高度占父区域高度的百分比
/// - `r`：父区域
fn centred_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    // 垂直方向三等分，取中间部分
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    // 水平方向三等分，取中间部分
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

/// 帮助条目列表：`(按键, 描述)`。
///
/// 空按键字段表示分组标题，用于视觉分隔不同类别的操作。
static HELP_ENTRIES: &[(&str, &str)] = &[
    ("", "── 导航 ──"),
    ("e / ↓",        "向下移动"),
    ("u / ↑",        "向上移动"),
    ("E",            "向下翻页"),
    ("U",            "向上翻页"),
    ("g",            "跳到顶部"),
    ("G",            "跳到底部"),
    ("Tab",          "焦点切换到下一面板 →"),
    ("Shift+Tab",    "焦点切换到上一面板 ←"),
    ("", "── 项目树 ──"),
    ("Enter / Space","展开 / 折叠项目节点"),
    ("s",            "切换是否显示子项目任务"),
    ("", "── 任务操作 ──"),
    ("a",            "添加任务到当前项目"),
    ("d",            "将选中任务标记为完成"),
    ("x",            "删除选中任务"),
    ("c",            "切换显示已完成任务"),
    ("", "── 应用 ──"),
    ("r",            "从磁盘重新加载数据"),
    ("q / Ctrl-C",   "退出"),
    ("?",            "切换此帮助弹窗"),
];
