//! The few git reads wf needs. Runs the `git` command; no library.

use crate::chars::escape_line as esc;
use crate::log::Res;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn git(repo: &Path, args: &[&str]) -> Res<String> {
    git_cmd(repo, None, args)
}

/// Like [`git`], but sets `user.name` / `user.email` for this process only.
/// Needed on clean CI images (GHA) where merge/commit otherwise fail with
/// "Committer identity unknown" and get misread as a content merge conflict.
pub fn git_as(repo: &Path, worker: &str, args: &[&str]) -> Res<String> {
    git_cmd(repo, Some(worker), args)
}

fn git_cmd(repo: &Path, worker: Option<&str>, args: &[&str]) -> Res<String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(repo);
    if let Some(who) = worker {
        let email = worker_email(who);
        cmd.arg("-c").arg(format!("user.name={who}"));
        cmd.arg("-c").arg(format!("user.email={email}"));
    }
    let out = cmd
        .args(args)
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim_end().to_string())
    } else {
        Err(format!(
            "git {}: {}",
            esc(&args.join(" ")),
            esc(String::from_utf8_lossy(&out.stderr).trim())
        ))
    }
}

/// Plain error text from git (for worker-facing messages; no escape_line).
pub fn git_plain_err(repo: &Path, worker: Option<&str>, args: &[&str]) -> String {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(repo);
    if let Some(who) = worker {
        let email = worker_email(who);
        cmd.arg("-c").arg(format!("user.name={who}"));
        cmd.arg("-c").arg(format!("user.email={email}"));
    }
    let out = cmd.args(args).output();
    match out {
        Ok(o) if o.status.success() => String::new(),
        Ok(o) => format!(
            "{}{}",
            String::from_utf8_lossy(&o.stderr),
            String::from_utf8_lossy(&o.stdout)
        )
        .trim()
        .to_string(),
        Err(e) => format!("cannot run git: {e}"),
    }
}

/// True when git resolves any user.name or user.email (local, global, or system).
pub fn repo_has_identity(repo: &Path) -> bool {
    git(repo, &["config", "user.email"]).is_ok() || git(repo, &["config", "user.name"]).is_ok()
}

pub fn worker_email(name: &str) -> String {
    let local: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '.'
            }
        })
        .collect();
    let local = local.trim_matches('.');
    let local = if local.is_empty() { "worker" } else { local };
    format!("{local}@wf.work.local")
}

/// Full SHA of a commit, or an error naming it.
pub fn commit(repo: &Path, rev: &str) -> Res<String> {
    git(repo, &["rev-parse", "--verify", "--quiet", &format!("{rev}^{{commit}}")]).map_err(|_| format!("commit {} not found in {}", esc(rev), esc(&repo.display().to_string())))
}

pub fn is_ancestor(repo: &Path, a: &str, b: &str) -> bool {
    git(repo, &["merge-base", "--is-ancestor", a, b]).is_ok()
}

/// The branch tip: local branch first, then origin/<branch>.
pub fn branch_tip(repo: &Path, branch: &str) -> Res<String> {
    commit(repo, &format!("refs/heads/{branch}"))
        .or_else(|_| commit(repo, &format!("refs/remotes/origin/{branch}")))
        .map_err(|_| format!("branch {} not found (fetch it first)", esc(branch)))
}

pub fn show(repo: &Path, sha: &str, path: &str) -> Res<String> {
    git(repo, &["show", &format!("{sha}:{path}")]).map_err(|_| format!("{} is not in commit {}", esc(path), esc(sha)))
}

/// One path from `git diff --name-status --no-renames`, with its letter (A, M, D).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub letter: char,
    pub path: String,
}

impl Change {
    pub fn tag(&self) -> String {
        format!("{} {}", self.letter, self.path)
    }
}

