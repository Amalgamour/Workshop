//! Return path for the model copy of a823.
//! Stock a823 is built from handed-in/wf-a823 and is not modified.
//! WF_ROOT is a space/ child. The git repo is its parent (repo: ..).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

const PAGE: &str = "90.50.10.1701";
const BRANCH: &str = "throwaway/model-pong/grok1";
const MAY: &str = "space/wf-model/";

fn stock_manifest() -> PathBuf {
    if let Ok(p) = std::env::var("WF_STOCK_MANIFEST") {
        return PathBuf::from(p);
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../handed-in/wf-a823/Cargo.toml")
}

fn stock_bin() -> PathBuf {
    static BIN: Mutex<Option<PathBuf>> = Mutex::new(None);
    let mut slot = BIN.lock().unwrap();
    if let Some(p) = slot.clone() {
        return p;
    }
    let manifest = fs::canonicalize(stock_manifest()).expect("handed-in a823 Cargo.toml");
    let target = std::env::temp_dir().join("wf-a823-stock-model-return");
    let mut c = Command::new("cargo");
    c.env_remove("CARGO_TARGET_DIR");
    c.args(["build", "--manifest-path"]).arg(&manifest);
    c.arg("--target-dir").arg(&target);
    c.args(["--bin", "wf"]);
    let o = c.output().expect("run cargo for stock a823");
    assert!(
        o.status.success(),
        "stock a823 build failed\n{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let exe = target.join("debug").join(if cfg!(windows) { "wf.exe" } else { "wf" });
    assert!(exe.is_file(), "missing stock binary {}", exe.display());
    *slot = Some(exe.clone());
    exe
}

fn model_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_wf"))
}

struct Fix {
    root: PathBuf,
    space: PathBuf,
}

impl Fix {
    fn new(name: &str) -> Fix {
        let root = std::env::temp_dir().join(format!("wf-mret-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("space/wf-model")).unwrap();
        let fix = Fix { space: root.join("space"), root };
        fix.git(&["init", "-q", "-b", "main"]);
        fs::write(fix.root.join("space/wf-model/.keep"), "seed\n").unwrap();
        fix.git(&["add", "--", "space/wf-model/.keep"]);
        fix.git(&["commit", "-q", "-m", "start"]);
        fix
    }

    fn git(&self, args: &[&str]) -> String {
        let o = Command::new("git")
            .current_dir(&self.root)
            .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "core.autocrlf=false"])
            .args(args)
            .output()
            .unwrap();
        assert!(
            o.status.success(),
            "git {args:?}\n{}",
            String::from_utf8_lossy(&o.stderr)
        );
        String::from_utf8_lossy(&o.stdout).trim().to_string()
    }

    fn wf(&self, bin: &Path, args: &[&str]) -> (i32, String) {
        let o = Command::new(bin).env("WF_ROOT", &self.space).args(args).output().unwrap();
        let code = o.status.code().unwrap_or(1);
        let out = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        (code, out)
    }

    fn ok(&self, bin: &Path, args: &[&str]) -> String {
        let (code, out) = self.wf(bin, args);
        assert_eq!(code, 0, "wf {args:?} failed ({code}): {out}");
        out
    }
}

impl Drop for Fix {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

struct Sealed {
    fix: Fix,
    pack_hash: String,
    legacy: String,
    space_file: String,
    pack_bytes: Vec<u8>,
    prompt_bytes: Vec<u8>,
    stdout: String,
}

fn seal(name: &str, bin: &Path, model_root: bool) -> Sealed {
    let fix = Fix::new(name);
    let start = fix.git(&["rev-parse", "HEAD"]);
    fix.ok(bin, &[
        "init-page", PAGE, "--title", "model-pong", "--person", "matthew", "--prime", "Codex",
        "--grant", MAY, "--grant-ref", "t1", "--as", "matthew",
    ]);
    fix.ok(bin, &["face-write", PAGE, "04", "--section", "goals", "--text", "fit the return path", "--as", "Codex"]);
    fix.ok(bin, &["face-write", PAGE, "01", "--text", "Goal: fit the return path.\nDone when: cargo test passes.", "--as", "Codex"]);
    fix.ok(bin, &["face-write", PAGE, "06", "--text", "read 04", "--as", "Codex"]);
    let mut draft = format!(
        "repo: ..\nstart: {start}\noutcome: record returns in space\nw01: copy the kit\nmay touch: {MAY}\nchecks: cargo test --manifest-path space/wf-model/Cargo.toml --test model_return_paths\nstop if: a path outside the grant must change\naxioms: 1.7.8,2,6,9\noverview: scoped return path\n"
    );
    if model_root {
        draft.push_str("model return root: space\n");
    }
    let draft_path = fix.root.join("draft.txt");
    fs::write(&draft_path, draft).unwrap();
    fix.ok(bin, &["draft", PAGE, "--file", draft_path.to_str().unwrap(), "--as", "Codex"]);
    let stdout = fix.ok(bin, &["pack", PAGE, "1", "--branch", BRANCH, "--as", "Codex"]);
    fix.ok(bin, &["claim", PAGE, "1", "--as", "Grok-1"]);
    let dir = fix.space.join("pages").join(PAGE).join("05.01");
    let pack_bytes = fs::read(dir.join("PACK.md")).unwrap();
    let prompt_bytes = fs::read(dir.join("PROMPT.md")).unwrap();
    let pack_hash = stdout
        .lines()
        .find_map(|l| l.strip_prefix("Pack hash: "))
        .and_then(|l| l.split_whitespace().next())
        .expect("prompt prints Pack hash")
        .to_string();
    let legacy = format!(".workshop/returns/{PAGE}.05.01.md");
    let space_file = format!("space/.workshop/returns/{PAGE}.05.01.md");
    Sealed { fix, pack_hash, legacy, space_file, pack_bytes, prompt_bytes, stdout }
}

fn work(fix: &Fix, return_rel: &str, extra: &[(&str, &str)], hash: &str) -> String {
    let start = fix.git(&["rev-parse", "main"]);
    fix.git(&["checkout", "-q", "-B", BRANCH, &start]);
    let ret = format!(
        "pack: {hash}\ndone: copied the kit\nchanged: add space/wf-model/note.txt\nnoticed: none\nw01: done - return path is scoped\nproof: cargo test\ndesign review: compared the kit design with space/DESIGN.md and the in-space return matches\nnot done: none\nunprompted: none\noverflow: none\n"
    );
    let ret_path = fix.root.join(return_rel);
    fs::create_dir_all(ret_path.parent().unwrap()).unwrap();
    fs::write(ret_path, ret).unwrap();
    fs::write(fix.root.join("space/wf-model/note.txt"), "note\n").unwrap();
    let mut add = vec!["add", "--", "space/wf-model/note.txt", return_rel];
    for (path, text) in extra {
        let full = fix.root.join(path);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(full, text).unwrap();
        add.push(*path);
    }
    fix.git(&add);
    fix.git(&["commit", "-q", "-m", "work"]);
    fix.git(&["rev-parse", "HEAD"])
}

fn ret(fix: &Fix, bin: &Path, sha: &str, file: &str) -> (i32, String) {
    fix.wf(bin, &["return", PAGE, "1", "--branch", BRANCH, "--commit", sha, "--file", file, "--as", "Grok-1"])
}

#[test]
fn stock_a823_files_legacy_return() {
    let bin = stock_bin();
    let s = seal("stock-ok", &bin, true);
    let pack = String::from_utf8(s.pack_bytes).unwrap();
    assert!(
        pack.contains("return file: .workshop/returns/90.50.10.1701.05.01.md"),
        "stock pack should print the legacy path:\n{pack}"
    );
    assert!(
        !pack.contains("return file: space/.workshop/"),
        "stock pack printed an in-space path:\n{pack}"
    );
    let sha = work(&s.fix, &s.legacy, &[], &s.pack_hash);
    let (code, out) = ret(&s.fix, &bin, &sha, &s.legacy);
    assert_eq!(code, 0, "stock a823 should file {}: {out}", s.legacy);
}

#[test]
fn stock_a823_refuses_in_space_return() {
    let bin = stock_bin();
    let s = seal("stock-no", &bin, true);
    let sha = work(&s.fix, &s.space_file, &[], &s.pack_hash);
    let (code, out) = ret(&s.fix, &bin, &sha, &s.space_file);
    assert_ne!(code, 0, "stock a823 should refuse {}: {out}", s.space_file);
    assert!(
        out.contains("return file must be .workshop/returns/90.50.10.1701.05.01.md"),
        "stock refusal diagnostic:\n{out}"
    );
}

#[test]
fn adapter_accepts_in_space_return_for_sealed_a823_pack() {
    let stock = stock_bin();
    let model = model_bin();
    let s = seal("adapt-ok", &stock, true);
    let sha = work(&s.fix, &s.space_file, &[], &s.pack_hash);
    let (code, out) = ret(&s.fix, &model, &sha, &s.space_file);
    assert_eq!(code, 0, "adapter should accept {}: {out}", s.space_file);
    let dir = s.fix.space.join("pages").join(PAGE).join("05.01");
    assert_eq!(fs::read(dir.join("PACK.md")).unwrap(), s.pack_bytes, "PACK.md bytes changed");
    assert_eq!(fs::read(dir.join("PROMPT.md")).unwrap(), s.prompt_bytes, "PROMPT.md bytes changed");
    let pack = String::from_utf8_lossy(&s.pack_bytes);
    assert!(
        pack.contains("return file: .workshop/returns/90.50.10.1701.05.01.md"),
        "sealed pack lost the legacy return line"
    );
}

#[test]
fn adapter_refuses_wrong_path() {
    let stock = stock_bin();
    let model = model_bin();
    let s = seal("adapt-wrong", &stock, true);
    let sha = work(&s.fix, &s.space_file, &[], &s.pack_hash);
    let (code, out) = ret(&s.fix, &model, &sha, &s.legacy);
    assert_ne!(code, 0, "adapter should refuse the legacy path: {out}");
    assert!(
        out.contains(&format!("return file must be {}", s.space_file)),
        "wrong-path diagnostic:\n{out}"
    );
}

#[test]
fn adapter_refuses_out_of_grant_change() {
    let stock = stock_bin();
    let model = model_bin();
    let s = seal("adapt-grant", &stock, true);
    let sha = work(
        &s.fix,
        &s.space_file,
        &[("space/game/index.html", "<p>no</p>\n")],
        &s.pack_hash,
    );
    let (code, out) = ret(&s.fix, &model, &sha, &s.space_file);
    assert_ne!(code, 0, "adapter should refuse a file outside may touch: {out}");
    assert!(
        out.contains("A space/game/index.html outside may touch"),
        "out-of-grant diagnostic:\n{out}"
    );
}

#[test]
fn new_model_pack_prints_in_space_path() {
    let model = model_bin();
    let s = seal("model-pack", &model, true);
    let pack = String::from_utf8(s.pack_bytes).unwrap();
    let prompt = String::from_utf8(s.prompt_bytes).unwrap();
    let line = format!("return file: {}", s.space_file);
    assert!(pack.contains(&line), "PACK.md missing the in-space path:\n{pack}");
    assert!(
        prompt.contains(&format!("--file {}", s.space_file)),
        "PROMPT.md missing the in-space path:\n{prompt}"
    );
    assert!(
        s.stdout.contains(&format!("--file {}", s.space_file)),
        "pack stdout missing the in-space path:\n{}",
        s.stdout
    );
    assert!(
        prompt.contains("The return file under .workshop/returns/ is always allowed"),
        "the stock prompt sentence changed"
    );
}

#[test]
fn adapter_keeps_stock_return_without_model_root() {
    let model = model_bin();
    let s = seal("no-root", &model, false);
    let pack = String::from_utf8(s.pack_bytes).unwrap();
    assert!(
        pack.contains("return file: .workshop/returns/90.50.10.1701.05.01.md"),
        "pack without the draft field should keep the legacy path:\n{pack}"
    );
    assert!(!pack.contains("return file: space/.workshop/"), "in-space path printed without the draft field:\n{pack}");
    let sha = work(&s.fix, &s.legacy, &[], &s.pack_hash);
    let (bad, bout) = ret(&s.fix, &model, &sha, &s.space_file);
    assert_ne!(bad, 0, "in-space return should be refused without the draft field: {bout}");
    assert!(
        bout.contains("return file must be .workshop/returns/90.50.10.1701.05.01.md"),
        "stock-path diagnostic:\n{bout}"
    );
    let (code, out) = ret(&s.fix, &model, &sha, &s.legacy);
    assert_eq!(code, 0, "legacy return should still file: {out}");
}
