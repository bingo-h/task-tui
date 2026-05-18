//! Task 数据结构，对应 Taskwarrior 的 JSON schema。
//!
//! 参考：https://taskwarrior.org/docs/design/task.html
//!
//! 只映射 UI 所需的字段；serde 默认忽略未知字段，不会因新版
//! Taskwarrior 增加字段而崩溃。

use chrono::{DateTime, NaiveDateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};

/// Taskwarrior 日期格式：`"20260518T043412Z"`（无连字符和冒号的紧凑 UTC 格式）。
///
/// chrono 默认支持标准 ISO 8601，不支持此紧凑格式，需要手动解析。
/// 此函数作为 serde 的自定义反序列化器使用。
fn deserialize_tw_datetime<'de, D>(deserializer: D) -> Result<Option<DateTime<Utc>>, D::Error>
where
    D: Deserializer<'de>,
{
    // 先反序列化为可选字符串
    let s: Option<String> = Option::deserialize(deserializer)?;
    match s {
        None => Ok(None),
        Some(s) => {
            // Taskwarrior 格式：YYYYMMDDTHHmmssZ
            NaiveDateTime::parse_from_str(&s, "%Y%m%dT%H%M%SZ")
                .map(|ndt| Some(ndt.and_utc()))
                .map_err(|e| serde::de::Error::custom(
                    format!("无法解析日期 {:?}：{}", s, e)
                ))
        }
    }
}

/// 任务的生命周期状态，与 Taskwarrior 的状态字段一一对应。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskStatus {
    /// 待办（正常显示）
    Pending,
    /// 已完成
    Completed,
    /// 已删除
    Deleted,
    /// 等待中（有 wait 日期，日期到达前不显示）
    Waiting,
    /// 循环任务模板
    Recurring,
}

impl TaskStatus {
    /// 返回状态的简短显示标签，用于 UI 的状态统计栏。
    pub fn label(&self) -> &'static str {
        match self {
            TaskStatus::Pending   => "pending",
            TaskStatus::Completed => "done",
            TaskStatus::Deleted   => "deleted",
            TaskStatus::Waiting   => "waiting",
            TaskStatus::Recurring => "recur",
        }
    }
}

/// 任务优先级。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Priority {
    /// 高优先级
    #[serde(rename = "H")]
    High,
    /// 中优先级
    #[serde(rename = "M")]
    Medium,
    /// 低优先级
    #[serde(rename = "L")]
    Low,
}

impl Priority {
    /// 返回优先级的单字母标签，用于任务列表中的徽章显示。
    pub fn label(&self) -> &'static str {
        match self {
            Priority::High   => "H",
            Priority::Medium => "M",
            Priority::Low    => "L",
        }
    }
}

/// 单个 Taskwarrior 任务，从其 JSON 表示解析而来。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    /// 全局唯一标识符，在 pending/completed 文件间保持稳定
    pub uuid: String,

    /// 任务描述文本
    pub description: String,

    /// 当前生命周期状态
    pub status: TaskStatus,

    /// 所属项目路径，使用点分隔层级，例如 `"work.backend.api"`
    #[serde(default)]
    pub project: Option<String>,

    /// 任务标签列表
    #[serde(default)]
    pub tags: Vec<String>,

    /// 可选的优先级
    #[serde(default)]
    pub priority: Option<Priority>,

    /// 截止日期
    #[serde(default, deserialize_with = "deserialize_tw_datetime")]
    pub due: Option<DateTime<Utc>>,

    /// 计划开始日期（在此日期前任务不显示）
    #[serde(default, deserialize_with = "deserialize_tw_datetime")]
    pub scheduled: Option<DateTime<Utc>>,

    /// 任务创建日期
    #[serde(default, deserialize_with = "deserialize_tw_datetime")]
    pub entry: Option<DateTime<Utc>>,

    /// 任务完成或删除的日期
    #[serde(default, deserialize_with = "deserialize_tw_datetime")]
    pub end: Option<DateTime<Utc>>,

    /// 此任务依赖的其他任务的 UUID 列表（这些任务必须先完成）
    #[serde(default)]
    pub depends: Vec<String>,

    /// Taskwarrior 计算的紧迫度分数
    #[serde(default)]
    pub urgency: f64,

    /// 父任务 UUID（在树构建时从 depends 字段派生，不存储在文件中）
    #[serde(skip)]
    pub parent_uuid: Option<String>,

    /// 子任务 UUID 列表（在树构建时派生，不存储在文件中）
    #[serde(skip)]
    pub children: Vec<String>,
}

impl Task {
    /// 判断此任务是否已逾期（截止日期早于当前时间且状态为待办）。
    pub fn is_overdue(&self) -> bool {
        if self.status != TaskStatus::Pending {
            return false;
        }
        self.due.map_or(false, |d| d < Utc::now())
    }

    /// 判断此任务是否在今日到期（截止时间在未来 24 小时内）。
    pub fn is_due_today(&self) -> bool {
        if self.status != TaskStatus::Pending {
            return false;
        }
        self.due.map_or(false, |d| {
            let delta = d.signed_duration_since(Utc::now());
            delta.num_hours() >= 0 && delta.num_hours() < 24
        })
    }

    /// 返回紧迫度等级，用于 UI 颜色编码。
    ///
    /// - `3`：逾期（红色加粗）
    /// - `2`：今日到期或 urgency ≥ 10（橙色）
    /// - `1`：urgency ≥ 5（黄色）
    /// - `0`：普通（默认色）
    pub fn urgency_level(&self) -> u8 {
        if self.is_overdue()   { return 3; }
        if self.is_due_today() { return 2; }
        match self.urgency as u32 {
            u if u >= 10 => 2,
            u if u >= 5  => 1,
            _            => 0,
        }
    }

    /// 返回显示在任务列表右侧的紧迫度徽章文字。
    ///
    /// 逾期显示 `"OVERDUE"`，今日到期显示 `"TODAY"`，
    /// 否则显示两位小数的 urgency 分数。
    pub fn urgency_badge(&self) -> String {
        if self.is_overdue()   { return "OVERDUE".to_string(); }
        if self.is_due_today() { return "TODAY".to_string();   }
        format!("{:.1}", self.urgency)
    }

    /// 返回项目路径的顶层名称（第一个点之前的部分）。
    ///
    /// 例如 `"work.backend.api"` → `"work"`。
    pub fn root_project(&self) -> Option<&str> {
        self.project.as_deref().map(|p| {
            p.split('.').next().unwrap_or(p)
        })
    }
}
