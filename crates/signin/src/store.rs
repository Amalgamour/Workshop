//! SQLite WAL store. Clock events are insert-only. Slot state is the current projection
//! of those events and is updated in the same transaction.

use crate::Error;
use rusqlite::{Connection, OptionalExtension, params};
use std::path::Path;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    request_id TEXT NOT NULL UNIQUE,
    body TEXT NOT NULL,
    slot TEXT NOT NULL,
    action TEXT NOT NULL,
    page TEXT NOT NULL DEFAULT '',
    pass TEXT NOT NULL DEFAULT '',
    at TEXT NOT NULL,
    state_after TEXT NOT NULL,
    response_json TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS slots (
    slot TEXT PRIMARY KEY,
    state TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS registrations (
    slot TEXT NOT NULL,
    page TEXT NOT NULL,
    pass TEXT NOT NULL,
    pack_hash TEXT NOT NULL,
    branch TEXT NOT NULL,
    start_commit TEXT NOT NULL,
    event_id INTEGER NOT NULL,
    PRIMARY KEY (slot, page, pass)
);
";

#[derive(Clone, Debug)]
pub struct Saved {
    pub event_id: i64,
    pub at: String,
    pub state_after: String,
    pub body: String,
}

#[derive(Clone, Debug)]
pub struct Registration {
    pub pack_hash: String,
    pub branch: String,
    pub start_commit: String,
}

pub struct NewEvent<'a> {
    pub request_id: &'a str,
    pub body: &'a str,
    pub slot: &'a str,
    pub action: &'a str,
    pub page: &'a str,
    pub pass: &'a str,
    pub at: &'a str,
    pub state_after: &'a str,
}

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(path: &Path) -> Result<Self, Error> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| Error::Io(e.to_string()))?;
            }
        }
        let conn = Connection::open(path).map_err(|e| Error::Io(e.to_string()))?;
        conn.busy_timeout(std::time::Duration::from_secs(5)).map_err(|e| Error::Io(e.to_string()))?;
        conn.pragma_update(None, "journal_mode", "WAL").map_err(|e| Error::Io(e.to_string()))?;
        conn.execute_batch(SCHEMA).map_err(|e| Error::Io(e.to_string()))?;
        Ok(Self { conn })
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn journal_mode(&self) -> Result<String, Error> {
        self.conn.query_row("PRAGMA journal_mode", [], |r| r.get(0)).map_err(|e| Error::Io(e.to_string()))
    }

    pub fn event_count(&self) -> Result<i64, Error> {
        self.conn.query_row("SELECT COUNT(*) FROM events", [], |r| r.get(0)).map_err(|e| Error::Io(e.to_string()))
    }

    pub fn saved(&self, request_id: &str) -> Result<Option<Saved>, Error> {
        self.conn
            .query_row(
                "SELECT id, at, state_after, body FROM events WHERE request_id = ?1",
                params![request_id],
                |r| {
                    Ok(Saved {
                        event_id: r.get(0)?,
                        at: r.get(1)?,
                        state_after: r.get(2)?,
                        body: r.get(3)?,
                    })
                },
            )
            .optional()
            .map_err(|e| Error::Io(e.to_string()))
    }

    pub fn slot_state(&self, slot: &str) -> Result<String, Error> {
        let found: Option<String> = self
            .conn
            .query_row("SELECT state FROM slots WHERE slot = ?1", params![slot], |r| r.get(0))
            .optional()
            .map_err(|e| Error::Io(e.to_string()))?;
        Ok(found.unwrap_or_else(|| "off".into()))
    }

    pub fn slots(&self) -> Result<Vec<(String, String)>, Error> {
        let mut stmt = self.conn.prepare("SELECT slot, state FROM slots ORDER BY slot").map_err(|e| Error::Io(e.to_string()))?;
        let rows = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(|e| Error::Io(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| Error::Io(e.to_string()))
    }

    pub fn registration(&self, slot: &str, page: &str, pass: &str) -> Result<Option<Registration>, Error> {
        self.conn
            .query_row(
                "SELECT pack_hash, branch, start_commit FROM registrations WHERE slot = ?1 AND page = ?2 AND pass = ?3",
                params![slot, page, pass],
                |r| {
                    Ok(Registration {
                        pack_hash: r.get(0)?,
                        branch: r.get(1)?,
                        start_commit: r.get(2)?,
                    })
                },
            )
            .optional()
            .map_err(|e| Error::Io(e.to_string()))
    }

    pub fn registrations(&self) -> Result<Vec<(String, String, String)>, Error> {
        let mut stmt = self
            .conn
            .prepare("SELECT slot, page, pass FROM registrations ORDER BY page, pass, slot")
            .map_err(|e| Error::Io(e.to_string()))?;
        let rows = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map_err(|e| Error::Io(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| Error::Io(e.to_string()))
    }

    pub fn latest_stop(&self, page: &str, pass: &str) -> Result<Option<(i64, String, String)>, Error> {
        self.conn
            .query_row(
                "SELECT id, at, slot FROM events WHERE action = 'stop' AND page = ?1 AND pass = ?2 ORDER BY id DESC LIMIT 1",
                params![page, pass],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .map_err(|e| Error::Io(e.to_string()))
    }

    pub fn events_for_pass(&self, page: &str, pass: &str) -> Result<Vec<SavedEvent>, Error> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, at, slot, action, page, pass, state_after FROM events
                 WHERE (page = ?1 AND pass = ?2)
                    OR (action IN ('sign_in', 'sign_out') AND slot IN (SELECT slot FROM registrations WHERE page = ?1 AND pass = ?2))
                 ORDER BY id",
            )
            .map_err(|e| Error::Io(e.to_string()))?;
        let rows = stmt
            .query_map(params![page, pass], |r| {
                Ok(SavedEvent {
                    event_id: r.get(0)?,
                    at: r.get(1)?,
                    slot: r.get(2)?,
                    action: r.get(3)?,
                    page: r.get(4)?,
                    pass: r.get(5)?,
                    state_after: r.get(6)?,
                })
            })
            .map_err(|e| Error::Io(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| Error::Io(e.to_string()))
    }

    pub fn commit_event(&mut self, ev: NewEvent<'_>, response_json: &str, registration: Option<Registration>) -> Result<i64, Error> {
        let tx = self.conn.unchecked_transaction().map_err(|e| Error::Io(e.to_string()))?;
        tx.execute(
            "INSERT INTO events (request_id, body, slot, action, page, pass, at, state_after, response_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![ev.request_id, ev.body, ev.slot, ev.action, ev.page, ev.pass, ev.at, ev.state_after, response_json],
        )
        .map_err(|e| Error::Io(e.to_string()))?;
        let id = tx.last_insert_rowid();
        tx.execute(
            "INSERT INTO slots (slot, state) VALUES (?1, ?2) ON CONFLICT(slot) DO UPDATE SET state = excluded.state",
            params![ev.slot, ev.state_after],
        )
        .map_err(|e| Error::Io(e.to_string()))?;
        if let Some(reg) = registration {
            tx.execute(
                "INSERT INTO registrations (slot, page, pass, pack_hash, branch, start_commit, event_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![ev.slot, ev.page, ev.pass, reg.pack_hash, reg.branch, reg.start_commit, id],
            )
            .map_err(|e| Error::Io(e.to_string()))?;
        }
        tx.commit().map_err(|e| Error::Io(e.to_string()))?;
        Ok(id)
    }
}

#[derive(Clone, Debug)]
pub struct SavedEvent {
    pub event_id: i64,
    pub at: String,
    pub slot: String,
    pub action: String,
    pub page: String,
    pub pass: String,
    pub state_after: String,
}

/// Insert a row and drop the connection before commit. The reopen must not see it.
#[cfg_attr(not(test), allow(dead_code))]
pub fn abandon_uncommitted(path: &Path) -> Result<(), Error> {
    let conn = Connection::open(path).map_err(|e| Error::Io(e.to_string()))?;
    conn.execute_batch("BEGIN IMMEDIATE").map_err(|e| Error::Io(e.to_string()))?;
    conn.execute(
        "INSERT INTO events (request_id, body, slot, action, page, pass, at, state_after, response_json) VALUES ('abandoned', 'abandoned', 'x', 'sign_in', '', '', 't', 'standby', '{}')",
        [],
    )
    .map_err(|e| Error::Io(e.to_string()))?;
    drop(conn);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn tmp(name: &str) -> std::path::PathBuf {
        let n = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        std::env::temp_dir().join(format!("signin-{name}-{n}.sqlite"))
    }

    #[test]
    fn wal_commit_survives_and_abandoned_insert_does_not() {
        let path = tmp("wal");
        let mut store = Store::open(&path).unwrap();
        assert_eq!(store.journal_mode().unwrap().to_lowercase(), "wal");
        let id = store
            .commit_event(
                NewEvent {
                    request_id: "r1",
                    body: "sign_in\nslot=A\n",
                    slot: "A",
                    action: "sign_in",
                    page: "",
                    pass: "",
                    at: "2026-12-08T00:00:00.000Z",
                    state_after: "standby",
                },
                "{}",
                None,
            )
            .unwrap();
        assert_eq!(id, 1);
        drop(store);
        abandon_uncommitted(&path).unwrap();
        let store = Store::open(&path).unwrap();
        assert_eq!(store.event_count().unwrap(), 1);
        assert!(store.saved("abandoned").unwrap().is_none());
        let saved = store.saved("r1").unwrap().unwrap();
        assert_eq!(saved.event_id, 1);
        assert_eq!(saved.at, "2026-12-08T00:00:00.000Z");
        let _ = std::fs::remove_file(&path);
    }
}
