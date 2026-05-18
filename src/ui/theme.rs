//! Tokyo Night 色板（Moon 变体）。
//!
//! 所有颜色均从官方 Tokyo Night 主题取色：
//! https://github.com/folke/tokyonight.nvim
//!
//! 由于 Taskwarrior 不支持 hex 颜色，此处使用 ratatui 的
//! `Color::Rgb` 直接指定 RGB 值，绕过 256 色索引的精度损失。

pub use ratatui::style::Style;
use ratatui::style::{Color, Modifier};

// ── 背景色系 ──────────────────────────────────────────────────────────────────
/// 主背景色 `#1a1b26`
pub const BG:           Color = Color::Rgb(26,  27,  38);
/// 略深的背景色，用于 navbar 和面板背景区分 `#16161e`
pub const BG_DARK:      Color = Color::Rgb(22,  22,  30);
/// 选中高亮背景色 `#283457`
pub const BG_SELECT:    Color = Color::Rgb(40,  52,  87);
/// 弹窗背景色 `#24283b`
pub const BG_POPUP:     Color = Color::Rgb(36,  40,  59);

// ── 前景色系 ──────────────────────────────────────────────────────────────────
/// 主前景色（正文）`#c0caf5`
pub const FG:           Color = Color::Rgb(192, 202, 245);
/// 次要前景色（注释、弱化文字）`#565f89`
pub const FG_DIM:       Color = Color::Rgb(86,  95,  137);
/// 最弱前景色（边框等装饰元素）`#414868`
pub const FG_DARK:      Color = Color::Rgb(65,  72,  104);

// ── 强调色 ────────────────────────────────────────────────────────────────────
/// 蓝色（链接、选中项目名称）`#7aa2f7`
pub const BLUE:         Color = Color::Rgb(122, 162, 247);
/// 紫色（标签、优先级徽章）`#bb9af7`
pub const MAGENTA:      Color = Color::Rgb(187, 154, 247);
/// 青色（标题、提示文字）`#7dcfff`
pub const CYAN:         Color = Color::Rgb(125, 207, 255);
/// 绿色（已完成、进度条）`#9ece6a`
pub const GREEN:        Color = Color::Rgb(158, 206, 106);
/// 黄色（高紧迫度）`#e0af68`
pub const YELLOW:       Color = Color::Rgb(224, 175, 104);
/// 橙色（今日到期）`#ff9e64`
pub const ORANGE:       Color = Color::Rgb(255, 158, 100);
/// 红色（逾期警告）`#f7768e`
pub const RED:          Color = Color::Rgb(247, 118, 142);

// ── 语义化别名 ────────────────────────────────────────────────────────────────
/// 逾期任务颜色
pub const OVERDUE:      Color = RED;
/// 今日到期任务颜色
pub const DUE_TODAY:    Color = ORANGE;
/// 高紧迫度颜色
pub const HIGH_URG:     Color = YELLOW;
/// 已完成任务颜色（弱化显示）
pub const DONE:         Color = FG_DIM;
/// 未聚焦时的边框颜色
pub const BORDER:       Color = FG_DARK;
/// 聚焦时的边框颜色
pub const BORDER_FOCUS: Color = BLUE;
/// 标题颜色
pub const TITLE:        Color = CYAN;



// ── 预置样式构建函数 ──────────────────────────────────────────────────────────
pub fn style_base() -> Style {
    Style::default().fg(FG).bg(BG)
}

/// 选中行样式（加粗，蓝色背景）。
pub fn style_selected() -> Style {
    Style::default().fg(FG).bg(BG_SELECT).add_modifier(Modifier::BOLD)
}

/// 标题样式（青色加粗）。
pub fn style_title() -> Style {
    Style::default().fg(TITLE).add_modifier(Modifier::BOLD)
}

/// 弱化文字样式（用于次要信息，如计数徽章、元数据键名）。
pub fn style_dim() -> Style {
    Style::default().fg(FG_DIM)
}

/// 逾期任务样式（红色加粗）。
pub fn style_overdue() -> Style {
    Style::default().fg(OVERDUE).add_modifier(Modifier::BOLD)
}

/// 今日到期任务样式（橙色加粗）。
pub fn style_due_today() -> Style {
    Style::default().fg(DUE_TODAY).add_modifier(Modifier::BOLD)
}

/// 高紧迫度样式（黄色）。
pub fn style_high_urgency() -> Style {
    Style::default().fg(HIGH_URG)
}

/// 已完成任务样式（灰色，视觉上退至后台）。
pub fn style_done() -> Style {
    Style::default().fg(DONE)
}

/// 边框样式，聚焦时使用蓝色，非聚焦时使用深灰色。
///
/// # 参数
/// - `focused`：该面板是否当前拥有键盘焦点
pub fn style_border(focused: bool) -> Style {
    if focused {
        Style::default().fg(BORDER_FOCUS)
    } else {
        Style::default().fg(BORDER)
    }
}

/// 根据紧迫度等级返回任务行的样式。
///
/// # 参数
/// - `level`：紧迫度等级（0-3，由 `Task::urgency_level()` 计算）
/// - `selected`：该行是否被选中（选中时叠加蓝色背景）
pub fn style_for_urgency(level: u8, selected: bool) -> Style {
    let base = match level {
        3 => Style::default().fg(OVERDUE).add_modifier(Modifier::BOLD),
        2 => Style::default().fg(DUE_TODAY),
        1 => Style::default().fg(HIGH_URG),
        _ => Style::default().fg(FG),
    };
    if selected { base.bg(BG_SELECT) } else { base }
}

/// 根据项目是否有逾期任务返回项目节点的样式。
///
/// # 参数
/// - `overdue`：该项目（含子项目）是否有逾期任务
/// - `selected`：该节点是否被选中
pub fn style_for_project(overdue: bool, selected: bool) -> Style {
    let fg = if overdue { RED } else { BLUE };
    let base = Style::default().fg(fg);
    if selected { base.bg(BG_SELECT).add_modifier(Modifier::BOLD) } else { base }
}