/// Parse `git diff --name-status` output. A rename is two lines (D old, A new) when --no-renames is set.
#[cfg(test)]
pub fn parse_name_status(text: &str) -> Res<Vec<Change>> {
    let mut out = Vec::new();
    for line in text.lines().filter(|l| !l.is_empty()) {
        let (st, path) = line.split_once('\t').ok_or_else(|| format!("git name-status line has no tab: {line}"))?;
        let letter = st.chars().next().ok_or_else(|| format!("git name-status line has no status: {line}"))?;
        if path.is_empty() {
            return Err(format!("git name-status line has no path: {line}"));
        }
        out.push(Change { letter, path: path.to_string() });
    }
    Ok(out)
}

/// Parse `git diff -z --name-status` output: STATUS\\0PATH\\0, paths kept exact.
pub fn parse_name_status_z(bytes: &[u8]) -> Res<Vec<Change>> {
    let mut parts: Vec<&[u8]> = bytes.split(|b| *b == 0).collect();
    if parts.last().is_some_and(|p| p.is_empty()) {
        parts.pop();
    }
    if parts.len() % 2 != 0 {
        return Err("git name-status -z output is truncated".into());
    }
    let mut out = Vec::new();
    for chunk in parts.chunks(2) {
        let st = std::str::from_utf8(chunk[0]).map_err(|_| "git name-status status is not UTF-8".to_string())?;
        let path = std::str::from_utf8(chunk[1]).map_err(|_| "git name-status path is not UTF-8".to_string())?;
        let letter = st.chars().next().ok_or_else(|| "git name-status entry has no status".to_string())?;
        if path.is_empty() {
            return Err("git name-status entry has no path".into());
        }
        out.push(Change { letter, path: path.to_string() });
    }
    Ok(out)
}

fn git_raw(repo: &Path, args: &[&str]) -> Res<Vec<u8>> {
    let out = Command::new("git").arg("-C").arg(repo).args(args).output().map_err(|e| format!("cannot run git: {e}"))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(format!("git {}: {}", esc(&args.join(" ")), esc(String::from_utf8_lossy(&out.stderr).trim())))
    }
}

pub fn changed(repo: &Path, from: &str, to: &str) -> Res<Vec<Change>> {
    parse_name_status_z(&git_raw(repo, &["diff", "--name-status", "--no-renames", "-z", from, to])?)
}

/// Paths staged for the next commit that differ from commit `start` (includes new files after `git add`).
pub fn staged_since_start(repo: &Path, start: &str) -> Res<Vec<Change>> {
    parse_name_status_z(&git_raw(
        repo,
        &["diff", "--cached", "--name-status", "--no-renames", "-z", start],
    )?)
}

/// True when `git ls-files` knows this path (tracked in the index / HEAD tree).
pub fn path_is_tracked(repo: &Path, rel: &str) -> bool {
    git(repo, &["ls-files", "--error-unmatch", "--", rel]).is_ok()
}

pub fn branch_exists(repo: &Path, branch: &str) -> bool {
    git(
        repo,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("refs/heads/{branch}"),
        ],
    )
    .is_ok()
}

/// Check out `sha` in a throwaway worktree, run `f` in it, then remove it.
pub fn in_worktree<T>(repo: &Path, sha: &str, f: impl FnOnce(&Path) -> T) -> Res<T> {
    let dir: PathBuf = std::env::temp_dir().join(format!("wf-check-{}-{}", std::process::id(), &sha[..8.min(sha.len())]));
    git(repo, &["worktree", "add", "--detach", "--force", &dir.to_string_lossy(), sha])?;
    let out = f(&dir);
    let _ = git(repo, &["worktree", "remove", "--force", &dir.to_string_lossy()]);
    Ok(out)
}

