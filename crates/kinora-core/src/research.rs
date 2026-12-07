use serde::{Deserialize, Serialize};

use crate::id::{PersonId, TaskId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    #[default]
    Open,
    InProgress,
    Done,
    Blocked,
}

impl TaskStatus {
    pub const ALL: [TaskStatus; 4] = [
        TaskStatus::Open,
        TaskStatus::InProgress,
        TaskStatus::Done,
        TaskStatus::Blocked,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::InProgress => "In progress",
            Self::Done => "Done",
            Self::Blocked => "Blocked",
        }
    }
}

/// A research question, to-do or proof task.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ResearchTask {
    pub id: TaskId,
    pub title: String,
    pub detail: String,
    pub person: Option<PersonId>,
    pub status: TaskStatus,
    pub priority: u8,
    /// Free-form due note, e.g. `2026-Q2`.
    pub due: String,
    pub created: String,
}

impl ResearchTask {
    pub fn new(id: impl Into<String>, title: &str) -> Self {
        Self {
            id: id.into(),
            title: title.trim().to_string(),
            created: crate::now_iso(),
            priority: 2,
            ..Self::default()
        }
    }
}
