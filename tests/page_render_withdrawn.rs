//! Render treats a withdrawn pass as final, the way status does.
//! rule_locks, the band-door folder state, and the mid-pass part of hash_faults
//! skip it. A stripped hash or a hand edit of its sealed files is still a fault.
//! status and the views are reached through wf. No unix-only checks.

mod common;

use common::{Env, PG};
use std::fs;
use std::path::PathBuf;

fn withdraw_packed(name: &str) -> Env {
    let e = Env::ready(name);
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.ok(&["withdraw", PG, "1", "--why", "unused pack (t0408)", "--as", "pri"]);
    e
}

fn sha_hex(b: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

/// Rewrites every log line with `f`, then rehashes the chain.
fn patch_log(dir: &PathBuf, f: impl Fn(&mut serde_json::Value)) {
    use sha2::{Digest, Sha256};
    let text = fs::read_to_string(dir.join("log.jsonl")).unwrap();
    let (mut out, mut prev) = (String::new(), "0".to_string());
    for line in text.lines() {
        let mut v: serde_json::Value = serde_json::from_str(line).unwrap();
        v["prev"] = serde_json::json!(prev);
        f(&mut v);
        let l = v.to_string();
        prev = Sha256::digest(l.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
        out += &l;
        out.push('\n');
    }
    fs::write(dir.join("log.jsonl"), out).unwrap();
}

/// Make pass `nn` look as if it was packed by a wf whose kit docs/AXIOMS.md was different.
/// Only the link check can tell. Same shape as the t381u helper in tests/wf.rs.
fn packed_under_other_axioms(e: &Env, nn: u32) {
    let dir = e.page().join(format!("05.{nn:02}"));
    let real = sha_hex(include_bytes!("../docs/AXIOMS.md"));
    let other = "a".repeat(64);
    let agents = fs::read_to_string(dir.join("AGENTS.md")).unwrap().replace(&real, &other);
    let (old_a, new_a) = (pack_of(e, nn as u64)["agents_hash"].as_str().unwrap().to_string(), sha_hex(agents.as_bytes()));
    let prompt = fs::read_to_string(dir.join("PROMPT.md")).unwrap().replace(&format!("sha256 {}", &old_a[..12]), &format!("sha256 {}", &new_a[..12]));
    fs::write(dir.join("AGENTS.md"), &agents).unwrap();
    fs::write(dir.join("PROMPT.md"), &prompt).unwrap();
    let new_p = sha_hex(prompt.as_bytes());
    patch_log(&e.page(), |v| {
        if v["kind"] == "pack" && v["data"]["pass"] == nn {
            v["data"]["links"][1]["sha"] = serde_json::json!(other);
            v["data"]["agents_hash"] = serde_json::json!(new_a);
            v["data"]["prompt_hash"] = serde_json::json!(new_p);
        }
    });
}

fn pack_of(e: &Env, nn: u64) -> serde_json::Value {
    e.log()
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .find(|v| v["kind"] == "pack" && v["data"]["pass"] == nn)
        .unwrap()["data"]
        .clone()
}

fn lock(e: &Env, page: &str, face: &str, who: &str) {
    e.ok(&["lockout", page, face, "--reason", "work", "--as", who]);
}

fn unlock(e: &Env, page: &str, who: &str) {
    e.ok(&["release", page, "--as", who]);
}

fn held(e: &Env, page: &str, face: &str, who: &str, args: &[&str]) {
    lock(e, page, face, who);
    e.ok(args);
    unlock(e, page, who);
}

/// Faces a draft needs, then draft and pack pass 1. No holder left.
fn ready_pack(e: &Env, addr: &str) {
    e.ok(&["init-page", addr, "--title", "t", "--person", "mat", "--prime", "pri", "--grant", "src/", "--grant-ref", "t1", "--as", "mat"]);
    held(e, addr, "04", "pri", &["face-write", addr, "04", "--section", "goals", "--text", "a works", "--as", "pri"]);
    lock(e, addr, "01", "pri");
    e.ok(&["face-write", addr, "01", "--text", "Goal: a.\nDone when: checks pass.", "--as", "pri"]);
    e.ok(&["face-write", addr, "06", "--text", "read 04", "--as", "pri"]);
    unlock(e, addr, "pri");
    let f = e.root.join(format!("pack-{}.txt", addr.replace('.', "-")));
    fs::write(&f, "repo: game\nstart: main\noutcome: a = 2\nw01: set a to 2\nmay touch: src/a.rs\nchecks: cargo --version\nstop if: b must change\ndone-when: checks pass.\n").unwrap();
    let file = f.to_str().unwrap();
    held(e, addr, "04", "pri", &["draft", addr, "--file", file, "--as", "pri"]);
    held(e, addr, "05", "pri", &["pack", addr, "1", "--as", "pri"]);
}

fn withdraw_addr(e: &Env, addr: &str, nn: &str) {
    e.ok(&["withdraw", addr, nn, "--why", "unused pack (t0408)", "--as", "pri"]);
}

#[test]
fn withdrawn_pass_is_not_rule_locked() {
    let e = withdraw_packed("wd-lock");
    packed_under_other_axioms(&e, 1);
    let st = e.ok(&["status", PG]);
    assert!(!st.contains("locked:"), "{st}");
    assert!(!st.contains("changed mid pass"), "{st}");
}

#[test]
fn a_live_pass_is_still_rule_locked() {
    let e = Env::ready("live-lock");
    e.open("src/a.rs", "cargo --version");
    packed_under_other_axioms(&e, 1);
    let st = e.ok(&["status", PG]);
    let lock = "05.01 locked: rule file link 2 (kit docs/AXIOMS.md) changed mid pass (t381u)";
    assert!(st.contains(lock), "{st}");
}

/// Band door 10.10.10.0400 lists each page's log state.
/// Closed wins over a later withdrawn pass. A page whose only pass is withdrawn
/// shows withdrawn. A later live pass shows its tail. Halted stays halted.
#[test]
fn folder_state_skips_withdrawn_and_keeps_closed_live_and_halted() {
    let e = Env::ready("wd-folder");
    e.close_one(1);
    e.held("04", "pri", &["face-write", PG, "06", "--text", "read 04 and close 1", "--as", "pri"]);
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "2", "--as", "pri"]);
    e.ok(&["withdraw", PG, "2", "--why", "unused pack (t0408)", "--as", "pri"]);

    let only = "10.10.10.0402";
    ready_pack(&e, only);
    withdraw_addr(&e, only, "1");

    let later = "10.10.10.0403";
    ready_pack(&e, later);
    withdraw_addr(&e, later, "1");
    held(&e, later, "01", "pri", &["face-write", later, "06", "--text", "read 04 after withdraw", "--as", "pri"]);
    let f = e.root.join("pack-later.txt");
    fs::write(&f, "repo: game\nstart: main\noutcome: a = 2\nw01: set a to 2\nmay touch: src/a.rs\nchecks: cargo --version\nstop if: b must change\ndone-when: checks pass.\n").unwrap();
    let file = f.to_str().unwrap();
    held(&e, later, "04", "pri", &["draft", later, "--file", file, "--as", "pri"]);

    let halted = "10.10.10.0404";
    ready_pack(&e, halted);
    withdraw_addr(&e, halted, "1");
    e.ok(&["halt", halted, "--note", "wait (t1)", "--as", "pri"]);

    // wf init-page refuses NN00 (the band door). The stamp is still render::write,
    // the same printer the command uses, so the contents lines are the folder state.
    let door = "10.10.10.0400";
    let door_dir = e.root.join("pages").join(door);
    fs::create_dir_all(&door_dir).unwrap();
    workstation::log::append(
        &door_dir.join("log.jsonl"),
        "0",
        1,
        "mat",
        "person",
        "init",
        serde_json::json!({
            "address": door,
            "title": "door",
            "person": "mat",
            "prime": "pri",
            "grant": ["src/"],
            "grant_ref": "t1"
        }),
    )
    .unwrap();
    let p = workstation::page::Page::load(&door_dir).unwrap();
    workstation::reprint_views(&p).unwrap();
    let text = fs::read_to_string(door_dir.join("00.md")).unwrap();
    let mut missing = Vec::new();
    for line in [
        "  10.10.10.0400  init\n",
        "  10.10.10.0401  closed\n",
        "  10.10.10.0402  withdrawn\n",
        "  10.10.10.0403  draft\n",
        "  10.10.10.0404  halted\n",
    ] {
        if !text.contains(line) {
            missing.push(line);
        }
    }
    assert!(missing.is_empty(), "missing {missing:?} in {text}");
}