/// Run one check command in `dir`. Returns (passed, full output).
///
/// The checks field is one string per command. This passes that string through
/// unchanged: `cmd /C` on Windows, `sh -c` on Unix. The string is not rewritten,
/// so a check that already passes on Linux still passes.
/// A git grep pattern in the string must have no caret, no quotes, and no
/// spaces. cmd's special characters are `& < > ( ) @ ^ |`. A quoted pattern
/// that contains a caret is not kept as written.
///
/// A token that starts with `#` is a comment under `sh -c`. The bare form
/// `git grep -q -E ##[[:space:]]0[.] -- <file>` is that comment, so git gets no
/// pattern, prints `fatal: no pattern given`, and exits 128. Packs must not
/// use that form. `cmd /C` does not treat `#` as a comment, so the bare form
/// can still match on Windows and then fail on Linux.
///
/// The form that matches a `## 0.` heading under `sh -c` and stays safe under
/// `cmd /C` is `git grep -q -E [#][#][[:space:]]0[.] -- <file>`. `[#]` is one
/// hash, the token does not start with `#`, and the pattern has no caret, no
/// quotes, and no spaces.
/// Run one pack check. `file-exists:path` is evaluated in-process (portable on Windows and Linux).
pub fn run_check(dir: &Path, cmd: &str) -> (bool, String) {
    if let Some(rest) = cmd.strip_prefix("file-exists:") {
        let path = rest.trim();
        let p = dir.join(path);
        let ok = p.is_file();
        return (
            ok,
            if ok {
                format!("file-exists: {path} ok")
            } else {
                format!("file-exists: {path} missing")
            },
        );
    }
    run(dir, cmd)
}

pub fn run(dir: &Path, cmd: &str) -> (bool, String) {
    let mut c = if cfg!(windows) {
        let mut c = Command::new("cmd");
        c.arg("/C");
        c
    } else {
        let mut c = Command::new("sh");
        c.arg("-c");
        c
    };
    match c.arg(cmd).current_dir(dir).output() {
        Ok(o) => {
            let all = format!(
                "{}{}",
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            );
            (o.status.success(), all.trim().to_string())
        }
        Err(e) => (false, format!("could not run: {e}")),
    }
}

/// Fingerprint of a path in the repo working tree (`!absent` when missing).
pub fn path_fingerprint(repo: &Path, rel: &str) -> Res<String> {
    let p = repo.join(rel);
    if !p.exists() {
        return Ok("!absent".into());
    }
    if p.is_dir() {
        return Ok("!dir".into());
    }
    git(repo, &["hash-object", rel])
}

/// Snapshot path fingerprints for every path in `git status --porcelain` at this moment.
pub fn worktree_snapshot(repo: &Path) -> Res<std::collections::BTreeMap<String, String>> {
    use std::collections::BTreeMap;
    let bytes = git_raw(repo, &["status", "--porcelain=v1", "-z"])?;
    let mut paths = BTreeMap::new();
    let mut i = 0;
    let parts: Vec<&[u8]> = bytes.split(|b| *b == 0).filter(|p| !p.is_empty()).collect();
    while i < parts.len() {
        let line = std::str::from_utf8(parts[i]).map_err(|_| "status line not UTF-8".to_string())?;
        i += 1;
        if line.len() < 4 {
            continue;
        }
        let path = if line.chars().nth(2) == Some(' ') {
            line[3..].to_string()
        } else if line.starts_with('R') || line.starts_with('C') {
            if i >= parts.len() {
                break;
            }
            let p = std::str::from_utf8(parts[i]).map_err(|_| "status path not UTF-8".to_string())?;
            i += 1;
            p.to_string()
        } else {
            line[3..].to_string()
        };
        if !path.is_empty() {
            snapshot_insert(repo, &path, &mut paths)?;
        }
    }
    Ok(paths)
}

fn snapshot_insert(
    repo: &Path,
    rel: &str,
    paths: &mut std::collections::BTreeMap<String, String>,
) -> Res<()> {
    let fp = path_fingerprint(repo, rel)?;
    if fp == "!dir" {
        snapshot_untracked_dir(repo, rel, paths)?;
    } else {
        paths.insert(rel.to_string(), fp);
    }
    Ok(())
}

fn snapshot_untracked_dir(
    repo: &Path,
    rel: &str,
    paths: &mut std::collections::BTreeMap<String, String>,
) -> Res<()> {
    let rel = rel.trim_end_matches('/');
    let root = repo.join(rel);
    if !root.is_dir() {
        paths.insert(rel.to_string(), "!absent".into());
        return Ok(());
    }
    walk_snapshot_files(repo, &root, rel, paths)
}

