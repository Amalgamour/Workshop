use crate::shop::levels::LEVELS_SHEET;
use crate::shop::{Shop, Status, Task};
use crossterm::event::KeyCode;
use std::fs;
use std::path::Path;

pub struct App {
    pub shop: Shop,
    pub input: String,
    pub status_line: String,
    pub detail: String,
    pub selected: Option<String>,
    pub quit: bool,
    pub mode: Mode,
}

#[derive(Clone, PartialEq, Eq)]
pub enum Mode {
    Command,
    /// After unsure new-task: waiting for setlevel values.
    SetLevelWait { id: String },
}

impl App {
    pub fn open(root: &Path) -> Result<App, String> {
        let shop = Shop::open(root)?;
        Ok(App {
            status_line: format!(
                "shop {} — type help | new <text> | quit",
                shop.root.display()
            ),
            shop,
            input: String::new(),
            detail: String::new(),
            selected: None,
            quit: false,
            mode: Mode::Command,
        })
    }

    pub fn on_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => {
                self.input.clear();
                self.mode = Mode::Command;
                self.status_line = "cleared".into();
            }
            KeyCode::Enter => {
                let line = self.input.trim().to_string();
                self.input.clear();
                if line.is_empty() {
                    return;
                }
                match self.mode.clone() {
                    Mode::Command => {
                        let msg = self.run_line(&line);
                        self.status_line = msg.lines().next().unwrap_or("").to_string();
                        if msg.lines().count() > 1 {
                            self.detail = msg;
                        }
                    }
                    Mode::SetLevelWait { id } => {
                        let msg = self.finish_setlevel(&id, &line);
                        self.status_line = msg;
                        self.mode = Mode::Command;
                    }
                }
            }
            KeyCode::Backspace => {
                self.input.pop();
            }
            KeyCode::Up => self.select_delta(-1),
            KeyCode::Down => self.select_delta(1),
            KeyCode::Left | KeyCode::Right => {}
            KeyCode::Char(c) => self.input.push(c),
            _ => {}
        }
    }

    fn select_delta(&mut self, delta: i32) {
        if self.shop.tasks.is_empty() {
            return;
        }
        let ids: Vec<String> = self.shop.tasks.iter().map(|t| t.id.clone()).collect();
        let cur = self
            .selected
            .as_ref()
            .and_then(|id| ids.iter().position(|x| x == id))
            .unwrap_or(0);
        let n = ids.len() as i32;
        let next = (cur as i32 + delta).rem_euclid(n) as usize;
        self.selected = Some(ids[next].clone());
        if let Some(t) = self.shop.get(&ids[next]) {
            self.detail = format_task(t);
        }
    }

    pub fn run_line(&mut self, line: &str) -> String {
        let mut parts = line.split_whitespace();
        let cmd = parts.next().unwrap_or("").to_lowercase();
        let rest: Vec<&str> = parts.collect();
        match cmd.as_str() {
            "quit" | "exit" | "q" => {
                self.quit = true;
                "bye".into()
            }
            "help" | "?" | "h" => HELP.to_string(),
            "level" | "levels" => match rest.first().copied() {
                Some("--list-kinds") | Some("kinds") => {
                    "Kinds appear in shop/level-rules.txt (K1–K16). Full face 04 list arrives when seated (IL-O11).\n".into()
                }
                Some(kind) => self.levels_kind(kind),
                None => format!(
                    "{LEVELS_SHEET}\nRules file: {}\n",
                    self.shop.rules_path().display()
                ),
            },
            "new" => {
                let title = rest.join(" ");
                if title.is_empty() {
                    return "usage: new <plain sentence>".into();
                }
                match self.shop.new_task(&title, None) {
                    Ok(t) => {
                        self.selected = Some(t.id.clone());
                        let mut msg = format!("created {} — {}\n{}\n", t.id, t.title, t.level_line());
                        if t.level_source == "unsure" {
                            msg.push_str(
                                "unsure, would ask level 3 then 1 (Steps 2–3).\nSet by hand: setlevel <id> <P> [S] [T]\nOr type levels now at the prompt.\n",
                            );
                            self.mode = Mode::SetLevelWait { id: t.id.clone() };
                            self.status_line =
                                format!("setlevel for {} — type e.g. 1 0   or 4 3 1", t.id);
                        }
                        self.detail = format_task(&t);
                        msg
                    }
                    Err(e) => e,
                }
            }
            "setlevel" => {
                if rest.len() < 2 {
                    return "usage: setlevel <id> <primary> [second] [third]".into();
                }
                self.finish_setlevel(rest[0], &rest[1..].join(" "))
            }
            "show" => {
                let id = rest.first().copied().unwrap_or("");
                if id.is_empty() {
                    return "usage: show <id>".into();
                }
                match self.shop.get(id) {
                    Some(t) => {
                        self.selected = Some(t.id.clone());
                        let s = format_task(t);
                        self.detail = s.clone();
                        s
                    }
                    None => format!("unknown task {id}"),
                }
            }
            "assign" => {
                if rest.len() < 2 {
                    return "usage: assign <id> <script|procedure|<model>|Director>\n(Step 1: label only — handoff is Step 2)".into();
                }
                match self.shop.assign(rest[0], &rest[1..].join(" ")) {
                    Ok(()) => {
                        let t = self.shop.get(rest[0]).unwrap();
                        self.detail = format_task(t);
                        format!(
                            "assigned {} → {} (label only; SEAM-STEP2)\n{}",
                            t.id,
                            t.assignee,
                            t.level_line()
                        )
                    }
                    Err(e) => e,
                }
            }
            "move" => {
                if rest.len() < 2 {
                    return "usage: move <id> <open|assigned|blocked|done>".into();
                }
                let Some(st) = Status::parse(rest[1]) else {
                    return "status must be open|assigned|blocked|done".into();
                };
                match self.shop.set_status(rest[0], st, "") {
                    Ok(()) => {
                        let t = self.shop.get(rest[0]).unwrap();
                        self.detail = format_task(t);
                        format!("{} → {}", t.id, t.status)
                    }
                    Err(e) => e,
                }
            }
            "block" => {
                if rest.is_empty() {
                    return "usage: block <id> [reason]".into();
                }
                let note = rest[1..].join(" ");
                match self.shop.set_status(rest[0], Status::Blocked, &note) {
                    Ok(()) => {
                        let t = self.shop.get(rest[0]).unwrap();
                        self.detail = format_task(t);
                        format!(
                            "{} blocked — {} (SEAM-STEP3: climb later)",
                            t.id,
                            if note.is_empty() { "(no reason)" } else { &note }
                        )
                    }
                    Err(e) => e,
                }
            }
            "close" | "done" => {
                if rest.is_empty() {
                    return "usage: close <id>".into();
                }
                match self.shop.set_status(rest[0], Status::Done, "") {
                    Ok(()) => {
                        let t = self.shop.get(rest[0]).unwrap();
                        self.detail = format_task(t);
                        format!("{} closed", t.id)
                    }
                    Err(e) => e,
                }
            }
            "list" | "board" => self.board_text(),
            "ledger" => self.ledger_tail(20),
            "walk" => {
                "Grammar walk is a separate mode. Exit the board (quit), then run:\n  workstation walk\n(from a worker folder with .ws/config.json).".into()
            }
            "climb" | "elevate" => {
                "climb / elevate = Step 3 (not built). Record stuck + climb toward 0 later.\nType `level` for the levels sheet.".into()
            }
            _ => format!("unknown command {cmd:?} — type help"),
        }
    }

    fn finish_setlevel(&mut self, id: &str, nums: &str) -> String {
        let parts: Vec<&str> = nums.split_whitespace().collect();
        if parts.is_empty() {
            return "usage: setlevel <id> <P> [S] [T]".into();
        }
        let Ok(p) = parts[0].parse::<u8>() else {
            return "primary must be 0–4".into();
        };
        if p > 4 {
            return "primary must be 0–4".into();
        }
        let s = parts.get(1).and_then(|x| parse_opt(x));
        let t = parts.get(2).and_then(|x| parse_opt(x));
        match self.shop.set_levels(id, p, s, t) {
            Ok(()) => {
                let task = self.shop.get(id).unwrap();
                self.detail = format_task(task);
                format!("{} levels set — {}", task.id, task.level_line())
            }
            Err(e) => e,
        }
    }

    fn levels_kind(&self, kind: &str) -> String {
        let k = kind.to_uppercase();
        let raw = fs::read_to_string(self.shop.rules_path()).unwrap_or_default();
        let mut hits = Vec::new();
        for line in raw.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let parts: Vec<_> = line.split('|').map(|s| s.trim()).collect();
            if parts.len() >= 6 && parts[4].eq_ignore_ascii_case(&k) {
                hits.push(format!(
                    "  rule {:?} → P{} S{} T{} — {}",
                    parts[0], parts[1], parts[2], parts[3], parts[5]
                ));
            }
        }
        if hits.is_empty() {
            format!("No rules for kind {k}. Edit {}\n", self.shop.rules_path().display())
        } else {
            format!("Kind {k} rules (from level-rules.txt):\n{}\n", hits.join("\n"))
        }
    }

    pub fn board_text(&self) -> String {
        let mut s = String::from("BOARD  open | assigned | blocked | done\n");
        for st in [Status::Open, Status::Assigned, Status::Blocked, Status::Done] {
            let col = self.shop.by_status(st);
            s.push_str(&format!("\n[{}]\n", st.as_str().to_uppercase()));
            if col.is_empty() {
                s.push_str("  (empty)\n");
            } else {
                for t in col {
                    let mark = if self.selected.as_deref() == Some(t.id.as_str()) {
                        ">"
                    } else {
                        " "
                    };
                    s.push_str(&format!(
                        "{mark} {}  {}  P{}  {}\n",
                        t.id,
                        t.status,
                        t.primary,
                        truncate(&t.title, 48)
                    ));
                }
            }
        }
        s
    }

    pub fn ledger_tail(&self, n: usize) -> String {
        let p = self.shop.ledger_path();
        let Ok(raw) = fs::read_to_string(&p) else {
            return format!("(no ledger yet at {})\n", p.display());
        };
        let lines: Vec<&str> = raw.lines().collect();
        let start = lines.len().saturating_sub(n);
        let mut s = format!("ledger {} (last {n})\n", p.display());
        for line in &lines[start..] {
            s.push_str(line);
            s.push('\n');
        }
        s
    }
}

