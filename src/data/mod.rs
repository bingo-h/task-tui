//! 数据层：读取并解析 Taskwarrior 的原始数据文件。
//!
//! Taskwarrior 将任务存储为逐行 JSON 格式，位于：
//!   `~/.local/share/task/pending.data`   — 待办和等待中的任务
//!   `~/.local/share/task/completed.data` — 已完成和已删除的任务
//!
//! 模块结构：
//! - `task`：Task 结构体及其衍生字段（urgency 分级、逾期判断等）
//! - `project`：从任务列表构建项目树，并聚合统计数据
//! - `parser`：`DataStore` — 实际读取文件并组装数据的入口

pub mod parser;
pub mod task;
pub mod project;

pub use parser::DataStore;
pub use task::{Task, TaskStatus, Priority};
pub use project::{ProjectNode, ProjectTree};