fn walk_snapshot_files(
    repo: &Path,
    full: &Path,
    rel: &str,
    paths: &mut std::collections::BTreeMap<String, String>,
) -> Res<()> {
    let read = fs::read_dir(full).map_err(|e| e.to_string())?;
    for ent in read {
        let ent = ent.map_err(|e| e.to_string())?;
        let name = ent.file_name();
        let name = name.to_string_lossy();
        let base = rel.trim_end_matches('/');
        let child_rel = if base.is_empty() {
            name.to_string()
        } else {
            format!("{base}/{name}")
        };
        let p = ent.path();
        if p.is_dir() {
            walk_snapshot_files(repo, &p, &child_rel, paths)?;
        } else if p.is_file() {
            paths.insert(child_rel.clone(), path_fingerprint(repo, &child_rel)?);
        }
    }
    Ok(())
}

/// Paths whose fingerprint differs from the session snapshot (includes new and deleted).
pub fn paths_changed_since_snapshot(
    repo: &Path,
    snap: &std::collections::BTreeMap<String, String>,
) -> Res<Vec<String>> {
    use std::collections::BTreeSet;
    let cur = worktree_snapshot(repo)?;
    let mut keys: BTreeSet<String> = snap.keys().cloned().collect();
    keys.extend(cur.keys().cloned());
    let mut out = Vec::new();
    for path in keys {
        let now = path_fingerprint(repo, &path)?;
        if now == "!dir" {
            continue;
        }
        let was = snap.get(&path).map(String::as_str);
        if was != Some(now.as_str()) {
            out.push(path);
        }
    }
    Ok(out)
}

/// Like [`paths_changed_since_snapshot`], but also walks each `may touch` scope entry on disk.
///
/// After stop/resume, builders may add files outside the interactive `work` prompts (or `git
/// status` may lag under load). A filesystem walk still sees those paths.
pub fn paths_changed_since_snapshot_in_scope(
    repo: &Path,
    snap: &std::collections::BTreeMap<String, String>,
    scope: &[String],
) -> Res<Vec<String>> {
    use std::collections::BTreeSet;
    let mut set: BTreeSet<String> = paths_changed_since_snapshot(repo, snap)?.into_iter().collect();
    scope_files_changed_since_snapshot(repo, snap, scope, &mut set)?;
    Ok(set.into_iter().collect())
}

fn scope_files_changed_since_snapshot(
    repo: &Path,
    snap: &std::collections::BTreeMap<String, String>,
    scope: &[String],
    out: &mut std::collections::BTreeSet<String>,
) -> Res<()> {
    for entry in scope {
        let entry = entry.trim();
        if entry.is_empty() || entry == "none" {
            continue;
        }
        let prefix = entry.trim_end_matches('/');
        let root = repo.join(prefix);
        if root.is_file() {
            consider_scope_file(repo, snap, prefix, out)?;
        } else if root.is_dir() {
            walk_scope_tree(repo, snap, &root, prefix, out)?;
        }
    }
    Ok(())
}

fn walk_scope_tree(
    repo: &Path,
    snap: &std::collections::BTreeMap<String, String>,
    dir: &Path,
    rel: &str,
    out: &mut std::collections::BTreeSet<String>,
) -> Res<()> {
    let read = fs::read_dir(dir).map_err(|e| e.to_string())?;
    for ent in read {
        let ent = ent.map_err(|e| e.to_string())?;
        let name = ent.file_name().to_string_lossy().to_string();
        let child_rel = if rel.is_empty() {
            name
        } else {
            format!("{rel}/{name}")
        };
        let path = ent.path();
        if path.is_dir() {
            walk_scope_tree(repo, snap, &path, &child_rel, out)?;
        } else if path.is_file() {
            consider_scope_file(repo, snap, &child_rel, out)?;
        }
    }
    Ok(())
}

