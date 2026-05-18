//! 左侧项目树面板渲染。
//!
//! 每个项目节点显示：
//! - 缩进（反映层级深度）
//! - ▶/▼ 展开/折叠图标
//! - 项目名称（逾期时变红）
//! - 任务计数徽章（待办数、等待中数）
//! - 逾期警告徽章（⚠N）
//! - 5 字符宽的迷你进度条

use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, ListState},
};

use crate::app::state::{AppState, FocusedPanel};
use crate::ui::theme;

/// 渲染项目树面板。
///
/// # 参数
/// - `frame`：渲染帧
/// - `area`：分配给此面板的矩形区域
/// - `state`：应用状态（用于读取项目列表和光标位置）
pub fn render(frame: &mut Frame, area: Rect, state: &AppState) {
    let focused = state.focus == FocusedPanel::ProjectTree;

    // 绘制面板边框和标题
    let block = Block::default()
        .title(Span::styled(" 项目 ", theme::style_title()))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme::style_border(focused))
        .style(Style::default().bg(theme::BG));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if state.visible_projects.is_empty() {
        return;
    }

    // 构建所有可见节点的列表项
    let items: Vec<ListItem> = state
        .visible_projects
        .iter()
        .map(|path| build_project_item(path, state))
        .collect();

    // 使用 ratatui 的 ListState 实现自动滚动
    let mut list_state = ListState::default();
    list_state.select(Some(state.project_cursor));

    let list = List::new(items)
        .style(Style::default().bg(theme::BG))
        .highlight_style(theme::style_selected())
        .highlight_symbol(""); // 高亮通过行样式实现，不用额外符号

    frame.render_stateful_widget(list, inner, &mut list_state);
}

/// 构建单个项目节点的列表项。
///
/// 包含缩进、展开图标、项目名、计数徽章、逾期警告和进度条。
fn build_project_item(path: &str, state: &AppState) -> ListItem<'static> {
    let tree = &state.store.project_tree;
    let node = match tree.nodes.get(path) {
        Some(n) => n,
        None    => return ListItem::new(Line::from(path.to_string())),
    };

    let selected    = state.visible_projects.get(state.project_cursor).map(|s| s.as_str()) == Some(path);
    let has_children = !node.children.is_empty();
    let is_expanded  = state.expanded_projects.contains(path);

    // 根据深度缩进（每层 2 个空格）
    let indent = "  ".repeat(node.depth);

    // 有子节点时显示展开/折叠图标，叶节点用空格对齐
    let icon = if has_children {
        if is_expanded { "▼ " } else { "▶ " }
    } else {
        "  "
    };

    // 项目名样式：有逾期任务时变红，选中时叠加高亮背景
    let name_style = theme::style_for_project(node.overdue_count > 0, selected);

    // 计数徽章："3p 1w" 表示 3 个待办、1 个等待中
    let badge = format!(
        " {}p{}",
        node.pending_count,
        if node.waiting_count > 0 {
            format!(" {}w", node.waiting_count)
        } else {
            String::new()
        },
    );

    // 逾期警告徽章（有逾期任务时显示）
    let overdue_span = if node.overdue_count > 0 {
        Span::styled(
            format!(" ⚠{}", node.overdue_count),
            Style::default().fg(theme::RED).add_modifier(Modifier::BOLD),
        )
    } else {
        Span::raw("")
    };

    // 5 字符宽的 ASCII 进度条
    let bar = mini_progress_bar(node.completion_ratio(), 5);

    let line = Line::from(vec![
        Span::raw(indent),
        Span::styled(icon.to_string(), name_style),
        Span::styled(node.name.clone(), name_style),
        Span::styled(badge, theme::style_dim()),
        overdue_span,
        Span::styled(format!(" {}", bar), Style::default().fg(theme::GREEN)),
    ]);

    ListItem::new(line)
}

/// 渲染指定宽度的 ASCII 进度条。
///
/// 已完成部分用 `█`，未完成部分用 `░`。
/// 例如：`ratio=0.6, width=5` → `"███░░"`
///
/// # 参数
/// - `ratio`：完成比例，范围 `0.0..=1.0`
/// - `width`：进度条字符宽度
fn mini_progress_bar(ratio: f64, width: usize) -> String {
    let filled = (ratio * width as f64).round() as usize;
    let filled = filled.min(width);
    let empty  = width - filled;
    format!("{}{}", "█".repeat(filled), "░".repeat(empty))
}