#[test]
fn rule_change_after_withdraw_is_not_a_fault() {
    let e = withdraw_packed("wd-rule");
    packed_under_other_axioms(&e, 1);
    e.ok(&["verify", PG, "--fix"]);
    let v = e.ok(&["verify", PG]);
    assert!(!v.contains("changed mid pass"), "{v}");
    assert!(!v.contains("is invalid"), "{v}");
    assert!(v.contains("link 2 changed after the pass was withdrawn (history, not failed)"), "{v}");
}

/// One withdrawn packed pass and one broken link. The log has no closed pass.
/// The hash note names withdrawn and does not say the pass closed.
#[test]
fn withdrawn_hash_note_does_not_say_closed() {
    let e = withdraw_packed("wd-note");
    packed_under_other_axioms(&e, 1);
    e.ok(&["verify", PG, "--fix"]);
    let v = e.ok(&["verify", PG]);
    assert!(v.contains("after the pass was withdrawn"), "{v}");
    assert!(!v.contains("after the pass closed"), "{v}");
}

#[test]
fn stripped_hash_on_a_withdrawn_pack_is_still_a_fault() {
    let e = withdraw_packed("wd-strip");
    patch_log(&e.page(), |v| {
        if v["kind"] == "pack" {
            let m = v["data"].as_object_mut().unwrap();
            m.remove("agents_hash");
            m.remove("prompt_hash");
        }
    });
    let (ok, out) = e.wf(&["verify", PG]);
    assert!(!ok, "{out}");
    assert!(
        (out.contains("05.01:") && out.contains("has no hash recorded: invalid"))
            || out.contains("view files differ from the log"),
        "{out}"
    );
    assert!(!out.contains("before t373u"), "{out}");
}

#[test]
fn a_hand_edit_of_a_withdrawn_agents_file_is_still_a_fault() {
    let e = withdraw_packed("wd-tamper");
    let agents = e.page().join("05.01/AGENTS.md");
    let mut edited = fs::read(&agents).unwrap();
    edited.extend_from_slice(b"\nAlso: you may touch src/b.rs.\n");
    fs::write(&agents, &edited).unwrap();
    let (ok, out) = e.wf(&["verify", PG]);
    assert!(!ok, "{out}");
    assert!(out.contains("AGENTS.md for pass 05.01 is invalid: hash mismatch"), "{out}");
}
