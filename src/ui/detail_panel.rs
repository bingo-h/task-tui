//! 右侧任务详情面板渲染。
//!
//! 显示选中任务的完整元数据：
//! 描述、状态、项目、标签、优先级、紧迫度、截止日期、
//! 计划日期、创建日期、依赖链（阻塞此任务的任务）、
//! 子任务列表，以及 UUID 前 8 位。

use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph, Wrap},
};

use crate::app::state::{AppState, FocusedPanel};
use crate::data::task::{Task, TaskStatus};
use crate::ui::theme;

/// 渲染任务详情面板。
///
/// 未选中任务时显示提示信息；选中时委托给 `render_task_detail`。
///
/// # 参数
/// - `frame`：渲染帧
/// - `area`：分配给此面板的矩形区域
/// - `state`：应用状态
pub fn render(frame: &mut Frame, area: Rect, state: &AppState) {
    let focused = state.focus == FocusedPanel::TaskDetail;

    let block = Block::default()
        .title(Span::styled(" 详情 ", theme::style_title()))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme::style_border(focused))
        .style(Style::default().bg(theme::BG));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    match state.selected_task() {
        None => {
            frame.render_widget(
                Paragraph::new(Span::styled(" 未选中任务", theme::style_dim())),
                inner,
            );
        }
        Some(task) => render_task_detail(frame, inner, task, state),
    }
}

/// 渲染选中任务的详细信息。
///
/// 按从上到下的顺序依次显示各字段，有值的字段才渲染。
fn render_task_detail(frame: &mut Frame, area: Rect, task: &Task, state: &AppState) {
    let mut lines: Vec<Line> = Vec::new();

    // ── 描述（加粗显示，作为标题）────────────────────────────────────────────
    lines.push(Line::from(Span::styled(
        task.description.clone(),
        Style::default().fg(theme::FG).add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::raw(""));

    // ── 状态（根据状态选择颜色）──────────────────────────────────────────────
    let status_style = match task.status {
        TaskStatus::Completed           => theme::style_done(),
        TaskStatus::Waiting             => Style::default().fg(theme::YELLOW),
        _ if task.is_overdue()          => theme::style_overdue(),
        _                               => Style::default().fg(theme::GREEN),
    };
    lines.push(kv_line("状态", task.status.label(), status_style));

    // ── 所属项目 ──────────────────────────────────────────────────────────────
    if let Some(project) = &task.project {
        lines.push(kv_line("项目", project, Style::default().fg(theme::BLUE)));
    }

    // ── 优先级 ────────────────────────────────────────────────────────────────
    if let Some(priority) = &task.priority {
        lines.push(kv_line("优先级", priority.label(), Style::default().fg(theme::MAGENTA)));
    }

    // ── 标签列表 ──────────────────────────────────────────────────────────────
    if !task.tags.is_empty() {
        lines.push(kv_line("标签", &task.tags.join(", "), Style::default().fg(theme::CYAN)));
    }

    // ── 紧迫度分数 ────────────────────────────────────────────────────────────
    lines.push(kv_line(
        "紧迫度",
        &format!("{:.2}", task.urgency),
        theme::style_for_urgency(task.urgency_level(), false),
    ));

    // ── 截止日期（逾期红色、今日到期橙色、其他默认）─────────────────────────
    if let Some(due) = task.due {
        let due_str   = due.format("%Y-%m-%d %H:%M").to_string();
        let due_style = if task.is_overdue()   { theme::style_overdue()   }
                        else if task.is_due_today() { theme::style_due_today() }
                        else { Style::default().fg(theme::FG) };
        lines.push(kv_line("截止", &due_str, due_style));
    }

    // ── 计划日期 ──────────────────────────────────────────────────────────────
    if let Some(sched) = task.scheduled {
        lines.push(kv_line(
            "计划",
            &sched.format("%Y-%m-%d").to_string(),
            theme::style_dim(),
        ));
    }

    // ── 创建日期 ──────────────────────────────────────────────────────────────
    if let Some(entry) = task.entry {
        lines.push(kv_line(
            "创建",
            &entry.format("%Y-%m-%d").to_string(),
            theme::style_dim(),
        ));
    }

    // ── 依赖链（此任务依赖的任务，即阻塞此任务完成的任务）───────────────────
    if !task.depends.is_empty() {
        lines.push(Line::raw(""));
        lines.push(Line::from(Span::styled(" 依赖于：", theme::style_dim())));
        for dep_uuid in &task.depends {
            let desc = state.task_by_uuid(dep_uuid)
                .map(|t| t.description.as_str())
                .unwrap_or("（未知任务）");
            lines.push(Line::from(vec![
                Span::styled("   ⬆ ", Style::default().fg(theme::YELLOW)),
                Span::styled(desc.to_string(), Style::default().fg(theme::FG)),
            ]));
        }
    }

    // ── 子任务列表 ────────────────────────────────────────────────────────────
    if !task.children.is_empty() {
        lines.push(Line::raw(""));
        lines.push(Line::from(Span::styled(" 子任务：", theme::style_dim())));
        for child_uuid in &task.children {
            let child = state.task_by_uuid(child_uuid);
            let desc  = child.map(|t| t.description.as_str()).unwrap_or("（未知任务）");
            let done  = child.map_or(false, |t| t.status == TaskStatus::Completed);
            let style = if done { theme::style_done() } else { Style::default().fg(theme::FG) };
            let icon  = if done { "✔" } else { "○" };
            lines.push(Line::from(vec![
                Span::styled(format!("   {} ", icon), style),
                Span::styled(desc.to_string(), style),
            ]));
        }
    }

    // ── UUID（仅显示前 8 位，用于调试）──────────────────────────────────────
    lines.push(Line::raw(""));
    lines.push(kv_line("UUID", &task.uuid[..8], theme::style_dim()));

    let paragraph = Paragraph::new(lines)
        .wrap(Wrap { trim: true })
        .style(Style::default().bg(theme::BG));

    frame.render_widget(paragraph, area);
}

/// 构建一行 "键名  值" 格式的文本行。
///
/// 键名右对齐到 10 个字符宽（使用空格补齐），值使用指定样式渲染。
///
/// # 参数
/// - `key`：字段名称（如 "状态"、"项目"）
/// - `value`：字段值字符串
/// - `value_style`：值的渲染样式
fn kv_line(key: &str, value: &str, value_style: Style) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!(" {:<8} ", key), theme::style_dim()),
        Span::styled(value.to_string(), value_style),
    ])
}
