//! 项目树构建与统计聚合。
//!
//! Taskwarrior 用点分隔字符串表示项目层级，例如：
//!   `"work.backend.api"`
//!   `"work.backend.auth"`
//!   `"personal"`
//!
//! 本模块将这些扁平字符串转换为可渲染的 `ProjectTree`，
//! 并将各节点的任务计数从叶节点向上聚合到根节点。

use std::collections::HashMap;
use std::cmp::Reverse;
use crate::data::task::{Task, TaskStatus};

/// 项目层级树中的单个节点。
#[derive(Debug, Clone)]
pub struct ProjectNode {
    /// 完整的点分隔路径，例如 `"work.backend"`
    pub full_path: String,

    /// 仅显示最后一段的名称，例如 `"backend"`
    pub name: String,

    /// 在树中的深度（根节点为 0）
    pub depth: usize,

    /// 直接子节点的完整路径列表（已按字母排序）
    pub children: Vec<String>,

    /// 此节点及所有后代节点的待办任务数量
    pub pending_count: usize,

    /// 此节点及所有后代节点的已完成任务数量
    pub completed_count: usize,

    /// 此节点及所有后代节点的等待中任务数量
    pub waiting_count: usize,

    /// 此节点及所有后代节点中逾期任务的数量
    pub overdue_count: usize,

    /// 此子树中所有待办任务里最近的截止日期
    pub nearest_due: Option<chrono::DateTime<chrono::Utc>>,
}

impl ProjectNode {
    /// 从完整路径创建一个空节点（计数均为 0）。
    fn new(full_path: &str) -> Self {
        let name  = full_path.split('.').last().unwrap_or(full_path).to_string();
        let depth = full_path.chars().filter(|&c| c == '.').count();
        ProjectNode {
            full_path: full_path.to_string(),
            name,
            depth,
            children: Vec::new(),
            pending_count:   0,
            completed_count: 0,
            waiting_count:   0,
            overdue_count:   0,
            nearest_due:     None,
        }
    }

    /// 返回所有状态的任务总数。
    pub fn total_count(&self) -> usize {
        self.pending_count + self.completed_count + self.waiting_count
    }

    /// 返回完成比例，范围 `0.0..=1.0`。
    ///
    /// 无任务时返回 `0.0`。
    pub fn completion_ratio(&self) -> f64 {
        let total = self.total_count();
        if total == 0 { 0.0 } else { self.completed_count as f64 / total as f64 }
    }
}

/// 完整的项目层级树。
///
/// 以 HashMap 存储所有节点（O(1) 查找），另维护一个有序的根节点列表用于渲染。
pub struct ProjectTree {
    /// 所有节点，以完整路径为键
    pub nodes: HashMap<String, ProjectNode>,

    /// 根级项目路径，按字母排序
    pub roots: Vec<String>,
}

impl ProjectTree {
    /// 从任务切片构建项目树。
    ///
    /// 构建步骤：
    /// 1. 为每个项目路径的所有前缀创建节点
    /// 2. 连接父子关系
    /// 3. 将任务计数聚合到对应的叶节点
    /// 4. 将计数从叶节点向上传播到根节点
    /// 5. 收集根节点列表
    pub fn build(tasks: &[Task]) -> Self {
        let mut nodes: HashMap<String, ProjectNode> = HashMap::new();

        // ── 步骤 1：为每个路径段创建节点 ────────────────────────────────────
        // 对于 "work.backend.api"，依次创建 "work"、"work.backend"、"work.backend.api"
        for task in tasks {
            let Some(project) = &task.project else { continue };
            let parts: Vec<&str> = project.split('.').collect();
            for i in 1..=parts.len() {
                let path = parts[..i].join(".");
                nodes.entry(path.clone()).or_insert_with(|| ProjectNode::new(&path));
            }
        }

        // ── 步骤 2：连接父子关系 ──────────────────────────────────────────────
        let paths: Vec<String> = nodes.keys().cloned().collect();
        for path in &paths {
            let parts: Vec<&str> = path.split('.').collect();
            if parts.len() < 2 { continue; }
            let parent_path = parts[..parts.len() - 1].join(".");
            if let Some(parent) = nodes.get_mut(&parent_path) {
                if !parent.children.contains(path) {
                    parent.children.push(path.clone());
                }
            }
        }
        // 子节点按字母排序，保证渲染顺序稳定
        for node in nodes.values_mut() {
            node.children.sort();
        }

        // ── 步骤 3：将任务计数聚合到精确匹配的项目节点 ───────────────────────
        for task in tasks {
            let Some(project) = &task.project else { continue };
            if let Some(node) = nodes.get_mut(project) {
                match task.status {
                    TaskStatus::Pending => {
                        node.pending_count += 1;
                        if task.is_overdue() { node.overdue_count += 1; }
                        if let Some(due) = task.due {
                            node.nearest_due = Some(match node.nearest_due {
                                Some(existing) => existing.min(due),
                                None => due,
                            });
                        }
                    }
                    TaskStatus::Completed => node.completed_count += 1,
                    TaskStatus::Waiting   => node.waiting_count   += 1,
                    _ => {}
                }
            }
        }

        // ── 步骤 4：从深到浅向上传播计数 ─────────────────────────────────────
        // 按深度从大到小排序，确保子节点在父节点之前处理
        let mut sorted_paths: Vec<String> = nodes.keys().cloned().collect();
        sorted_paths.sort_by_key(|p| Reverse(p.chars().filter(|&c| c == '.').count()));

        for path in &sorted_paths {
            let parts: Vec<&str> = path.split('.').collect();
            if parts.len() < 2 { continue; }
            let parent_path = parts[..parts.len() - 1].join(".");

            // 先克隆子节点数据，避免同时持有可变和不可变借用
            let (pending, completed, waiting, overdue, nearest_due) = {
                let node = &nodes[path];
                (node.pending_count, node.completed_count,
                 node.waiting_count, node.overdue_count, node.nearest_due)
            };

            if let Some(parent) = nodes.get_mut(&parent_path) {
                parent.pending_count   += pending;
                parent.completed_count += completed;
                parent.waiting_count   += waiting;
                parent.overdue_count   += overdue;
                if let Some(due) = nearest_due {
                    parent.nearest_due = Some(match parent.nearest_due {
                        Some(existing) => existing.min(due),
                        None => due,
                    });
                }
            }
        }

        // ── 步骤 5：收集根节点 ────────────────────────────────────────────────
        let mut roots: Vec<String> = nodes
            .keys()
            .filter(|p| !p.contains('.'))
            .cloned()
            .collect();
        roots.sort();

        ProjectTree { nodes, roots }
    }

    /// 将项目树按深度优先顺序展开为有序路径列表，用于列表渲染。
    ///
    /// 只有在 `expanded` 集合中的节点才会显示其子节点。
    ///
    /// # 参数
    /// - `expanded`：当前已展开的项目路径集合
    pub fn flatten(&self, expanded: &std::collections::HashSet<String>) -> Vec<String> {
        let mut result = Vec::new();
        for root in &self.roots {
            self.flatten_node(root, expanded, &mut result);
        }
        result
    }

    /// 递归展开单个节点及其子节点（仅当该节点已展开时）。
    fn flatten_node(
        &self,
        path: &str,
        expanded: &std::collections::HashSet<String>,
        result: &mut Vec<String>,
    ) {
        result.push(path.to_string());
        // 只有展开状态的节点才递归处理子节点
        if expanded.contains(path) {
            if let Some(node) = self.nodes.get(path) {
                for child in &node.children {
                    self.flatten_node(child, expanded, result);
                }
            }
        }
    }
}
