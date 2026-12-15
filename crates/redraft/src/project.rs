use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LastCheck {
    pub result: String,
    pub findings: u32,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct RedraftState {
    pub last_check: Option<LastCheck>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectMeta {
    pub name: String,
}

pub struct Project {
    pub root: PathBuf,
}

impl Project {
    pub fn discover() -> Result<Self, String> {
        let mut dir = std::env::current_dir().map_err(|e| e.to_string())?;
        loop {
            if dir.join(".redraft").join("project.toml").is_file() {
                return Ok(Self { root: dir });
            }
            if !dir.pop() {
                break;
            }
        }
        Ok(Self {
            root: std::env::current_dir().map_err(|e| e.to_string())?,
        })
    }

    pub fn redraft_dir(&self) -> PathBuf {
        self.root.join(".redraft")
    }

    pub fn ws_log(&self) -> PathBuf {
        self.root.join(".ws/redraft/session.log")
    }

    pub fn draft_path(&self, n: &str) -> PathBuf {
        self.root.join(format!("draft-{n}.md"))
    }

    pub fn ensure_layout(&self, name: &str) -> Result<(), String> {
        fs::create_dir_all(self.redraft_dir()).map_err(|e| e.to_string())?;
        fs::create_dir_all(self.root.join(".ws/redraft")).map_err(|e| e.to_string())?;
        let meta_path = self.redraft_dir().join("project.toml");
        if !meta_path.is_file() {
            let meta = ProjectMeta {
                name: name.to_string(),
            };
            let body = format!("name = {:?}\n", meta.name);
            fs::write(&meta_path, body).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn load_meta(&self) -> Result<ProjectMeta, String> {
        let path = self.redraft_dir().join("project.toml");
        let raw = fs::read_to_string(&path).map_err(|_| {
            "missing .redraft/project.toml — run from a redraft project folder".to_string()
        })?;
        let name = raw
            .lines()
            .find(|l| l.starts_with("name"))
            .and_then(|l| l.split('=').nth(1))
            .map(|s| s.trim().trim_matches('"').to_string())
            .unwrap_or_else(|| "unknown".into());
        Ok(ProjectMeta { name })
    }

    pub fn load_state(&self) -> RedraftState {
        let path = self.redraft_dir().join("state.json");
        if path.is_file() {
            fs::read_to_string(&path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default()
        } else {
            RedraftState::default()
        }
    }

    pub fn save_state(&self, state: &RedraftState) -> Result<(), String> {
        let path = self.redraft_dir().join("state.json");
        fs::write(
            &path,
            serde_json::to_string_pretty(state).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())
    }

    pub fn log_line(&self, line: &str) {
        if let Ok(mut f) = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.ws_log())
        {
            let _ = writeln!(f, "{line}");
        }
    }

    pub fn emit(&self, line: &str) {
        println!("{line}");
        self.log_line(line);
    }

    pub fn draft_numbers_present(&self) -> Vec<String> {
        let mut nums = Vec::new();
        for ent in fs::read_dir(&self.root).into_iter().flatten().flatten() {
            let name = ent.file_name().to_string_lossy().to_string();
            if let Some(n) = name.strip_prefix("draft-").and_then(|s| s.strip_suffix(".md")) {
                nums.push(n.to_string());
            }
        }
        nums.sort();
        nums
    }

    pub fn count_open_notes(&self, draft: &str) -> Result<u32, String> {
        let path = self.draft_path(draft);
        let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let passages = crate::passage::parse_document(&text);
        let mut n = 0u32;
        for p in passages {
            for note in &p.notes {
                if matches!(note.state, crate::note::NoteState::Open) {
                    n += 1;
                }
            }
        }
        Ok(n)
    }
}

pub fn draft_label(n: &str) -> String {
    format!("{n:0>2}")
}