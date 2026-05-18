//! 中间任务列表面板渲染。
//!
//! 每个任务行显示：
//! - 状态图标（○ 待办、✔ 完成、⏸ 等待、✗ 删除）
//! - 依赖层级缩进（子任务用 ╰─ 前缀）
//! - 任务描述
//! - 子任务数量提示（如 "[2]"）
//! - 优先级徽章（[H]/[M]/[L]）
//! - 紧迫度/到期徽章（OVERDUE / TODAY / 数值）
//!
//! 面板顶部显示当前项目的任务状态统计摘要。

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, ListState, Paragraph},
};

use crate::app::state::{AppState, FocusedPanel};
use crate::data::task::{Task, TaskStatus};
use crate::ui::theme;

/// 渲染任务列表面板。
///
/// # 参数
/// - `frame`：渲染帧
/// - `area`：分配给此面板的矩形区域
/// - `state`：应用状态（用于读取任务列表和光标位置）
pub fn render(frame: &mut Frame, area: Rect, state: &AppState) {
    let focused = state.focus == FocusedPanel::TaskList;

    let block = Block::default()
        .title(Span::styled(" 任务 ", theme::style_title()))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme::style_border(focused))
        .style(Style::default().bg(theme::BG));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    // 内部布局：顶部 1 行状态摘要 + 剩余空间任务列表
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(0)])
        .split(inner);

    // 渲染状态统计摘要行
    let summary = build_summary(state);
    frame.render_widget(Paragraph::new(summary), chunks[0]);

    if state.visible_tasks.is_empty() {
        frame.render_widget(
            Paragraph::new(Span::styled(" 此项目暂无任务", theme::style_dim())),
            chunks[1],
        );
        return;
    }

    // 构建任务列表项（含层级缩进）
    let items: Vec<ListItem> = state
        .visible_tasks
        .iter()
        .map(|uuid| {
            let task     = state.task_by_uuid(uuid);
            let selected = state.selected_task_uuid() == Some(uuid.as_str());
            build_task_item(task, selected, state)
        })
        .collect();

    let mut list_state = ListState::default();
    list_state.select(Some(state.task_cursor));

    let list = List::new(items)
        .style(Style::default().bg(theme::BG))
        .highlight_style(theme::style_selected());

    frame.render_stateful_widget(list, chunks[1], &mut list_state);
}

/// 构建顶部状态统计摘要行。
///
/// 格式：`● 4 待办  ✔ 2 完成  ⏸ 1 等待  ⚠ 1 逾期`
fn build_summary(state: &AppState) -> Line<'static> {
    let mut pending = 0usize;
    let mut done    = 0usize;
    let mut waiting = 0usize;
    let mut overdue = 0usize;

    // 统计可见任务列表中各状态的数量
    for uuid in &state.visible_tasks {
        if let Some(task) = state.task_by_uuid(uuid) {
            match task.status {
                TaskStatus::Pending => {
                    pending += 1;
                    if task.is_overdue() { overdue += 1; }
                }
                TaskStatus::Completed => done    += 1,
                TaskStatus::Waiting   => waiting += 1,
                _ => {}
            }
        }
    }

    let mut spans = vec![
        Span::styled(format!(" ● {} 待办", pending), Style::default().fg(theme::BLUE)),
        Span::styled(format!("  ✔ {} 完成", done),   Style::default().fg(theme::GREEN)),
    ];
    if waiting > 0 {
        spans.push(Span::styled(
            format!("  ⏸ {} 等待", waiting),
            Style::default().fg(theme::YELLOW),
        ));
    }
    if overdue > 0 {
        spans.push(Span::styled(
            format!("  ⚠ {} 逾期", overdue),
            Style::default().fg(theme::RED).add_modifier(Modifier::BOLD),
        ));
    }

    Line::from(spans)
}

/// 构建单个任务行的列表项。
///
/// 包含层级缩进、状态图标、描述、优先级和紧迫度徽章。
fn build_task_item(task: Option<&Task>, selected: bool, state: &AppState) -> ListItem<'static> {
    let Some(task) = task else {
        return ListItem::new(Line::from(Span::styled("?（任务数据丢失）", theme::style_dim())));
    };

    // 计算任务在依赖链中的深度，用于缩进
    let depth = compute_depth(task, state);
    let indent = if depth == 0 {
        String::new()
    } else {
        // 子任务用 ╰─ 前缀表示层级关系
        format!("{}╰─ ", "  ".repeat(depth - 1))
    };

    // 状态图标
    let status_icon = match task.status {
        TaskStatus::Completed => "✔ ",
        TaskStatus::Waiting   => "⏸ ",
        TaskStatus::Deleted   => "✗ ",
        _                     => "○ ",
    };

    // 优先级徽章（H/M/L）
    let priority_str = task.priority.as_ref().map_or("", |p| p.label());

    // 紧迫度/到期徽章
    let badge = task.urgency_badge();

    // 子任务数量提示
    let child_icon = if !task.children.is_empty() {
        format!(" [{}]", task.children.len())
    } else {
        String::new()
    };

    // 根据任务状态和紧迫度选择行样式
    let row_style = if task.status == TaskStatus::Completed {
        theme::style_done()
    } else {
        theme::style_for_urgency(task.urgency_level(), selected)
    };
    let row_style = if selected { row_style.bg(theme::BG_SELECT) } else { row_style };

    let line = Line::from(vec![
        Span::styled(format!(" {}{}", indent, status_icon), row_style),
        Span::styled(task.description.clone(), row_style),
        Span::styled(child_icon, theme::style_dim()),
        // 优先级徽章（紫色）
        Span::styled(
            if priority_str.is_empty() {
                String::new()
            } else {
                format!(" [{}]", priority_str)
            },
            Style::default().fg(theme::MAGENTA),
        ),
        // 紧迫度/到期徽章（颜色根据状态变化）
        Span::styled(format!("  {}", badge), urgency_badge_style(task)),
    ]);

    ListItem::new(line)
}

/// 计算任务在父子依赖链中的深度（用于确定缩进量）。
///
/// 沿 `parent_uuid` 向上追溯，层数即为深度。
/// 设置最大深度 10 防止循环依赖导致的无限循环。
fn compute_depth(task: &Task, state: &AppState) -> usize {
    let mut depth   = 0;
    let mut current = task.parent_uuid.as_deref();
    while let Some(parent_uuid) = current {
        depth  += 1;
        current = state
            .task_by_uuid(parent_uuid)
            .and_then(|t| t.parent_uuid.as_deref());
        if depth > 10 { break; }
    }
    depth
}

/// 返回紧迫度徽章的文字样式。
///
/// 逾期 → 红色加粗；今日到期 → 橙色；其他 → 弱化灰色。
fn urgency_badge_style(task: &Task) -> Style {
    if task.is_overdue() {
        Style::default().fg(theme::RED).add_modifier(Modifier::BOLD)
    } else if task.is_due_today() {
        Style::default().fg(theme::ORANGE)
    } else {
        theme::style_dim()
    }
}