fn parse_opt(s: &str) -> Option<u8> {
    if s == "-" || s == "—" {
        return None;
    }
    s.parse().ok().filter(|n| *n <= 4)
}

fn format_task(t: &Task) -> String {
    format!(
        "id: {}\ntitle: {}\nstatus: {}\nassignee: {}\nlevels: {}\nkind: {}\nsource: {}\nblocked: {}\ncreated: {}\nupdated: {}\nfile: shop/tasks/{}.json\n",
        t.id,
        t.title,
        t.status,
        if t.assignee.is_empty() { "(none)" } else { &t.assignee },
        t.level_line(),
        t.kind,
        t.level_source,
        if t.blocked_reason.is_empty() {
            "(none)"
        } else {
            &t.blocked_reason
        },
        t.created,
        t.updated,
        t.id,
    )
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let t: String = s.chars().take(max.saturating_sub(1)).collect();
        format!("{t}…")
    }
}

const HELP: &str = r#"workstation board — Step 1 (t918u guided TUI)

Keys
  type + Enter   run a command
  Up / Down      select task
  Esc            clear input
  Ctrl+C         quit

Commands
  new <sentence>              create task + level card (rule table)
  show <id>                   detail + level card
  assign <id> <who>           label: script | procedure | <model> | Director
  move <id> <status>          open | assigned | blocked | done
  block <id> [reason]         mark blocked
  close <id>                  mark done
  setlevel <id> <P> [S] [T]   set levels by hand (after unsure)
  level | levels              levels sheet + climb idea
  levels <kind>               rules for a kind (e.g. K7)
  list | board                reprint board
  ledger                      tail of shop/ledger.jsonl
  walk                        how to open grammar walk (separate)
  climb                       Step 3 placeholder
  help                        this screen
  quit                        exit

Files (Notepad-readable)
  shop/tasks/tNNNN.json
  shop/ledger.jsonl
  shop/level-rules.txt

Steps 2–3 (not built): handoff to script/model; blocked climb + level-0 popup.
"#;
