//! 应用状态层。
//!
//! 负责管理所有运行时状态：当前焦点面板、选中的项目/任务、
//! 用户正在输入的内容、是否显示已完成任务等。
//!
//! 模块结构：
//! - `state`：`AppState` 结构体及其所有方法
//! - `actions`：`Action` 枚举，定义所有可触发的用户操作
//! - `keybindings`：按键到 `Action` 的映射表

pub mod state;
pub mod actions;
pub mod keybindings;

pub use state::AppState;
pub use actions::Action;
pub use keybindings::Keybindings;
