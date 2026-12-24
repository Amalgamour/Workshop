//! One authorized Workstation command per project (Matthew, Dec 24).
//!
//! Apply, check, authorize: try an exclusive OS lock on a sidecar file.
//! The first command holds the project. A second command is rejected at once
//! (no wait, no retry). The OS drops the lock when the holder exits or crashes,
//! so the next command does not need a file cleared by hand.

use super::store::StoreErr;
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// Sidecar lock file under `.ws/gate/`. Not the event log (Windows exclusive
/// locks deny other handles to the same file).
pub const LOCK_FILE: &str = "command.lock";

/// Plain busy text for people and for `--json` `"error"`.
pub const BUSY_MSG: &str = "another command is using this project; run it again";

struct Held {
    file: File,
    count: usize,
}

fn held_map() -> &'static Mutex<HashMap<PathBuf, Held>> {
    static HELD: OnceLock<Mutex<HashMap<PathBuf, Held>>> = OnceLock::new();
    HELD.get_or_init(|| Mutex::new(HashMap::new()))
}

fn lock_key(root: &Path) -> PathBuf {
    root.canonicalize().unwrap_or_else(|_| root.to_path_buf())
}

/// Held for the lifetime of an open [`super::store::Store`]. Drop releases.
#[derive(Debug)]
pub struct ProjectLock {
    key: PathBuf,
}

impl ProjectLock {
    /// Apply and check. Authorize this process, or return busy immediately.
    pub fn try_acquire(root: &Path) -> Result<Self, StoreErr> {
        let key = lock_key(root);
        let mut map = held_map()
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Some(held) = map.get_mut(&key) {
            held.count += 1;
            return Ok(Self { key });
        }

        let gate = root.join(".ws").join("gate");
        fs::create_dir_all(&gate).map_err(|e| StoreErr::Other(e.to_string()))?;
        let path = gate.join(LOCK_FILE);
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(&path)
            .map_err(|e| StoreErr::Other(format!("cannot open project lock {}: {e}", path.display())))?;

        match file.try_lock() {
            Ok(()) => {}
            Err(std::fs::TryLockError::WouldBlock) => {
                return Err(StoreErr::Busy(BUSY_MSG.to_string()));
            }
            Err(std::fs::TryLockError::Error(e)) => {
                return Err(StoreErr::Other(format!(
                    "cannot check project lock {}: {e}",
                    path.display()
                )));
            }
        }

        // Diagnostic only. The OS lock is the authority; leftover pid text is not.
        let _ = file.set_len(0);
        let _ = writeln!(file, "pid={}", std::process::id());
        let _ = file.flush();

        map.insert(key.clone(), Held { file, count: 1 });
        Ok(Self { key })
    }
}

impl Drop for ProjectLock {
    fn drop(&mut self) {
        let mut map = held_map()
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let Some(held) = map.get_mut(&self.key) else {
            return;
        };
        held.count = held.count.saturating_sub(1);
        if held.count == 0 {
            if let Some(held) = map.remove(&self.key) {
                let _ = held.file.unlock();
            }
        }
    }
}
