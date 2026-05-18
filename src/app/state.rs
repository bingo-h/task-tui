//! 应用运行时状态。
//!
//! `AppState` 是整个应用的唯一数据源（single source of truth），
//! 所有 UI 渲染和事件处理都基于此结构体的当前值。

use std::collections::HashSet;
use crate::data::{DataStore, Task};
use crate::data::task::TaskStatus;

/// 当前拥有键盘焦点的 UI 面板。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FocusedPanel {
    /// 左侧项目树面板
    ProjectTree,
    /// 中间任务列表面板
    TaskList,
    /// 右侧任务详情面板
    TaskDetail,
}

/// 当前的输入模式。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputMode {
    /// 普通导航模式，快捷键生效
    Normal,
    /// 快速添加任务模式，所有字符进入输入缓冲区
    AddingTask,
    /// 过滤/搜索模式（预留）
    Filtering,
}

/// 应用的全部运行时状态。
pub struct AppState {
    /// 从磁盘加载的任务数据及衍生的项目树
    pub store: DataStore,

    /// 当前拥有键盘焦点的面板
    pub focus: FocusedPanel,

    /// 当前输入模式
    pub input_mode: InputMode,

    /// 项目树当前可见的节点路径列表（已展开的节点才显示子节点）
    pub visible_projects: Vec<String>,

    /// 项目列表中的光标位置（索引到 `visible_projects`）
    pub project_cursor: usize,

    /// 已展开的项目路径集合
    pub expanded_projects: HashSet<String>,

    /// 任务列表中当前可见任务的 UUID 列表
    pub visible_tasks: Vec<String>,

    /// 任务列表中的光标位置（索引到 `visible_tasks`）
    pub task_cursor: usize,

    /// 是否在任务列表中显示已完成的任务
    pub show_completed: bool,

    /// 是否在任务列表中包含子项目的任务
    pub include_subprojects: bool,

    /// 快速添加或过滤时的输入缓冲区
    pub input_buffer: String,

    /// 底部状态栏显示的提示信息（非致命）
    pub status_message: Option<String>,

    /// 设置为 true 时，事件循环在下一轮结束
    pub should_quit: bool,
}

impl AppState {
    /// 从已加载的数据仓库构造初始状态。
    ///
    /// 默认展开所有根项目，使树状结构开箱即用。
    pub fn new(store: DataStore) -> Self {
        let mut state = AppState {
            store,
            focus: FocusedPanel::ProjectTree,
            input_mode: InputMode::Normal,
            visible_projects: Vec::new(),
            project_cursor: 0,
            expanded_projects: HashSet::new(),
            visible_tasks: Vec::new(),
            task_cursor: 0,
            show_completed: false,
            include_subprojects: true,
            input_buffer: String::new(),
            status_message: None,
            should_quit: false,
        };
        // 默认展开所有根节点
        for root in &state.store.project_tree.roots.clone() {
            state.expanded_projects.insert(root.clone());
        }
        state.refresh_visible_projects();
        state.refresh_visible_tasks();
        state
    }

    // ── 项目树操作 ────────────────────────────────────────────────────────────

    /// 根据当前展开状态重新计算 `visible_projects`。
    ///
    /// 同时将 `project_cursor` 钳制在有效范围内。
    pub fn refresh_visible_projects(&mut self) {
        self.visible_projects = self.store.project_tree.flatten(&self.expanded_projects);
        if self.project_cursor >= self.visible_projects.len() {
            self.project_cursor = self.visible_projects.len().saturating_sub(1);
        }
    }

    /// 返回当前选中项目的完整路径（如 `"work.backend"`），未选中时返回 `None`。
    pub fn selected_project(&self) -> Option<&str> {
        self.visible_projects.get(self.project_cursor).map(|s| s.as_str())
    }

    /// 切换当前选中项目节点的展开/折叠状态，并刷新可见列表。
    pub fn toggle_project_expand(&mut self) {
        if let Some(path) = self.selected_project().map(|s| s.to_string()) {
            if self.expanded_projects.contains(&path) {
                self.expanded_projects.remove(&path);
            } else {
                self.expanded_projects.insert(path);
            }
            self.refresh_visible_projects();
        }
    }

    /// 将项目列表光标上移一格，并刷新任务列表。
    pub fn project_cursor_up(&mut self) {
        if self.project_cursor > 0 {
            self.project_cursor -= 1;
            self.refresh_visible_tasks();
        }
    }

    /// 将项目列表光标下移一格，并刷新任务列表。
    pub fn project_cursor_down(&mut self) {
        if self.project_cursor + 1 < self.visible_projects.len() {
            self.project_cursor += 1;
            self.refresh_visible_tasks();
        }
    }

    // ── 任务列表操作 ──────────────────────────────────────────────────────────

