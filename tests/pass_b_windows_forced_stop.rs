//! Pass B — forced-stop during `returns submit` must hit the log-ahead-of-index
//! window and still leave an openable gate (after Pass A recovery).
//!
//! Many trials from one prepared base. Kill with `Child::kill()` the instant the
//! log grows (no sleep) — on Windows that is TerminateProcess, not taskkill.
//! Classify each trial from disk **before** any `ws` command. Fail if zero
//! trials land log-ahead (so the test cannot pass by missing the window).

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_ws")
}

struct Run {
    status: i32,
    #[allow(dead_code)]
    json: Value,
    raw: String,
}

fn ws(root: &Path, args: &[&str]) -> Run {
    let o: Output = Command::new(bin())
        .current_dir(root)
        .env("WORKSTATION_ROOT", root)
        .args(args)
        .output()
        .expect("spawn ws");
    let stdout = String::from_utf8_lossy(&o.stdout).to_string();
    let stderr = String::from_utf8_lossy(&o.stderr).to_string();
    let raw = format!("{stdout}{stderr}");
    let status = o.status.code().unwrap_or(1);
    let json = serde_json::from_str(&stdout).unwrap_or(Value::Null);
    Run { status, json, raw }
}

static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn scratch(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "ws-passb-{tag}-{}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0),
        SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

fn copy_tree(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).unwrap();
    for e in fs::read_dir(src).unwrap() {
        let e = e.unwrap();
        let to = dst.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_tree(&e.path(), &to);
        } else {
            fs::copy(e.path(), &to).unwrap();
        }
    }
}