fn consider_scope_file(
    repo: &Path,
    snap: &std::collections::BTreeMap<String, String>,
    rel: &str,
    out: &mut std::collections::BTreeSet<String>,
) -> Res<()> {
    let now = path_fingerprint(repo, rel)?;
    if now == "!dir" || now == "!absent" {
        return Ok(());
    }
    let was = snap.get(rel).map(String::as_str);
    if was != Some(now.as_str()) {
        out.insert(rel.to_string());
    }
    Ok(())
}

/// Commit only `paths`, leaving any other staged entries untouched.
pub fn commit_paths(
    repo: &Path,
    worker: &str,
    message: &str,
    paths: &[String],
) -> Result<(), String> {
    let author = if repo_has_identity(repo) {
        None
    } else {
        Some(worker)
    };
    let mut args: Vec<String> = vec![
        "commit".into(),
        "-q".into(),
        "-m".into(),
        message.into(),
        "--".into(),
    ];
    args.extend(paths.iter().cloned());
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let err = git_plain_err(repo, author, &arg_refs);
    if !err.is_empty() {
        return Err(err);
    }
    Ok(())
}

/// Keep at most the last `max` lines of a check command's output, and note how many were cut.
pub fn clip_check_out(out: &str, max: usize) -> String {
    let lines: Vec<&str> = out.lines().collect();
    if lines.len() <= max {
        out.to_string()
    } else {
        let cut = lines.len() - max;
        format!("({cut} lines cut)\n{}", lines[lines.len() - max..].join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        clip_check_out, parse_name_status, parse_name_status_z, paths_changed_since_snapshot,
        paths_changed_since_snapshot_in_scope, run, worker_email, worktree_snapshot,
    };

    #[test]
    fn parse_name_status_keeps_letters_and_splits_a_rename() {
        let text = "A\t.workshop/returns/p.md\nD\tsrc/b.rs\nA\tsrc/c.rs\nM\tsrc/a.rs\n";
        let cs = parse_name_status(text).unwrap();
        assert_eq!(
            cs.iter().map(|c| c.tag()).collect::<Vec<_>>(),
            ["A .workshop/returns/p.md", "D src/b.rs", "A src/c.rs", "M src/a.rs"]
        );
    }

    #[test]
    fn parse_name_status_rejects_a_bad_line() {
        assert!(parse_name_status("src/a.rs").unwrap_err().contains("no tab"));
    }

    #[test]
    fn clip_check_out_keeps_short_output() {
        assert_eq!(clip_check_out("a\nb\nc", 40), "a\nb\nc");
        assert_eq!(clip_check_out("", 40), "");
    }

    #[test]
    fn clip_check_out_keeps_last_40_and_notes_the_cut() {
        let src: Vec<String> = (1..=50).map(|i| format!("L{i:03}")).collect();
        let out = clip_check_out(&src.join("\n"), 40);
        assert!(out.starts_with("(10 lines cut)\nL011\n"), "{out}");
        assert!(out.ends_with("L050"), "{out}");
        assert!(!out.contains("L001") && !out.contains("L010"), "{out}");
        assert_eq!(out.lines().count(), 41);
    }

    #[test]
    fn parse_name_status_z_keeps_spaces_tabs_newlines_and_non_ascii() {
        let mut raw = Vec::new();
        for (st, path) in [
            ("A", "src/a space.rs"),
            ("A", "src/a\tb.rs"),
            ("A", "src/a\nb.rs"),
            ("M", "src/é.rs"),
        ] {
            raw.extend_from_slice(st.as_bytes());
            raw.push(0);
            raw.extend_from_slice(path.as_bytes());
            raw.push(0);
        }
        let cs = parse_name_status_z(&raw).unwrap();
        assert_eq!(
            cs.iter().map(|c| c.tag()).collect::<Vec<_>>(),
            ["A src/a space.rs", "A src/a\tb.rs", "A src/a\nb.rs", "M src/é.rs"]
        );
        assert!(parse_name_status_z(b"").unwrap().is_empty());
        assert!(parse_name_status_z(b"A").unwrap_err().contains("truncated"));
    }

    /// A heading repo whose only tracked file is `heading.md`, starting with `## 0.`.
    fn heading_repo(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("wf-0419-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git").arg("-C").arg(&dir).args(args).output().unwrap();
            assert!(out.status.success(), "git {}: {}", args.join(" "), String::from_utf8_lossy(&out.stderr));
        };
        git(&["init", "-q"]);
        std::fs::write(dir.join("heading.md"), "## 0. a heading\n## 1. other\n").unwrap();
        git(&["add", "--", "heading.md"]);
        dir
    }

    #[test]
    fn bracket_hash_git_grep_matches_a_heading_through_run() {
        let dir = heading_repo("run");
        let cmd = "git grep -q -E [#][#][[:space:]]0[.] -- heading.md";
        let pattern = cmd.split_whitespace().nth(4).unwrap();
        assert!(pattern.starts_with("[#][#]") && !pattern.contains('^') && !pattern.contains('"') && !pattern.contains(' ') && !pattern.starts_with('#'), "{pattern}");
        let (ok, out) = run(&dir, cmd);
        assert!(ok, "safe form failed under run: {out}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn worker_email_sanitizes_special_characters() {
        assert_eq!(worker_email("Matthew Worker"), "Matthew.Worker@wf.work.local");
        assert_eq!(worker_email("???"), "worker@wf.work.local");
    }

    #[test]
    fn snapshot_diff_excludes_unchanged_preexisting_dirty_file() {
        let dir = std::env::temp_dir().join(format!("wf-snap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .arg("-C")
                .arg(&dir)
                .args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args(args)
                .output()
                .unwrap();
            assert!(out.status.success());
        };
        git(&["init", "-q"]);
        std::fs::write(dir.join("a.rs"), "one\n").unwrap();
        git(&["add", "a.rs"]);
        git(&["commit", "-q", "-m", "s"]);
        std::fs::write(dir.join("a.rs"), "two\n").unwrap();
        let snap = worktree_snapshot(&dir).unwrap();
        assert!(paths_changed_since_snapshot(&dir, &snap).unwrap().is_empty());
        std::fs::write(dir.join("a.rs"), "three\n").unwrap();
        let changed = paths_changed_since_snapshot(&dir, &snap).unwrap();
        assert_eq!(changed, vec!["a.rs".to_string()]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn snapshot_lists_files_inside_untracked_directory() {
        let dir = std::env::temp_dir().join(format!("wf-snap-dir-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .arg("-C")
                .arg(&dir)
                .args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args(args)
                .output()
                .unwrap();
            assert!(out.status.success());
        };
        git(&["init", "-q"]);
        std::fs::write(dir.join("start.txt"), "s\n").unwrap();
        git(&["add", "start.txt"]);
        git(&["commit", "-q", "-m", "s"]);
        let snap = worktree_snapshot(&dir).unwrap();
        assert!(!snap.contains_key("sub/nested.rs"));
        std::fs::write(dir.join("sub/nested.rs"), "n\n").unwrap();
        let changed = paths_changed_since_snapshot(&dir, &snap).unwrap();
        assert!(
            changed.iter().any(|p| p.ends_with("sub/nested.rs")),
            "expected nested file in {changed:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn scope_walk_finds_post_stop_file_when_status_baseline_stale() {
        let dir = std::env::temp_dir().join(format!("wf-snap-scope-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .arg("-C")
                .arg(&dir)
                .args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args(args)
                .output()
                .unwrap();
            assert!(out.status.success());
        };
        git(&["init", "-q"]);
        std::fs::write(dir.join("src/a.rs"), "a\n").unwrap();
        git(&["add", "src/a.rs"]);
        git(&["commit", "-q", "-m", "s"]);
        let snap = worktree_snapshot(&dir).unwrap();
        // Post-stop file: absent at snapshot time (stop/resume scenario).
        std::fs::write(dir.join("src/new.rs"), "pub fn new_fn() {}\n").unwrap();
        let scope = vec!["src/".to_string()];
        let changed = paths_changed_since_snapshot_in_scope(&dir, &snap, &scope).unwrap();
        assert!(
            changed.iter().any(|p| p == "src/new.rs"),
            "scope walk must see post-stop src/new.rs: {changed:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