    /// 根据当前选中的项目和过滤条件重新计算 `visible_tasks`。
    ///
    /// 排序规则：逾期任务优先，其次按 urgency 降序。
    pub fn refresh_visible_tasks(&mut self) {
        let project = match self.selected_project() {
            Some(p) => p.to_string(),
            None => {
                self.visible_tasks.clear();
                return;
            }
        };

        let tasks = self.store.tasks_for_project(&project, self.include_subprojects);

        // 按状态过滤
        let mut filtered: Vec<&Task> = tasks.into_iter().filter(|t| {
            if self.show_completed {
                true
            } else {
                matches!(t.status, TaskStatus::Pending | TaskStatus::Waiting)
            }
        }).collect();

        // 排序：逾期优先，其次按 urgency 降序
        filtered.sort_by(|a, b| {
            b.is_overdue().cmp(&a.is_overdue())
                .then(b.urgency.partial_cmp(&a.urgency).unwrap_or(std::cmp::Ordering::Equal))
        });

        self.visible_tasks = filtered.iter().map(|t| t.uuid.clone()).collect();

        // 防止光标越界
        if self.task_cursor >= self.visible_tasks.len() {
            self.task_cursor = self.visible_tasks.len().saturating_sub(1);
        }
    }

    /// 将任务列表光标上移一格。
    pub fn task_cursor_up(&mut self) {
        if self.task_cursor > 0 {
            self.task_cursor -= 1;
        }
    }

    /// 将任务列表光标下移一格。
    pub fn task_cursor_down(&mut self) {
        if self.task_cursor + 1 < self.visible_tasks.len() {
            self.task_cursor += 1;
        }
    }

    /// 返回当前选中任务的 UUID，未选中时返回 `None`。
    pub fn selected_task_uuid(&self) -> Option<&str> {
        self.visible_tasks.get(self.task_cursor).map(|s| s.as_str())
    }

    /// 返回当前选中任务的引用，未选中时返回 `None`。
    pub fn selected_task(&self) -> Option<&Task> {
        let uuid = self.selected_task_uuid()?;
        self.store.tasks.iter().find(|t| t.uuid == uuid)
    }

    /// 按 UUID 查找任务，未找到时返回 `None`。
    pub fn task_by_uuid(&self, uuid: &str) -> Option<&Task> {
        self.store.tasks.iter().find(|t| t.uuid == uuid)
    }

    // ── 快速添加任务 ──────────────────────────────────────────────────────────

    /// 进入快速添加任务模式，清空输入缓冲区并显示提示信息。
    pub fn start_add_task(&mut self) {
        self.input_mode = InputMode::AddingTask;
        self.input_buffer.clear();
        self.status_message = Some("添加任务：输入描述，Enter 确认，Esc 取消".into());
    }

    /// 将输入缓冲区的内容提交为新任务，通过 `task add` 命令写入 Taskwarrior。
    ///
    /// 如果当前选中了某个项目，新任务会自动归属到该项目。
    /// 提交后重新加载数据并刷新视图。
    pub fn submit_add_task(&mut self) {
        let description = self.input_buffer.trim().to_string();
        if description.is_empty() {
            self.cancel_input();
            return;
        }

        // 构建 task add 命令参数
        let mut args = vec!["add".to_string()];
        if let Some(project) = self.selected_project() {
            args.push(format!("project:{}", project));
        }
        args.push(description.clone());

        match std::process::Command::new("task").args(&args).output() {
            Ok(output) if output.status.success() => {
                // 添加成功后重新加载数据，完成后立即清除消息恢复快捷键提示栏
                if let Err(e) = self.store.reload() {
                    self.status_message = Some(format!("重新加载失败：{}", e));
                } else {
                    self.status_message = None;
                }
                self.refresh_visible_projects();
                self.refresh_visible_tasks();
            }
            Ok(output) => {
                let err = String::from_utf8_lossy(&output.stderr);
                self.status_message = Some(format!("task add 失败：{}", err));
            }
            Err(e) => {
                self.status_message = Some(format!("无法执行 task：{}", e));
            }
        }

        self.cancel_input();
    }

    /// 向输入缓冲区追加一个字符。
    pub fn input_push(&mut self, c: char) {
        self.input_buffer.push(c);
    }

    /// 删除输入缓冲区中的最后一个字符。
    pub fn input_pop(&mut self) {
        self.input_buffer.pop();
    }

    /// 取消当前输入，清空缓冲区并退回普通模式。
    ///
    /// 同时清除状态栏消息，使底部立即恢复快捷键提示。
    pub fn cancel_input(&mut self) {
        self.input_mode = InputMode::Normal;
        self.input_buffer.clear();
        self.status_message = None;
    }

    // ── 其他操作 ──────────────────────────────────────────────────────────────

    /// 切换是否在任务列表中显示已完成的任务。
    pub fn toggle_show_completed(&mut self) {
        self.show_completed = !self.show_completed;
        self.refresh_visible_tasks();
    }

    /// 标记程序应在下一轮事件循环结束时退出。
    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    /// 从磁盘重新加载数据并刷新所有视图。
    pub fn reload(&mut self) {
        match self.store.reload() {
            Ok(()) => {
                self.refresh_visible_projects();
                self.refresh_visible_tasks();
                self.status_message = Some("数据已刷新".into());
            }
            Err(e) => {
                self.status_message = Some(format!("重新加载失败：{}", e));
            }
        }
    }
}
