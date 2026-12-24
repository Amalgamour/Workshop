//! Cross-platform assignment_dir containment (WS03 Priority 1).
#![allow(dead_code)]
//!
//! Compares resolved paths by canonical prefix and path components — not
//! substring checks on `workers/.../assignment/...` (breaks on Windows `\`).

use std::path::{Component, Path, PathBuf};

/// Strip Windows verbatim `\\?\` / `//?/` prefixes when present.
pub fn strip_verbatim_prefix(raw: &str) -> &str {
    raw.trim()
        .strip_prefix(r"\\?\")
        .or_else(|| raw.trim().strip_prefix("//?/"))
        .unwrap_or(raw.trim())
}

/// Resolve a gate JSON path (absolute or book-relative; may use `\`).
pub fn path_from_gate_string(book_root: &Path, raw: &str) -> PathBuf {
    let stripped = strip_verbatim_prefix(raw);
    let normalized = stripped.replace('\\', "/");
    let p = Path::new(&normalized);
    if p.is_absolute() {
        PathBuf::from(normalized)
    } else {
        book_root.join(normalized)
    }
}

pub fn worker_root(book_root: &Path, worker_id: &str) -> PathBuf {
    book_root.join("workers").join(worker_id)
}

fn path_components(path: &Path) -> Vec<Component<'_>> {
    path.components().collect()
}

/// Component-prefix containment: every parent component equals child's prefix; child is strictly deeper.
fn components_strictly_under(child: &Path, parent: &Path) -> bool {
    let parent_c = path_components(parent);
    let child_c = path_components(child);
    if child_c.len() <= parent_c.len() {
        return false;
    }
    child_c[..parent_c.len()] == parent_c[..]
}

/// Whether `assignment_dir` lies under `workers/<worker_id>/` and ends at `assignment/<pack_id>`.
pub fn assignment_dir_contained(
    book_root: &Path,
    worker_id: &str,
    assignment_dir: &str,
    pack_id: &str,
) -> Result<(), String> {
    let worker = worker_root(book_root, worker_id);
    let assign = path_from_gate_string(book_root, assignment_dir);

    let contained = match (worker.canonicalize(), assign.canonicalize()) {
        (Ok(w), Ok(a)) => a.starts_with(&w) && a != w,
        _ => components_strictly_under(&assign, &worker),
    };
    if !contained {
        return Err(format!(
            "assignment_dir {:?} not strictly under worker root {:?}",
            assign.display(),
            worker.display()
        ));
    }

    let assign_norm = assign.to_string_lossy().replace('\\', "/");
    let parts: Vec<&str> = assign_norm.split('/').filter(|s| !s.is_empty()).collect();
    let has_pack_assignment = parts
        .windows(2)
        .any(|w| w[0] == "assignment" && w[1] == pack_id);
    if !has_pack_assignment {
        return Err(format!(
            "expected assignment/{pack_id} path segment in {assign_norm}"
        ));
    }
    Ok(())
}

/// Panicking helper for acceptance tests after a successful `packs pull`.
pub fn assert_assignment_dir_under_worker(
    book_root: &Path,
    worker_id: &str,
    assignment_dir: &str,
    pack_id: &str,
) {
    assignment_dir_contained(book_root, worker_id, assignment_dir, pack_id).unwrap_or_else(|e| {
        panic!(
            "assignment_dir containment failed for worker {worker_id} pack {pack_id}: {e}\n  assignment_dir={assignment_dir:?}"
        );
    });
}
