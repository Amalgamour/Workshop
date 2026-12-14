use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Open,
    Assigned,
    Blocked,
    Done,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Open => "open",
            Status::Assigned => "assigned",
            Status::Blocked => "blocked",
            Status::Done => "done",
        }
    }

    pub fn parse(s: &str) -> Option<Status> {
        match s.trim().to_lowercase().as_str() {
            "open" => Some(Status::Open),
            "assigned" | "assign" => Some(Status::Assigned),
            "blocked" | "block" => Some(Status::Blocked),
            "done" | "close" | "closed" => Some(Status::Done),
            _ => None,
        }
    }
}

impl std::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub status: Status,
    #[serde(default)]
    pub assignee: String,
    pub primary: u8,
    pub second: Option<u8>,
    pub third: Option<u8>,
    pub reason: String,
    #[serde(default)]
    pub kind: String,
    /// How the level card was chosen: `rule:<pattern>`, `manual`, or `unsure`.
    #[serde(default)]
    pub level_source: String,
    pub created: String,
    #[serde(default)]
    pub updated: String,
    #[serde(default)]
    pub blocked_reason: String,
}

impl Task {
    pub fn level_line(&self) -> String {
        let s2 = self
            .second
            .map(|n| n.to_string())
            .unwrap_or_else(|| "—".into());
        let s3 = self
            .third
            .map(|n| n.to_string())
            .unwrap_or_else(|| "—".into());
        format!(
            "P{} / S{} / T{}  ({})  {}",
            self.primary, s2, s3, self.kind, self.reason
        )
    }
}
