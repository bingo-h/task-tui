//! 顶层布局：将终端分割为各面板并委托渲染。
//!
//! 布局结构（参考 lazygit 的三栏设计）：
//!
//! ```
//! ┌─────────────────────────────────────────────────────────────┐
//! │  navbar：应用标题 + 当前项目路径                             │  高度 1
//! ├──────────────────┬──────────────────────┬───────────────────┤
//! │  项目树          │  任务列表            │  任务详情         │
//! │  (25%)           │  (45%)               │  (30%)            │
//! │                  │                      │                   │
//! ├──────────────────┴──────────────────────┴───────────────────┤
//! │  状态栏 / 快速添加输入框                                     │  高度 1
//! └─────────────────────────────────────────────────────────────┘
//! ```

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::app::state::AppState;
use crate::ui::{project_panel, task_panel, detail_panel, status_bar, theme};

/// 每帧渲染入口，绘制完整界面。
///
/// 由主事件循环的 `terminal.draw()` 回调调用。
///
/// # 参数
/// - `frame`：ratatui 渲染帧，提供绘制和区域信息
/// - `state`：当前应用状态（只读引用）
pub fn render(frame: &mut Frame, state: &AppState) {
    let area = frame.area();

    // ── 垂直三分：navbar / 主区域 / 状态栏 ───────────────────────────────────
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),  // navbar（固定 1 行）
            Constraint::Min(0),     // 主区域（弹性填充剩余空间）
            Constraint::Length(1),  // 状态栏（固定 1 行）
        ])
        .split(area);

    render_navbar(frame, outer[0], state);
    render_main(frame, outer[1], state);
    render_status(frame, outer[2], state);
}

/// 渲染顶部导航栏。
///
/// 显示应用名称和当前选中的项目路径（面包屑导航），
/// 以及是否包含子项目的提示标记。
fn render_navbar(frame: &mut Frame, area: Rect, state: &AppState) {
    let project_label = state
        .selected_project()
        .unwrap_or("（无项目）")
        .to_string();

    let line = Line::from(vec![
        Span::styled(" task-tui ", theme::style_title()),
        Span::styled("│ ", theme::style_dim()),
        Span::styled(project_label, Style::default().fg(theme::CYAN)),
        // 包含子项目时显示 [+sub] 标记
        Span::styled(
            if state.include_subprojects { " [+子项目]" } else { "" },
            theme::style_dim(),
        ),
    ]);

    frame.render_widget(
        Paragraph::new(line).style(Style::default().bg(theme::BG_DARK)),
        area,
    );
}

/// 渲染三个主面板（水平并排）。
fn render_main(frame: &mut Frame, area: Rect, state: &AppState) {
    let panels = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25), // 左：项目树
            Constraint::Percentage(45), // 中：任务列表
            Constraint::Percentage(30), // 右：任务详情
        ])
        .split(area);

    project_panel::render(frame, panels[0], state);
    task_panel::render(frame, panels[1], state);
    detail_panel::render(frame, panels[2], state);
}

/// 渲染底部状态栏（委托给 status_bar 模块）。
fn render_status(frame: &mut Frame, area: Rect, state: &AppState) {
    status_bar::render(frame, area, state);
}
