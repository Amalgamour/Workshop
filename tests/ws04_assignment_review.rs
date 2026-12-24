//! WS04 — assignment-review (L2 Clerk advisory) integration tests.
//!
//! Historical Worldcraft item-list observations are embedded as consts here.
//! Do not copy Worldcraft private review_queue.py or other private files.

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_ws")
}

struct Run {
    status: i32,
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
        "ws-ws04-{tag}-{}-{}-{}",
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

fn book(root: &Path) {
    let r = ws(
        root,
        &[
            "init",
            "--project-name",
            "ws04-assignment-review",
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

fn create_pack_items(root: &Path, id: &str, items: &str) {
    let r = ws(
        root,
        &[
            "packs",
            "create",
            "--id",
            id,
            "--builder",
            "grok-01",
            "--checker",
            "claude-01",
            "--objective",
            "ws04 assignment review",
            "--reason",
            "integration test",
            "--items",
            items,
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "create {id}: {}", r.raw);
}

fn items_csv(descs: &[&str]) -> String {
    descs
        .iter()
        .enumerate()
        .map(|(i, d)| format!("w{:02}:{d}", i + 1))
        .collect::<Vec<_>>()
        .join(",")
}

fn codes_of(adv: &Value) -> Vec<String> {
    adv["codes"]
        .as_array()
        .unwrap_or(&vec![])
        .iter()
        .filter_map(|c| c.as_str().map(|s| s.to_string()))
        .collect()
}

fn event_count(root: &Path) -> usize {
    let path = root.join(".ws/gate/events.jsonl");
    if !path.is_file() {
        return 0;
    }
    fs::read_to_string(&path)
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .count()
}

/// Snapshot every file under `.ws/gate` as relative-path → bytes.
fn snapshot_gate(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let gate = root.join(".ws/gate");
    let mut out = BTreeMap::new();
    fn walk(dir: &Path, base: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for ent in fs::read_dir(dir).unwrap() {
            let ent = ent.unwrap();
            let p = ent.path();
            if p.is_dir() {
                walk(&p, base, out);
            } else if p.is_file() {
                let rel = p
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, fs::read(&p).unwrap());
            }
        }
    }
    if gate.is_dir() {
        walk(&gate, &gate, &mut out);
    }
    out
}

// --- Historical observations (embedded; 0-index templates) -------------------

/// Four Worldcraft generic templates (0-index).
const TEMPLATES: [[&str; 3]; 4] = [
    [
        "Verify inputs and record expectations",
        "Build and challenge",
        "Return evidence and limitations",
    ],
    [
        "Verify baseline and expectations",
        "Correct and challenge",
        "Return evidence and limits",
    ],
    [
        "Verify pins and predictions",
        "Implement and challenge",
        "Return evidence and limits",
    ],
    [
        "Verify pins and predict",
        "Implement and challenge",
        "Return evidence and limits",
    ],
];

/// 23 historical assignments: (pack_id, 0-based template index).
/// Source map used 1-based template indices in JSON; converted here.
const HISTORICAL_23: &[(&str, usize)] = &[
    // stage-1b-01: B01A=1, B01T=1
    ("B01A", 0),
    ("B01T", 0),
    // stage-1b-02: B01C=1, B01D=1, B01R=1
    ("B01C", 0),
    ("B01D", 0),
    ("B01R", 0),
    // labs-27: L085..L088 =1
    ("L085", 0),
    ("L086", 0),
    ("L087", 0),
    ("L088", 0),
    // labs-28: L089,L090=1
    ("L089", 0),
    ("L090", 0),
    // labs-29: L091..L093=2
    ("L091", 1),
    ("L092", 1),
    ("L093", 1),
    // labs-30: L094..L099=3
    ("L094", 2),
    ("L095", 2),
    ("L096", 2),
    ("L097", 2),
    ("L098", 2),
    ("L099", 2),
    // stage-1b-03: B01F=4, B01V=4
    ("B01F", 3),
    ("B01V", 3),
    // labs-31: L100=4
    ("L100", 3),
];

// --- Tests -------------------------------------------------------------------

#[test]
fn ws04_replay_23_historical_item_lists() {
    assert_eq!(HISTORICAL_23.len(), 23, "expected exactly 23 historical rows");
    let root = scratch("hist23");
    book(&root);
    let mut ok = 0usize;
    for (id, tmpl) in HISTORICAL_23 {
        let items = items_csv(&TEMPLATES[*tmpl]);
        create_pack_items(&root, id, &items);
        let r = ws(&root, &["packs", "review", "--id", id, "--json"]);
        assert_eq!(r.status, 0, "review {id}: {}", r.raw);
        let adv = &r.json["data"]["assignment_review"];
        assert_eq!(adv["triggered"], true, "{id} should trigger: {}", r.json);
        let codes = codes_of(adv);
        assert!(
            codes.iter().any(|c| c == "short_list"),
            "{id} missing short_list: {codes:?}"
        );
        assert!(
            codes.iter().any(|c| c == "generic_workflow"),
            "{id} missing generic_workflow: {codes:?}"
        );
        assert_eq!(
            adv["host_evidence"], "unverified",
            "{id} host_evidence: {}",
            adv["host_evidence"]
        );
        ok += 1;
    }
    assert_eq!(ok, 23, "replayed {ok}/23");
}

#[test]
fn ws04_extra_cases() {
    let root = scratch("extra");
    book(&root);

    // (a) one-file spelling fix — short precise; may short_list; issue still ok.
    {
        let id = "X-SPELL";
        create_pack_items(
            &root,
            id,
            "w01:Fix the spelling of README title in docs/README.md",
        );
        let rev = ws(&root, &["packs", "review", "--id", id, "--json"]);
        assert_eq!(rev.status, 0, "{}", rev.raw);
        let adv = &rev.json["data"]["assignment_review"];
        // One item → short_list expected; issue must not be blocked.
        let codes = codes_of(adv);
        let _may_short = codes.iter().any(|c| c == "short_list");
        let iss = ws(
            &root,
            &["packs", "issue", "--id", id, "--as", "codex-prime", "--json"],
        );
        assert_eq!(iss.status, 0, "issue must stay exit 0: {}", iss.raw);
        assert_eq!(
            iss.json["data"]["assignment_review_blocked_issue"], false,
            "{}",
            iss.json
        );
    }

    // (b) short well-defined 3 specific items → short_list ok, issue ok.
    {
        let id = "X-SPEC3";
        create_pack_items(
            &root,
            id,
            &items_csv(&[
                "Add unit test for parse_items empty input",
                "Document the exit codes in README CLI section",
                "Rename helper scratch_tmp to scratch in tests",
            ]),
        );
        let rev = ws(&root, &["packs", "review", "--id", id, "--json"]);
        assert_eq!(rev.status, 0, "{}", rev.raw);
        let codes = codes_of(&rev.json["data"]["assignment_review"]);
        assert!(
            codes.iter().any(|c| c == "short_list"),
            "expected short_list: {codes:?}"
        );
        assert!(
            !codes.iter().any(|c| c == "generic_workflow"),
            "specific items must not be generic_workflow: {codes:?}"
        );
        let iss = ws(
            &root,
            &["packs", "issue", "--id", id, "--as", "codex-prime", "--json"],
        );
        assert_eq!(iss.status, 0, "issue ok: {}", iss.raw);
    }

    // (c) repeated six-item "Write output" → repeated_item.
    {
        let id = "X-REPEAT";
        let items = (1..=6)
            .map(|i| format!("w{i:02}:Write output"))
            .collect::<Vec<_>>()
            .join(",");
        create_pack_items(&root, id, &items);
        let rev = ws(&root, &["packs", "review", "--id", id, "--json"]);
        assert_eq!(rev.status, 0, "{}", rev.raw);
        let codes = codes_of(&rev.json["data"]["assignment_review"]);
        assert!(
            codes.iter().any(|c| c == "repeated_item"),
            "expected repeated_item: {codes:?}"
        );
        assert_eq!(rev.json["data"]["assignment_review"]["triggered"], true);
    }

    // (d) 4 specific + 3 generic (template0) → generic_workflow; not short_list.
    {
        let id = "X-LONG";
        let mut descs: Vec<&str> = vec![
            "Wire CLI flag --dry-run for packs create",
            "Add golden fixture for review JSON codes",
            "Update AGENTS.md with WS04 advisory note",
            "Record bench numbers in notes/ws04.md",
        ];
        descs.extend_from_slice(&TEMPLATES[0]);
        create_pack_items(&root, id, &items_csv(&descs));
        let rev = ws(&root, &["packs", "review", "--id", id, "--json"]);
        assert_eq!(rev.status, 0, "{}", rev.raw);
        let adv = &rev.json["data"]["assignment_review"];
        let codes = codes_of(adv);
        assert!(
            codes.iter().any(|c| c == "generic_workflow"),
            "expected generic_workflow: {codes:?}"
        );
        assert!(
            !codes.iter().any(|c| c == "short_list"),
            "7 items must not be short_list: {codes:?}"
        );
        assert_eq!(adv["item_count"], 7);
    }

    // (e) concrete geometry 4+ specific (+ conditional Blender host) → not short_list;
    //     host_evidence stays unverified.
    {
        let id = "X-GEOM";
        create_pack_items(
            &root,
            id,
            &items_csv(&[
                "Generate post mesh with sealed end caps",
                "Generate trunk cylinder matching ring order",
                "Reject open caps in the validation pass",
                "Verify ring order against the fixture set",
                "Conditional: run Blender host smoke test on the exported scene",
            ]),
        );
        let rev = ws(&root, &["packs", "review", "--id", id, "--json"]);
        assert_eq!(rev.status, 0, "{}", rev.raw);
        let adv = &rev.json["data"]["assignment_review"];
        let codes = codes_of(adv);
        assert!(
            !codes.iter().any(|c| c == "short_list"),
            "5 specific items should not be short_list: {codes:?}"
        );
        assert_eq!(
            adv["host_evidence"], "unverified",
            "Blender mention must not invent host proof: {}",
            adv
        );
        let blob = serde_json::to_string(adv).unwrap();
        assert!(
            !blob.contains("host_ok"),
            "must not invent host_ok: {blob}"
        );
        // Inspect on Draft embeds assignment_review.
        let insp = ws(&root, &["packs", "inspect", "--id", id, "--json"]);
        assert_eq!(insp.status, 0, "{}", insp.raw);
        assert_eq!(
            insp.json["data"]["assignment_review"]["host_evidence"],
            "unverified",
            "{}",
            insp.json
        );
    }
}

#[test]
fn ws04_view_is_read_only() {
    let root = scratch("readonly");
    book(&root);
    create_pack_items(&root, "RO01", &items_csv(&TEMPLATES[0]));

    let before = snapshot_gate(&root);
    let events_before = event_count(&root);
    assert!(!before.is_empty(), "gate should have files after create");

    let rev = ws(&root, &["packs", "review", "--id", "RO01", "--json"]);
    assert_eq!(rev.status, 0, "review: {}", rev.raw);
    assert_eq!(rev.json["data"]["read_only"], true, "{}", rev.json);

    let after_review = snapshot_gate(&root);
    assert_eq!(
        before, after_review,
        "packs review must not change any .ws/gate file bytes"
    );
    assert_eq!(
        event_count(&root),
        events_before,
        "packs review must not append events"
    );

    let val = ws(&root, &["packs", "validate", "--id", "RO01", "--json"]);
    assert_eq!(val.status, 0, "validate: {}", val.raw);
    assert_eq!(val.json["data"]["valid"], true, "{}", val.json);
    // Advisory may trigger; validate stays exit 0 when shape-ok.
    assert_eq!(
        val.json["data"]["assignment_review"]["triggered"],
        true,
        "{}",
        val.json
    );

    let after_validate = snapshot_gate(&root);
    assert_eq!(
        before, after_validate,
        "packs validate must not change any .ws/gate file bytes"
    );
    assert_eq!(
        event_count(&root),
        events_before,
        "packs validate must not append events"
    );
}

#[test]
fn ws04_changed_scope_asks_again() {
    let root = scratch("scope");
    book(&root);

    // Pack with short generic template0.
    create_pack_items(&root, "SCOPE1", &items_csv(&TEMPLATES[0]));
    let before = ws(&root, &["packs", "review", "--id", "SCOPE1", "--json"]);
    assert_eq!(before.status, 0, "{}", before.raw);
    let old_hash = before.json["data"]["pack_hash"]
        .as_str()
        .unwrap_or("")
        .to_string();
    assert!(!old_hash.is_empty());
    assert_eq!(
        before.json["data"]["assignment_review"]["ask_again"],
        true,
        "{}",
        before.json
    );

    let resp = ws(
        &root,
        &[
            "packs",
            "review-respond",
            "--id",
            "SCOPE1",
            "--decision",
            "retain",
            "--why",
            "keep for now; known short generic pattern",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(resp.status, 0, "review-respond: {}", resp.raw);
    let answered = ws(&root, &["packs", "review", "--id", "SCOPE1", "--json"]);
    assert_eq!(answered.status, 0, "{}", answered.raw);
    assert_eq!(
        answered.json["data"]["assignment_review"]["ask_again"],
        false,
        "answered same hash should not ask again: {}",
        answered.json
    );
    assert_eq!(
        answered.json["data"]["assignment_review"]["needs_fresh_review"],
        false,
        "{}",
        answered.json
    );

    // Mutate pack.create body: different short+generic items (still triggers) + new hash.
    // Keep advisory triggerable so needs_fresh_review / ask_again can assert true.
    let events_path = root.join(".ws/gate/events.jsonl");
    let raw = fs::read_to_string(&events_path).unwrap();
    let mut rewritten = Vec::new();
    let mut found = false;
    for line in raw.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let mut ev: Value = serde_json::from_str(line).unwrap();
        if ev["kind"] == "pack.create" && ev["body"]["id"] == "SCOPE1" {
            found = true;
            let new_items: Vec<Value> = TEMPLATES[3]
                .iter()
                .enumerate()
                .map(|(i, d)| {
                    json!({
                        "id": format!("w{:02}", i + 1),
                        "description": d,
                    })
                })
                .collect();
            ev["body"]["items"] = json!(new_items);
            ev["body"]["pack_hash"] = json!("deadbeef");
        }
        rewritten.push(serde_json::to_string(&ev).unwrap());
    }
    assert!(found, "pack.create for SCOPE1 not found in events.jsonl");
    fs::write(&events_path, rewritten.join("\n") + "\n").unwrap();

    let reb = ws(&root, &["gate", "rebuild", "--json"]);
    assert_eq!(reb.status, 0, "gate rebuild: {}", reb.raw);

    let fresh = ws(&root, &["packs", "review", "--id", "SCOPE1", "--json"]);
    assert_eq!(fresh.status, 0, "review after scope change: {}", fresh.raw);
    let adv = &fresh.json["data"]["assignment_review"];
    assert_eq!(
        fresh.json["data"]["pack_hash"], "deadbeef",
        "rebuilt pack_hash: {}",
        fresh.json
    );
    assert_eq!(adv["triggered"], true, "mutated items should still trigger: {adv}");
    assert_eq!(
        adv["needs_fresh_review"], true,
        "answered hash != current → needs_fresh_review: {adv}"
    );
    assert_eq!(
        adv["ask_again"], true,
        "scope change must ask again: {adv}"
    );
    let answered_hash = adv["answered"]["pack_hash"].as_str().unwrap_or("");
    assert_ne!(
        answered_hash, "deadbeef",
        "prior answer must pin old hash, got {answered_hash}"
    );
}

#[test]
fn ws04_unattended_never_blocked() {
    let root = scratch("unattended");
    book(&root);
    create_pack_items(&root, "U01", &items_csv(&TEMPLATES[0]));

    // validate / review: no --as required.
    let val = ws(&root, &["packs", "validate", "--id", "U01", "--json"]);
    assert_eq!(val.status, 0, "validate exit 0: {}", val.raw);
    assert_eq!(val.json["data"]["valid"], true, "{}", val.json);
    assert_eq!(
        val.json["data"]["assignment_review"]["triggered"],
        true,
        "advisory may fire but must not fail validate: {}",
        val.json
    );

    let rev = ws(&root, &["packs", "review", "--id", "U01", "--json"]);
    assert_eq!(rev.status, 0, "review exit 0 (no --as): {}", rev.raw);

    let iss = ws(
        &root,
        &["packs", "issue", "--id", "U01", "--as", "codex-prime", "--json"],
    );
    assert_eq!(iss.status, 0, "issue never blocked by advisory: {}", iss.raw);
    assert_eq!(
        iss.json["data"]["assignment_review_blocked_issue"], false,
        "{}",
        iss.json
    );
}

#[test]
fn ws04_host_evidence_stays_unverified() {
    let root = scratch("host");
    book(&root);
    create_pack_items(
        &root,
        "H01",
        &items_csv(&[
            "Export the scene for local preview",
            "Run Blender host smoke test on workers/grok-01/out.blend",
            "Capture a screenshot of the viewport",
        ]),
    );
    let rev = ws(&root, &["packs", "review", "--id", "H01", "--json"]);
    assert_eq!(rev.status, 0, "{}", rev.raw);
    let adv = &rev.json["data"]["assignment_review"];
    assert_eq!(
        adv["host_evidence"], "unverified",
        "L2 must never invent host verification: {adv}"
    );
    let dump = serde_json::to_string_pretty(adv).unwrap();
    assert!(
        !dump.contains("host_ok"),
        "no code path may invent host_ok: {dump}"
    );
    assert!(
        !dump.to_ascii_lowercase().contains("\"verified\""),
        "host_evidence must stay unverified: {dump}"
    );
}

fn count_kind(root: &Path, kind: &str) -> usize {
    let raw = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap_or_default();
    let needle = format!("\"kind\":\"{kind}\"");
    raw.matches(&needle).count()
}

/// Gaps finish: review-respond writes exactly one pack.assignment_review event.
#[test]
fn ws04_review_respond_writes_exactly_one_event() {
    let root = scratch("one-ev");
    book(&root);
    create_pack_items(&root, "E01", &items_csv(&TEMPLATES[0]));
    assert_eq!(count_kind(&root, "pack.assignment_review"), 0);

    let resp = ws(
        &root,
        &[
            "packs",
            "review-respond",
            "--id",
            "E01",
            "--decision",
            "retain",
            "--why",
            "looked; keep short list",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(resp.status, 0, "review-respond: {}", resp.raw);
    assert_eq!(
        count_kind(&root, "pack.assignment_review"),
        1,
        "exactly one pack.assignment_review after one respond"
    );
    assert_eq!(
        resp.json["data"]["assignment_review"]["answered"]["decision"],
        "retain",
        "{}",
        resp.json
    );
}

/// Gaps finish: a second packs review leaves the whole gate folder unchanged.
#[test]
fn ws04_second_review_leaves_gate_unchanged() {
    let root = scratch("second-rev");
    book(&root);
    create_pack_items(&root, "S01", &items_csv(&TEMPLATES[0]));

    let first = ws(&root, &["packs", "review", "--id", "S01", "--json"]);
    assert_eq!(first.status, 0, "first review: {}", first.raw);
    assert_eq!(first.json["data"]["assignment_review"]["triggered"], true);

    let after_first = snapshot_gate(&root);
    assert!(!after_first.is_empty());

    let second = ws(&root, &["packs", "review", "--id", "S01", "--json"]);
    assert_eq!(second.status, 0, "second review: {}", second.raw);

    let after_second = snapshot_gate(&root);
    assert_eq!(
        after_first, after_second,
        "second packs review must leave every .ws/gate file byte unchanged"
    );
}

/// Gaps finish: plain-text session show-assignment shows reminder wording + item descriptions.
#[test]
fn ws04_show_assignment_surfaces_advisory_and_descriptions() {
    use workstation::prompt::VecPrompt;
    use workstation::session::{run_with, SessionOpts};

    let root = scratch("tui-adv");
    book(&root);
    create_pack_items(
        &root,
        "TUI1",
        &items_csv(&[
            "Verify pins and predict",
            "Implement and challenge",
            "Return evidence and limits",
        ]),
    );

    let lines = vec![
        "yes".to_string(),
        "no".to_string(),
        "show assignment TUI1".to_string(),
        "quit".to_string(),
    ];
    let mut pr = VecPrompt::new(lines);
    run_with(&root, SessionOpts::default(), &mut pr).expect("session");
    let out = pr.out.join("\n");
    let low = out.to_ascii_lowercase();

    assert!(out.contains("TUI1"), "must name the pack: {out}");
    assert!(
        out.contains("Verify pins and predict")
            && out.contains("Implement and challenge")
            && out.contains("Return evidence and limits"),
        "must show item descriptions (not blank): {out}"
    );
    assert!(
        low.contains("assignment review") || low.contains("short list") || low.contains("near view"),
        "must surface L2 reminder wording: {out}"
    );
    assert!(
        low.contains("near") && low.contains("far"),
        "must include near/far prompts: {out}"
    );
}
