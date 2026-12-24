#![allow(dead_code)]

pub mod path_containment;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

pub const PG: &str = "10.10.10.0401";

/// Hand-written pack plans must name done-when (0447-05.03).
pub fn with_done_when(plan: &str) -> String {
    if plan.contains("done-when:") {
        plan.to_string()
    } else if plan.ends_with('\n') {
        format!("{plan}done-when: checks pass.\n")
    } else {
        format!("{plan}\ndone-when: checks pass.\n")
    }
}

fn legacy_jobs_to_v5(jobs: &str) -> String {
    if jobs.contains("why:") {
        return format!("{jobs}\n");
    }
    let mut out = String::new();
    for line in jobs.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Some((id, rest)) = line.split_once(':') else {
            out.push_str(line);
            out.push('\n');
            continue;
        };
        let id = id.trim();
        let rest = rest.trim();
        let (status, did) = if let Some(t) = rest.strip_prefix("need -") {
            ("need", t.trim())
        } else if let Some(t) = rest.strip_prefix("blocked -") {
            ("blocked", t.trim())
        } else if let Some(t) = rest.strip_prefix("done -") {
            ("done", t.trim())
        } else if let Some(t) = rest.strip_prefix("declined -") {
            ("declined", t.trim())
        } else if let Some(t) = rest.strip_prefix("partly-done -") {
            ("partly-done", t.trim())
        } else {
            ("done", rest)
        };
        out.push_str(&format!(
            "{id}:\n  why: test harness\n  status: {status}\n  did: {did}\n  issues: none\n"
        ));
    }
    out
}

pub struct Env {
    pub root: PathBuf,
}