fn book(root: &Path) {
    let r = ws(
        root,
        &[
            "init",
            "--project-name",
            "passb-forced-stop",
            "--person",
            "codex-prime",
            "--prime",
            "codex-prime",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "init: {}", r.raw);
    for (id, caps) in [("grok-01", "builder"), ("claude-01", "checker")] {
        let r = ws(
            root,
            &[
                "workers",
                "register",
                "--id",
                id,
                "--model",
                "m",
                "--provider",
                "cli",
                "--capabilities",
                caps,
                "--as",
                "codex-prime",
                "--json",
            ],
        );
        assert_eq!(r.status, 0, "register {id}: {}", r.raw);
    }
}

fn issue_pull_blocked_file(root: &Path) -> String {
    let r = ws(
        root,
        &[
            "packs",
            "create",
            "--id",
            "A001",
            "--builder",
            "grok-01",
            "--checker",
            "claude-01",
            "--objective",
            "passb",
            "--reason",
            "forced stop",
            "--items",
            "w01:x",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "create: {}", r.raw);
    let r = ws(
        root,
        &["packs", "issue", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "issue: {}", r.raw);
    let r = ws(
        root,
        &["packs", "pull", "--id", "A001", "--as", "grok-01", "--json"],
    );
    assert_eq!(r.status, 0, "pull: {}", r.raw);

    let tip = root.join("workers/grok-01/assignment/A001/RETURN.json");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&tip).unwrap()).unwrap();
    body["disposition"] = json!("Blocked");
    body["explanation"] = json!("passb forced stop");
    let out = root.join("workers/grok-01/assignment/A001/RETURN-blocked.json");
    fs::write(&out, serde_json::to_string_pretty(&body).unwrap()).unwrap();
    out.strip_prefix(root)
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum TrialClass {
    Finished,
    StoppedBeforeLogWrite,
    LogAheadOfIndex,
    TornLastLine,
    Other,
}

impl TrialClass {
    fn as_str(self) -> &'static str {
        match self {
            TrialClass::Finished => "finished",
            TrialClass::StoppedBeforeLogWrite => "stopped_before_log_write",
            TrialClass::LogAheadOfIndex => "log_ahead_of_index",
            TrialClass::TornLastLine => "torn_last_line",
            TrialClass::Other => "other",
        }
    }
}

/// Classify from disk only — no `ws` process. Call before verify/rebuild/list.
fn classify_disk(root: &Path, size0: u64, finished: bool) -> TrialClass {
    if finished {
        return TrialClass::Finished;
    }
    let ev_path = root.join(".ws/gate/events.jsonl");
    let size = fs::metadata(&ev_path).map(|m| m.len()).unwrap_or(0);
    if size <= size0 {
        return TrialClass::StoppedBeforeLogWrite;
    }
    let raw = fs::read_to_string(&ev_path).unwrap_or_default();
    let lines: Vec<&str> = raw.lines().filter(|l| !l.trim().is_empty()).collect();
    let Some(last) = lines.last() else {
        return TrialClass::Other;
    };
    let Ok(ev) = serde_json::from_str::<Value>(last) else {
        return TrialClass::TornLastLine;
    };
    if ev.get("kind").and_then(|k| k.as_str()).unwrap_or("").is_empty()
        || ev.get("actor").and_then(|a| a.as_str()).is_none()
        || !ev.get("body").map(|b| b.is_object()).unwrap_or(false)
    {
        return TrialClass::TornLastLine;
    }
    let last_n = ev["n"].as_u64().unwrap_or(0);
    let log_next = last_n.saturating_add(1);
    let meta_raw = fs::read_to_string(root.join(".ws/gate/meta.json")).unwrap_or_default();
    let meta_next = serde_json::from_str::<Value>(&meta_raw)
        .ok()
        .and_then(|m| m["next_event"].as_u64())
        .unwrap_or(0);
    if meta_next > 0 && meta_next < log_next {
        TrialClass::LogAheadOfIndex
    } else {
        TrialClass::Other
    }
}

fn trial_count() -> usize {
    std::env::var("PASSB_TRIALS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(100)
}

/// Pass B: many on-log-change forced stops. Must hit log-ahead; those must still open.
#[test]
fn passb_forced_stop_during_submit_project_still_opens() {
    let base = scratch("base");
    book(&base);
    let ret_rel = issue_pull_blocked_file(&base);
    let size0 = fs::metadata(base.join(".ws/gate/events.jsonl"))
        .map(|m| m.len())
        .unwrap_or(0);

    let n_trials = trial_count();
    let mut counts: BTreeMap<TrialClass, usize> = BTreeMap::new();
    // B2: keep every trial snap (not only log_ahead) so empty-meta / other lock-ups are opened.
    let mut snaps: Vec<(TrialClass, PathBuf, Vec<u8>)> = Vec::new();
    let deadline_per = Duration::from_secs(5);

    for i in 0..n_trials {
        let trial = scratch(&format!("trial-{i}"));
        copy_tree(&base, &trial);

        let mut child = Command::new(bin())
            .current_dir(&trial)
            .env("WORKSTATION_ROOT", &trial)
            .args([
                "returns",
                "submit",
                "--id",
                "A001",
                "--disposition",
                "Blocked",
                "--file",
                &ret_rel,
                "--as",
                "grok-01",
                "--json",
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn submit");

        let ev_path = trial.join(".ws/gate/events.jsonl");
        let start = Instant::now();
        // Busy-wait until the log grows — no sleep (sweep.py on-log-change).
        while start.elapsed() < deadline_per {
            if fs::metadata(&ev_path).map(|m| m.len()).unwrap_or(0) > size0 {
                break;
            }
            if child.try_wait().ok().flatten().is_some() {
                break;
            }
        }

        let finished = child.try_wait().ok().flatten().is_some();
        if !finished {
            // Child::kill → TerminateProcess on Windows; SIGKILL on Unix.
            let _ = child.kill();
            let _ = child.wait();
        } else {
            let _ = child.wait();
        }

        let class = classify_disk(&trial, size0, finished);
        *counts.entry(class).or_insert(0) += 1;
        let ev_bytes = fs::read(&ev_path).unwrap_or_default();
        let snap = scratch(&format!("snap-{i}"));
        copy_tree(&trial, &snap);
        snaps.push((class, snap, ev_bytes));
    }

    let mut summary = String::new();
    summary.push_str(&format!("PASSB_TRIALS={n_trials} counts:\n"));
    for (k, v) in &counts {
        summary.push_str(&format!("  {:>4} {}\n", v, k.as_str()));
    }
    let ahead = *counts.get(&TrialClass::LogAheadOfIndex).unwrap_or(&0);
    summary.push_str(&format!("  log_ahead_of_index={ahead}\n"));
    // Visible on pass when CI uses --nocapture; also land on disk for -q runs.
    print!("{summary}");
    let _ = fs::write(
        std::env::temp_dir().join(format!("passb-counts-{}.txt", std::process::id())),
        &summary,
    );
    // libtest hides println under `cargo test -q` without --nocapture — propose
    // `cargo test --test pass_b_windows_forced_stop -- --nocapture` in the report.

    assert!(
        ahead > 0,
        "no trial landed with log ahead of index — test cannot prove the kill window was hit\n{summary}"
    );

    // B2: after sorting, open every trial. All must open except torn last line
    // (refuse + bytes unchanged). Catches empty-meta / other lock-ups that are not log_ahead.
    for (i, (class, snap, planted_ev)) in snaps.iter().enumerate() {
        let ev_path = snap.join(".ws/gate/events.jsonl");
        if *class == TrialClass::TornLastLine {
            let v = ws(snap, &["gate", "verify", "--json"]);
            assert_ne!(
                v.status, 0,
                "torn trial {i} must refuse open: {}\n{summary}",
                v.raw
            );
            assert_eq!(
                fs::read(&ev_path).unwrap_or_default(),
                *planted_ev,
                "torn trial {i}: refuse must leave every byte unchanged"
            );
            continue;
        }
        let v = ws(snap, &["gate", "verify", "--json"]);
        assert_eq!(
            v.status, 0,
            "trial {i} class={} must open after forced stop (verify): {}\n{summary}",
            class.as_str(),
            v.raw
        );
        let rb = ws(snap, &["gate", "rebuild", "--json"]);
        assert_eq!(
            rb.status, 0,
            "trial {i} class={} must rebuild: {}\n{summary}",
            class.as_str(),
            rb.raw
        );
    }
}

/// Pass B companion: SIM one-behind (whole line, old meta) opens after recovery.
#[test]
fn passb_sim_one_behind_opens_after_verify() {
    let root = scratch("sim");
    book(&root);
    let ret_rel = issue_pull_blocked_file(&root);
    let meta_path = root.join(".ws/gate/meta.json");
    let old_meta = fs::read_to_string(&meta_path).unwrap();
    let r = ws(
        &root,
        &[
            "returns",
            "submit",
            "--id",
            "A001",
            "--disposition",
            "Blocked",
            "--file",
            &ret_rel,
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "submit: {}", r.raw);
    fs::write(&meta_path, old_meta).unwrap();
    let v = ws(&root, &["gate", "verify", "--json"]);
    assert_eq!(v.status, 0, "SIM one-behind must open: {}", v.raw);
}
