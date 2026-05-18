//! UI 渲染层。
//!
//! 每个子模块负责一个面板或组件的渲染逻辑，互不耦合。
//! 顶层 `render` 函数负责将它们组合成完整的界面。
//!
//! 模块结构：
//! - `theme`        ：Tokyo Night 色板常量和预置样式
//! - `layout`       ：顶层布局分割与各面板组合
//! - `project_panel`：左侧项目树面板
//! - `task_panel`   ：中间任务列表面板
//! - `detail_panel` ：右侧任务详情面板
//! - `status_bar`   ：底部状态栏与快速输入栏
//! - `help_popup`   ：键位帮助弹窗

pub mod layout;
pub mod project_panel;
pub mod task_panel;
pub mod detail_panel;
pub mod status_bar;
pub mod help_popup;
pub mod theme;

pub use layout::render;
