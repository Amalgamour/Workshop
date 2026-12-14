use super::levels::{self, LevelPick, Rule};
use super::task::{Status, Task};
use crate::log;
use serde_json::json;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

const EMBEDDED_RULES: &str = include_str!("../../demo/workstation/shop/level-rules.txt");

pub struct Shop {
    pub root: PathBuf,
    pub tasks: Vec<Task>,
    rules: Vec<Rule>,
    next_id: u32,
}

impl Shop {
    pub fn open(root: &Path) -> Result<Shop, String> {
        let shop = root.join("shop");
        fs::create_dir_all(shop.join("tasks")).map_err(|e| e.to_string())?;
        let rules_path = shop.join("level-rules.txt");
        if !rules_path.exists() {
            fs::write(&rules_path, EMBEDDED_RULES).map_err(|e| e.to_string())?;
        }
        let rules = levels::load_rules(&rules_path)?;
        let mut tasks = Vec::new();
        let mut next_id = 1u32;
        let dir = shop.join("tasks");
        if dir.is_dir() {
            let mut entries: Vec<_> = fs::read_dir(&dir)
                .map_err(|e| e.to_string())?
                .filter_map(|e| e.ok())
                .collect();
            entries.sort_by_key(|e| e.file_name());
            for e in entries {
                let p = e.path();
                if p.extension().and_then(|x| x.to_str()) != Some("json") {
                    continue;
                }
                let raw = fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
                let t: Task = serde_json::from_str(&raw)
                    .map_err(|e| format!("{}: {e}", p.display()))?;
                if let Some(n) = t.id.strip_prefix('t').and_then(|s| s.parse::<u32>().ok()) {
                    next_id = next_id.max(n + 1);
                }
                tasks.push(t);
            }
        }
        Ok(Shop {
            root: shop,
            tasks,
            rules,
            next_id,
        })
    }

    pub fn rules_path(&self) -> PathBuf {
        self.root.join("level-rules.txt")
    }

    pub fn ledger_path(&self) -> PathBuf {
        self.root.join("ledger.jsonl")
    }

    pub fn task_path(&self, id: &str) -> PathBuf {
        self.root.join("tasks").join(format!("{id}.json"))
    }

    fn append_ledger(&self, op: &str, data: serde_json::Value) -> Result<(), String> {
        let line = json!({
            "t": log::iso(log::now()),
            "op": op,
            "data": data,
        });
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.ledger_path())
            .map_err(|e| e.to_string())?;
        writeln!(f, "{line}").map_err(|e| e.to_string())?;
        Ok(())
    }

    fn write_task(&self, t: &Task) -> Result<(), String> {
        let p = self.task_path(&t.id);
        let s = serde_json::to_string_pretty(t).map_err(|e| e.to_string())? + "\n";
        fs::write(&p, s).map_err(|e| format!("{}: {e}", p.display()))
    }

    pub fn find(&self, id: &str) -> Option<usize> {
        let id = id.trim();
        self.tasks.iter().position(|t| t.id == id || t.id == format!("t{id}"))
    }

    pub fn get(&self, id: &str) -> Option<&Task> {
        self.find(id).map(|i| &self.tasks[i])
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut Task> {
        let i = self.find(id)?;
        Some(&mut self.tasks[i])
    }

    pub fn by_status(&self, st: Status) -> Vec<&Task> {
        self.tasks.iter().filter(|t| t.status == st).collect()
    }

    /// Create a task. If `manual` is Some, use those levels; else rule table / unsure.
    pub fn new_task(
        &mut self,
        title: &str,
        manual: Option<(u8, Option<u8>, Option<u8>)>,
    ) -> Result<Task, String> {
        let title = title.trim();
        if title.is_empty() {
            return Err("task title required".into());
        }
        let id = format!("t{:04}", self.next_id);
        self.next_id += 1;
        let now = log::iso(log::now());
        let (primary, second, third, reason, kind, source) = if let Some((p, s, t)) = manual {
            (
                p,
                s,
                t,
                "Set by hand (no matching rule, or override)".into(),
                "manual".into(),
                "manual".into(),
            )
        } else {
            match levels::pick_levels(title, &self.rules) {
                LevelPick::Matched(c) => (
                    c.primary,
                    c.second,
                    c.third,
                    c.reason,
                    c.kind,
                    c.source,
                ),
                LevelPick::Unsure => (
                    4,
                    Some(3),
                    Some(1),
                    "unsure, would ask level 3 then 1 — set by hand with: setlevel <id> <P> [S] [T]"
                        .into(),
                    "unsure".into(),
                    "unsure".into(),
                ),
            }
        };
        let task = Task {
            id: id.clone(),
            title: title.to_string(),
            status: Status::Open,
            assignee: String::new(),
            primary,
            second,
            third,
            reason,
            kind,
            level_source: source,
            created: now.clone(),
            updated: now,
            blocked_reason: String::new(),
        };
        self.write_task(&task)?;
        self.append_ledger(
            "create",
            json!({
                "id": task.id,
                "title": task.title,
                "primary": task.primary,
                "second": task.second,
                "third": task.third,
                "level_source": task.level_source,
            }),
        )?;
        self.tasks.push(task.clone());
        Ok(task)
    }

    pub fn set_levels(
        &mut self,
        id: &str,
        primary: u8,
        second: Option<u8>,
        third: Option<u8>,
    ) -> Result<(), String> {
        let t = self.get_mut(id).ok_or_else(|| format!("unknown task {id}"))?;
        t.primary = primary;
        t.second = second;
        t.third = third;
        t.level_source = "manual".into();
        t.kind = "manual".into();
        t.reason = "Set by hand".into();
        t.updated = log::iso(log::now());
        let snap = t.clone();
        self.write_task(&snap)?;
        self.append_ledger(
            "setlevel",
            json!({"id": snap.id, "primary": primary, "second": second, "third": third}),
        )?;
        Ok(())
    }

    pub fn assign(&mut self, id: &str, who: &str) -> Result<(), String> {
        let who = who.trim();
        if who.is_empty() {
            return Err("assignee required (script | procedure | <model> | Director)".into());
        }
        let t = self.get_mut(id).ok_or_else(|| format!("unknown task {id}"))?;
        t.assignee = who.to_string();
        if t.status == Status::Open {
            t.status = Status::Assigned;
        }
        t.updated = log::iso(log::now());
        let snap = t.clone();
        self.write_task(&snap)?;
        self.append_ledger("assign", json!({"id": snap.id, "who": who}))?;
        // SEAM-STEP2: dispatch to script / LM Studio / procedure here.
        Ok(())
    }

    pub fn set_status(&mut self, id: &str, status: Status, note: &str) -> Result<(), String> {
        let t = self.get_mut(id).ok_or_else(|| format!("unknown task {id}"))?;
        t.status = status;
        if status == Status::Blocked {
            t.blocked_reason = note.trim().to_string();
        }
        if status == Status::Done {
            t.blocked_reason.clear();
        }
        t.updated = log::iso(log::now());
        let snap = t.clone();
        self.write_task(&snap)?;
        self.append_ledger(
            "status",
            json!({
                "id": snap.id,
                "status": status.as_str(),
                "note": note.trim(),
            }),
        )?;
        // SEAM-STEP3: blocked → climb toward 0.
        Ok(())
    }
}