impl Env {
    pub fn new(name: &str) -> Env {
        let root = std::env::temp_dir().join(format!("wf-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("game/src")).unwrap();
        let e = Env { root };
        e.git(&["init", "-q", "-b", "main"]);
        fs::write(e.root.join("game/src/a.rs"), "a = 1\n").unwrap();
        fs::write(e.root.join("game/src/b.rs"), "b = 1\n").unwrap();
        e.git(&["add", "."]);
        e.git(&["commit", "-q", "-m", "start"]);
        e
    }
    pub fn git(&self, args: &[&str]) -> String {
        // Pin identity and disable ambient commit.gpgsign (SSH agent flakes in long suites).
        let o = Command::new("git")
            .current_dir(self.root.join("game"))
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(o.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8_lossy(&o.stdout).trim().to_string()
    }
    /// Run wf; returns (ok, stdout + stderr).
    pub fn wf(&self, args: &[&str]) -> (bool, String) {
        self.wf_at(args, None)
    }
    /// Run wf; returns (exit_code, stdout + stderr). Pass 3 exit-code assertions.
    pub fn wf_code(&self, args: &[&str]) -> (i32, String) {
        let mut c = Command::new(env!("CARGO_BIN_EXE_workstation"));
        c.env("WF_ROOT", &self.root)
            .env("WORKSTATION_ROOT", &self.root)
            .args(args);
        let o = c.output().unwrap();
        (
            o.status.code().unwrap_or(1),
            format!(
                "{}{}",
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            ),
        )
    }
    pub fn wf_at(&self, args: &[&str], now: Option<u64>) -> (bool, String) {
        let mut c = Command::new(env!("CARGO_BIN_EXE_workstation"));
        // Pin both roots so an ambient WORKSTATION_ROOT=. cannot leak into the suite
        // (lib prefers WORKSTATION_ROOT over WF_ROOT).
        c.env("WF_ROOT", &self.root)
            .env("WORKSTATION_ROOT", &self.root)
            .args(args);
        if let Some(n) = now {
            c.env("WF_NOW", n.to_string());
        }
        let o = c.output().unwrap();
        (o.status.success(), format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
    }
    pub fn ok(&self, args: &[&str]) -> String {
        let (ok, out) = self.wf(args);
        // Trap 1: filed/dry-run check fail exits 5 after printing the report.
        let filed_check_fail = args.first().copied() == Some("check")
            && !ok
            && (out.contains("check FAIL") || out.contains(": fail"));
        assert!(ok || filed_check_fail, "wf {args:?} failed: {out}");
        out
    }
    pub fn no(&self, args: &[&str], want: &str) {
        let (ok, out) = self.wf(args);
        assert!(!ok, "wf {args:?} should be refused: {out}");
        assert!(out.contains(want), "wf {args:?}: expected '{want}' in: {out}");
    }
    /// Take the matching lockout the way a worker does, then release it. Callers keep using `ok` when they already hold.
    pub fn lock(&self, face: &str, who: &str) {
        self.ok(&["lockout", PG, face, "--reason", "work", "--as", who]);
    }
    pub fn unlock(&self, who: &str) {
        self.ok(&["release", PG, "--as", who]);
    }
    /// Release without asserting. For cleanup after a test left views unprinted on purpose
    /// (release then refuses "view files differ"). Catch 16 / reprint_failure.
    pub fn try_unlock(&self, who: &str) -> (bool, String) {
        self.wf(&["release", PG, "--as", who])
    }
    /// Lock, run one write, release. The page ends with no holder, as it did before 0423.
    ///
    /// Trap 1: a filed *failing* check exits 5 after writing the log. That is still a
    /// successful hold for tests that plant a fail on purpose (`checks: false`, etc.).
    pub fn held(&self, face: &str, who: &str, args: &[&str]) -> String {
        self.lock(face, who);
        let (ok, out) = self.wf(args);
        let (released, rout) = self.wf(&["release", PG, "--as", who]);
        let filed_check_fail = args.first().copied() == Some("check")
            && !ok
            && (out.contains("check FAIL") || out.contains(": fail"));
        assert!(
            ok || filed_check_fail,
            "wf {args:?} failed: {out}"
        );
        assert!(released, "wf release failed: {rout}");
        out
    }
    pub fn held_no(&self, face: &str, who: &str, args: &[&str], want: &str) {
        self.lock(face, who);
        self.no(args, want);
        self.unlock(who);
    }
    pub fn held_wf(&self, face: &str, who: &str, args: &[&str]) -> (bool, String) {
        self.lock(face, who);
        let got = self.wf(args);
        self.unlock(who);
        got
    }
    pub fn page(&self) -> PathBuf {
        self.root.join("pages").join(PG)
    }
    pub fn log(&self) -> String {
        fs::read_to_string(self.page().join("log.jsonl")).unwrap()
    }
    /// A page with person mat, prime pri, goals, a 01 card and a 06 note. No holder left.
    pub fn ready(name: &str) -> Env {
        let e = Env::new(name);
        e.ok(&["init-page", PG, "--title", "t", "--person", "mat", "--prime", "pri", "--grant", "src/", "--grant-ref", "t1", "--as", "mat"]);
        e.held("04", "pri", &["face-write", PG, "04", "--section", "goals", "--text", "a works", "--as", "pri"]);
        e.lock("01", "pri");
        e.ok(&["face-write", PG, "01", "--text", "Goal: a.\nDone when: checks pass.", "--as", "pri"]);
        e.ok(&["face-write", PG, "06", "--text", "read 04", "--as", "pri"]);
        e.unlock("pri");
        e
    }
    pub fn draft(&self, may: &str, checks: &str) {
        self.draft_jobs(may, checks, "w01: set a to 2");
    }
    pub fn draft_jobs(&self, may: &str, checks: &str, jobs: &str) {
        let f = self.root.join("pack.txt");
        fs::write(
            &f,
            format!(
                "repo: game\nstart: main\noutcome: a = 2\n{jobs}\nmay touch: {may}\nchecks: {checks}\nstop if: b must change\ndone-when: checks pass.\n"
            ),
        )
        .unwrap();
        self.held("04", "pri", &["draft", PG, "--file", f.to_str().unwrap(), "--as", "pri"]);
    }
    /// Prime issues a packed pass (0447-05.04).
    pub fn issue_pass(&self, nn: u32) {
        let n = nn.to_string();
        self.held("05", "pri", &["issue", PG, &n, "--as", "pri"]);
    }
    /// Draft, pack, claim pass 1 as bob. No holder left.
    pub fn open(&self, may: &str, checks: &str) {
        self.draft(may, checks);
        self.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
        self.issue_pass(1);
        self.held("05", "bob", &["claim", PG, "1", "--as", "bob"]);
    }
    /// The builder's work: branch, edit files, return file, commit. Returns the SHA.
    pub fn work(&self, nn: u32, edits: &[(&str, &str)], jobs: &str) -> String {
        let name = format!("{PG}.05.{nn:02}");
        let prompt = fs::read_to_string(self.page().join(format!("05.{nn:02}/PROMPT.md"))).unwrap();
        let hash = prompt.lines().find_map(|l| l.strip_prefix("Pack hash: ")).unwrap().split(' ').next().unwrap().to_string();
        self.git(&["checkout", "-q", "-B", &format!("pass/{name}"), "main"]);
        for (f, t) in edits {
            fs::write(self.root.join("game").join(f), t).unwrap();
        }
        fs::create_dir_all(self.root.join("game/.workshop/returns")).unwrap();
        let pack_md = fs::read_to_string(self.page().join(format!("05.{nn:02}/PACK.md"))).unwrap();
        // Why-first return shape for templates 5 and 6 (Pass 11 default).
        let ver5 = pack_md.contains("templates:   5") || pack_md.contains("templates:   6");
        let job_lines = if ver5 && !jobs.contains("why:") {
            legacy_jobs_to_v5(jobs)
        } else {
            format!("{jobs}\n")
        };
        let ret = if ver5 {
            format!(
                "pack: {hash}\ndone: set a\nchanged: modify src/a.rs\nnoticed: none\n{job_lines}pack review: none\nproof: tests\ndesign review: docs/AXIOMS.md and docs/DESIGN.md match\nnot done: none\nunprompted: none\noverflow: none\n"
            )
        } else {
            format!(
                "pack: {hash}\ndone: set a\nchanged: modify src/a.rs\nnoticed: none\n{job_lines}proof: tests\ndesign review: kit docs compared (test)\nnot done: none\nunprompted: none\noverflow: none\n"
            )
        };
        fs::write(self.root.join(format!("game/.workshop/returns/{name}.md")), ret).unwrap();
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", "work"]);
        let sha = self.git(&["rev-parse", "HEAD"]);
        self.git(&["checkout", "-q", "main"]);
        sha
    }
    pub fn ret(&self, nn: u32, sha: &str, who: &str) -> (bool, String) {
        let name = format!("{PG}.05.{nn:02}");
        let branch = format!("pass/{name}");
        let file = format!(".workshop/returns/{name}.md");
        let n = nn.to_string();
        let args = ["return", PG, &n, "--branch", &branch, "--commit", sha, "--file", &file, "--as", who];
        let (ok, out) = self.wf(&args);
        // Return does not release. A caller that already holds 05 keeps that hold.
        // An unlocked caller is told to lock first; take 05, run the return, then release.
        if ok || !out.contains("refused: lockout first") {
            return (ok, out);
        }
        self.held_wf("05", who, &args)
    }
    /// Run wf with a git config env override (this box sets core.quotePath=false via GIT_CONFIG_*).
    pub fn wf_git(&self, args: &[&str], key: &str, val: &str) -> (bool, String) {
        let mut c = Command::new(env!("CARGO_BIN_EXE_workstation"));
        c.env("WF_ROOT", &self.root)
            .env("GIT_CONFIG_COUNT", "1")
            .env("GIT_CONFIG_KEY_0", key)
            .env("GIT_CONFIG_VALUE_0", val)
            .args(args);
        let o = c.output().unwrap();
        (o.status.success(), format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
    }
    /// Pass `nn` from a 06 note to a passed close.
    #[allow(dead_code)]
    pub fn close_one(&self, nn: u32) {
        let n = nn.to_string();
        self.held("04", "pri", &["face-write", PG, "06", "--text", "read 04 and the last close", "--as", "pri"]);
        self.draft("src/a.rs", "cargo --version");
        self.held("05", "pri", &["pack", PG, &n, "--as", "pri"]);
        self.held("05", "pri", &["issue", PG, &n, "--as", "pri"]);
        self.held("05", "bob", &["claim", PG, &n, "--as", "bob"]);
        let sha = self.work(nn, &[("src/a.rs", &format!("a = {nn}\n"))], "w01: done - a");
        assert!(self.ret(nn, &sha, "bob").0);
        self.held("05", "cat", &["check", PG, &n, "--as", "cat"]);
        self.lock("05", "pri");
        self.ok(&["signoff", PG, &n, "--outcome", "passed", "--as", "pri"]);
        self.ok(&["close", PG, &n, "--as", "pri"]);
        self.unlock("pri");
    }
    /// A full pass up to a passing check. No holder left.
    pub fn checked(name: &str) -> Env {
        let e = Env::ready(name);
        e.open("src/a.rs", "cargo --version");
        let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a is 2");
        assert!(e.ret(1, &sha, "bob").0);
        e.held("05", "cat", &["check", PG, "1", "--as", "cat"]);
        e
    }
}

impl Drop for Env {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Seqs of log lines that match. `None` skips that filter.
/// A missing `kind` matches `Some("")`. A pass that is not a u32 matches only when `pass` is `None`.
pub fn entry_seqs(log: &str, kind: Option<&str>, pass: Option<u32>, face: Option<&str>) -> Vec<u64> {
    let mut out = Vec::new();
    for line in log.lines() {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else { continue };
        if let Some(k) = kind {
            if v.get("kind").and_then(|x| x.as_str()).unwrap_or("") != k {
                continue;
            }
        }
        if let Some(p) = pass {
            if v.get("data").and_then(|d| d.get("pass")).and_then(|x| x.as_u64()) != Some(u64::from(p)) {
                continue;
            }
        }
        if let Some(f) = face {
            if v.get("data").and_then(|d| d.get("face")).and_then(|x| x.as_str()).unwrap_or("") != f {
                continue;
            }
        }
        if let Some(seq) = v.get("seq").and_then(|x| x.as_u64()) {
            out.push(seq);
        }
    }
    out
}

/// Which face a live work event needs. `None` means the kind is not lockout-gated.
fn lock_face_for(kind: &str, data: &serde_json::Value) -> Option<&'static str> {
    match kind {
        "draft" => Some("04"),
        "pack" | "issue" | "claim" | "return" | "check" | "signoff" | "close" => Some("05"),
        "face" => match data.get("face").and_then(|v| v.as_str()) {
            Some("01") => Some("01"),
            Some("04") => Some("04"),
            Some("02") | Some("06") | Some("08") => Some("04"),
            _ => None,
        },
        _ => None,
    }
}

/// Append one live event. A locked kind records a lockout, the event, then a release,
/// through the same `Page::add` path the wf commands use. The page ends with no holder.
/// The 98-pass seed stays in-process: spawning wf once per event would blow the 10s bound
/// on `draft_refuses_a_99th_pass`, and that assertion stays.
pub fn add_held(p: &mut workstation::page::Page, actor: &str, role: &str, kind: &str, data: serde_json::Value) {
    if let Some(face) = lock_face_for(kind, &data) {
        p.add(actor, "worker", "lockout", serde_json::json!({"face": face, "reason": "work"})).unwrap();
        let seq = p.events.len() as u64;
        p.add(actor, role, kind, data).unwrap();
        p.add(actor, "worker", "release", serde_json::json!({"face": face, "lockout": seq})).unwrap();
    } else {
        p.add(actor, role, kind, data).unwrap();
    }
}

/// Closed passes written through the tool's own log append (Page::add), not 98 process runs.
pub fn seed_closed_passes(e: &Env, count: u32) {
    let mut p = workstation::page::Page::load(&e.page()).unwrap();
    for i in 1..=count {
        for (actor, role, kind, data) in closed_chain(i, "passed") {
            add_held(&mut p, actor, role, kind, data);
        }
    }
    workstation::reprint_views(&p).unwrap();
}

/// Every entry of one pass from draft to close, in the order the log rules need.
pub fn closed_chain(nn: u32, outcome: &str) -> Vec<(&'static str, &'static str, &'static str, serde_json::Value)> {
    vec![
        ("pri", "prime", "draft", serde_json::json!({"pass": nn, "fields": {}, "pins": {}})),
        ("pri", "prime", "pack", seed_pack(nn)),
        ("bob", "builder", "claim", serde_json::json!({"pass": nn})),
        ("bob", "builder", "return", serde_json::json!({"pass": nn, "commit": "ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12", "file": "f", "jobs": {}})),
        ("cat", "checker", "check", serde_json::json!({"pass": nn, "commit": "ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12", "verdict": "pass", "report": ""})),
        ("pri", "prime", "signoff", serde_json::json!({"pass": nn, "outcome": outcome, "cards": {}})),
        ("pri", "prime", "close", serde_json::json!({"pass": nn, "outcome": outcome})),
    ]
}

/// Pack entry for a seeded pass. Lives with closed_chain, which is the only harness caller.
pub fn seed_pack(nn: u32) -> serde_json::Value {
    serde_json::json!({"pass": nn, "pack_text": format!("pack {nn}\n"), "pack_hash": format!("{nn:064}"), "branch": format!("pass/{PG}.05.{nn:02}"),
        "return_file": format!(".workshop/returns/{PG}.05.{nn:02}.md"), "start": "0", "templates": "1", "sources": {}})
}
