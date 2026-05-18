//! Taskwarrior 数据加载器。
//!
//! 通过调用 `task export` 命令获取任务数据（JSON 格式），
//! 与 taskwarrior-tui 的做法相同。
//!
//! 选择此方案的原因：
//! - `task export` 的 JSON 格式是 Taskwarrior 的公开稳定 API
//! - Taskwarrior 3.x 将存储后端改为 SQLite（taskchampion），
//!   其 schema 不是公开 API，官方不建议第三方直接读取
//! - 无需额外依赖，几百个任务的导出耗时通常不超过 100ms
//!
//! 写操作（添加、完成、删除）同样通过调用 `task` CLI 实现。

use anyhow::{Context, Result};
use crate::data::task::Task;
use crate::data::task::TaskStatus;
use crate::data::project::ProjectTree;

/// 中央数据仓库：持有所有已解析的任务和派生的项目树。
pub struct DataStore {
    /// 从 `task export` 获取的全部任务
    pub tasks: Vec<Task>,

    /// 从任务列表构建的项目层级树
    pub project_tree: ProjectTree,
}

impl DataStore {
    /// 调用 `task export` 加载所有任务。
    ///
    /// `task export` 默认导出所有状态的任务（pending、completed、deleted 等）。
    /// 若 `task` 命令不在 PATH 中，或退出码非零，返回错误。
    pub fn load() -> Result<Self> {
        let tasks = export_tasks()?;
        let project_tree = build_store(tasks)
            .context("构建项目树失败")?;
        Ok(project_tree)
    }

    /// 重新调用 `task export` 刷新数据。
    pub fn reload(&mut self) -> Result<()> {
        let tasks = export_tasks()?;
        let fresh = build_store(tasks)?;
        self.tasks        = fresh.tasks;
        self.project_tree = fresh.project_tree;
        Ok(())
    }

    /// 返回属于指定项目的任务列表。
    ///
    /// # 参数
    /// - `project_path`：项目完整路径，例如 `"work.backend"`
    /// - `include_subprojects`：若为 `true`，同时返回所有子项目的任务
    pub fn tasks_for_project<'a>(
        &'a self,
        project_path: &str,
        include_subprojects: bool,
    ) -> Vec<&'a Task> {
        self.tasks.iter().filter(|t| {
            match &t.project {
                None    => false,
                Some(p) => {
                    if include_subprojects {
                        // 精确匹配或路径前缀匹配
                        // 例如 "work.backend" 同时包含 "work.backend.api"
                        p == project_path
                            || p.starts_with(&format!("{}.", project_path))
                    } else {
                        p == project_path
                    }
                }
            }
        }).collect()
    }

    /// 返回没有项目归属的待办任务列表。
    pub fn unprojected_tasks(&self) -> Vec<&Task> {
        self.tasks.iter()
            .filter(|t| t.project.is_none() && t.status == TaskStatus::Pending)
            .collect()
    }
}

// ── 内部辅助函数 ──────────────────────────────────────────────────────────────

/// 调用 `task export` 并解析返回的 JSON 数组。
///
/// `task export` 输出格式为一个 JSON 数组，每个元素是一个任务对象。
/// 示例输出：
/// ```json
/// [{"uuid":"...","description":"...","status":"pending",...}, ...]
/// ```
fn export_tasks() -> Result<Vec<Task>> {
    let output = std::process::Command::new("task")
        .args(["export"])
        .output()
        .context("无法执行 task export，请确认 Taskwarrior 已安装且在 PATH 中")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("task export 失败：{}", stderr);
    }

    // task export 输出的是 JSON 数组
    let mut tasks: Vec<Task> = serde_json::from_slice(&output.stdout)
        .context("解析 task export JSON 失败")?;

    // 构建任务之间的父子层级关系
    build_task_hierarchy(&mut tasks);

    Ok(tasks)
}

/// 从任务列表构建 DataStore（含项目树）。
fn build_store(tasks: Vec<Task>) -> Result<DataStore> {
    let project_tree = ProjectTree::build(&tasks);
    Ok(DataStore { tasks, project_tree })
}

/// 通过 `depends` 字段构建任务之间的父子关系。
///
/// Taskwarrior 的 `depends` 存储"此任务依赖的任务 UUID 列表"，
/// 含义是：这些任务必须先完成，当前任务才能开始。
///
/// 我们将其倒转建立父子关系：
///   被依赖的任务 → 父任务（parent_uuid）
///   依赖它的任务 → 子任务（children）
///
/// 这样在 UI 中可以将子任务缩进显示在父任务下方。
fn build_task_hierarchy(tasks: &mut Vec<Task>) {
    // 构建 UUID → 索引的映射，O(1) 查找
    let uuid_to_idx: std::collections::HashMap<String, usize> = tasks
        .iter()
        .enumerate()
        .map(|(i, t)| (t.uuid.clone(), i))
        .collect();

    // 先收集所有依赖边，避免同时持有可变和不可变借用
    let edges: Vec<(usize, String)> = tasks
        .iter()
        .enumerate()
        .flat_map(|(child_idx, task)| {
            task.depends
                .iter()
                .map(move |dep_uuid| (child_idx, dep_uuid.clone()))
        })
        .collect();

    // 建立双向父子链接
    for (child_idx, dep_uuid) in edges {
        if let Some(&parent_idx) = uuid_to_idx.get(&dep_uuid) {
            let child_uuid = tasks[child_idx].uuid.clone();
            // 子任务记录其父任务 UUID
            tasks[child_idx].parent_uuid = Some(dep_uuid.clone());
            // 父任务记录其子任务 UUID（去重防止重复）
            if !tasks[parent_idx].children.contains(&child_uuid) {
                tasks[parent_idx].children.push(child_uuid);
            }
        }
    }
}
