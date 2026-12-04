//! SQLite storage: one row per continuous block of work on a project.
//!
//! Every block has a `uuid` and the `machine` that counted it, so blocks from several
//! machines can live in one database (see `sync`). Deleting only marks a block, so the
//! deletion can reach the other machines; `updated_at` decides which change wins.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

/// One continuous block of work, as stored.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Block {
    pub id: i64,
    pub uuid: String,
    pub machine: String,
    pub project: String,
    pub editor: String,
    pub start: i64,
    pub end: i64,
    /// The session the block belongs to (see `Sink::open_block`): the uuid of its first
    /// block. `None` for blocks counted before sessions existed.
    pub session: Option<String>,
}

/// Where blocks of time are written; the tracker only needs these two calls.
pub trait Sink {
    /// Starts a block and returns its id. The block joins the session of this machine's
    /// latest block of the same project in the same editor when that one ended at most the
    /// session gap before `start`, on the same day; otherwise it starts a session.
    fn open_block(&mut self, project: &str, editor: &str, start: i64) -> Result<i64>;
    /// Moves the end of a block.
    fn set_end(&mut self, id: i64, end: i64) -> Result<()>;
    /// This machine's latest block, when it is for `project` in `editor` and ended at or
    /// after `since`: the block a short absence can carry on.
    fn resumable(&mut self, project: &str, editor: &str, since: i64) -> Result<Option<i64>>;
}

/// A change to a block, as written to and read from the sync files.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum Event {
    Put {
        id: String,
        machine: String,
        project: String,
        editor: String,
        start: i64,
        end: i64,
        at: i64,
        /// Absent in changes written before sessions existed, or by older versions.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        session: Option<String>,
    },
    Delete {
        id: String,
        at: i64,
    },
}

impl Event {
    pub fn id(&self) -> &str {
        match self {
            Event::Put { id, .. } | Event::Delete { id, .. } => id,
        }
    }
    pub fn at(&self) -> i64 {
        match self {
            Event::Put { at, .. } | Event::Delete { at, .. } => *at,
        }
    }
}

pub struct Store {
    conn: Connection,
    machine: String,
    session_gap: i64,
}

/// Default for how long after a block of a project a new one still joins its session.
pub const SESSION_GAP: i64 = 30 * 60;

/// Unix time of the local midnight that starts the day of `ts`.
fn day_start(ts: i64) -> i64 {
    use chrono::TimeZone;
    let local = chrono::Local;
    let Some(dt) = local.timestamp_opt(ts, 0).earliest() else { return ts };
    let midnight = dt.date_naive().and_time(chrono::NaiveTime::MIN);
    local.from_local_datetime(&midnight).earliest().map(|d| d.timestamp()).unwrap_or(ts)
}

/// Current time, the clock used for `updated_at`.
fn clock() -> i64 {
    chrono::Local::now().timestamp()
}

const BLOCK_COLS: &str = "id, uuid, machine, project, editor, start, end, session";

fn block_row(r: &rusqlite::Row) -> rusqlite::Result<Block> {
    Ok(Block {
        id: r.get(0)?,
        uuid: r.get(1)?,
        machine: r.get(2)?,
        project: r.get(3)?,
        editor: r.get(4)?,
        start: r.get(5)?,
        end: r.get(6)?,
        session: r.get(7)?,
    })
}

impl Store {
    /// `$CODECLOCK_DB` when set (handy for trying things on a copy), else the data folder.
    pub fn default_path() -> PathBuf {
        if let Some(p) = std::env::var_os("CODECLOCK_DB") {
            return PathBuf::from(p);
        }
        dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("~/.local/share"))
            .join("codeclock")
            .join("codeclock.db")
    }

    pub fn open(path: &Path) -> Result<Self> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let conn = Connection::open(path).with_context(|| format!("opening {}", path.display()))?;
        Self::init(conn)
    }

    #[cfg(test)]
    pub fn in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self> {
        let machine = crate::sync::default_machine();
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             CREATE TABLE IF NOT EXISTS blocks (
                 id      INTEGER PRIMARY KEY,
                 project TEXT    NOT NULL,
                 source  TEXT    NOT NULL DEFAULT 'editor',
                 editor  TEXT    NOT NULL DEFAULT '',
                 start   INTEGER NOT NULL,
                 end     INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS blocks_start ON blocks(start);
             CREATE INDEX IF NOT EXISTS blocks_project ON blocks(project);",
        )?;
        let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version < 1 {
            // Version 1: identity, machine and soft deletes for syncing between machines.
            conn.execute_batch(
                "BEGIN;
                 ALTER TABLE blocks ADD COLUMN uuid TEXT;
                 ALTER TABLE blocks ADD COLUMN machine TEXT NOT NULL DEFAULT '';
                 ALTER TABLE blocks ADD COLUMN updated_at INTEGER NOT NULL DEFAULT 0;
                 ALTER TABLE blocks ADD COLUMN deleted INTEGER NOT NULL DEFAULT 0;
                 ALTER TABLE blocks ADD COLUMN synced INTEGER NOT NULL DEFAULT 0;
                 UPDATE blocks SET uuid = lower(hex(randomblob(16))), updated_at = end;
                 CREATE UNIQUE INDEX blocks_uuid ON blocks(uuid);
                 CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
                 CREATE TABLE sync_files (path TEXT PRIMARY KEY, offset INTEGER NOT NULL);
                 PRAGMA user_version = 1;
                 COMMIT;",
            )?;
            conn.execute("UPDATE blocks SET machine = ?1 WHERE machine = ''", params![machine])?;
        }
        if version < 2 {
            // Version 2: no `source`; all time is yours, whoever did the typing.
            conn.execute_batch("ALTER TABLE blocks DROP COLUMN source; PRAGMA user_version = 2;")?;
        }
        if version < 3 {
            // Version 3: sessions. Older blocks keep none; the dashboard groups them by the
            // same rule.
            conn.execute_batch("ALTER TABLE blocks ADD COLUMN session TEXT; PRAGMA user_version = 3;")?;
        }
        Ok(Store { conn, machine, session_gap: SESSION_GAP })
    }

    /// How long after a block of a project a new one still joins its session.
    pub fn set_session_gap(&mut self, secs: i64) {
        self.session_gap = secs.max(0);
    }

    /// The machine new blocks are recorded for.
    pub fn set_machine(&mut self, machine: &str) {
        self.machine = machine.to_string();
    }

    /// Seconds per project inside [from, to), blocks clipped to the window, largest first.
    pub fn totals(&self, from: i64, to: i64) -> Result<Vec<(String, i64)>> {
        let mut stmt = self.conn.prepare(
            "SELECT project, SUM(MIN(end, ?2) - MAX(start, ?1)) AS secs
               FROM blocks
              WHERE end > ?1 AND start < ?2 AND deleted = 0
              GROUP BY project
             HAVING secs > 0
              ORDER BY secs DESC, project",
        )?;
        let rows = stmt.query_map(params![from, to], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// All-time seconds for one project.
    pub fn project_total(&self, project: &str) -> Result<i64> {
        Ok(self.conn.query_row(
            "SELECT COALESCE(SUM(end - start), 0) FROM blocks WHERE project = ?1 AND deleted = 0",
            params![project],
            |r| r.get(0),
        )?)
    }

    /// Blocks that overlap [from, to), oldest first, not clipped.
    pub fn blocks(&self, from: i64, to: i64) -> Result<Vec<Block>> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {BLOCK_COLS} FROM blocks
              WHERE end > ?1 AND start < ?2 AND end > start AND deleted = 0
              ORDER BY start"
        ))?;
        let rows = stmt.query_map(params![from, to], block_row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Every project with its all-time seconds, largest first.
    pub fn projects(&self) -> Result<Vec<(String, i64)>> {
        self.totals(i64::MIN / 2, i64::MAX / 2)
    }

    /// Start of the oldest block.
    pub fn first_start(&self) -> Result<Option<i64>> {
        Ok(self.conn.query_row("SELECT MIN(start) FROM blocks WHERE deleted = 0", [], |r| r.get(0)).optional()?.flatten())
    }

    /// Whether [start, end) overlaps another block of the same project as `id`
    /// (blocks of different projects can run side by side).
    pub fn overlaps(&self, id: i64, start: i64, end: i64) -> Result<bool> {
        Ok(self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM blocks WHERE id != ?1 AND end > ?2 AND start < ?3 AND deleted = 0
                              AND project = (SELECT project FROM blocks WHERE id = ?1))",
            params![id, start, end],
            |r| r.get(0),
        )?)
    }

    /// Changes a block's project and times; false when there is no such block.
    /// A block moved to another project leaves its session and starts one of its own.
    pub fn update_block(&self, id: i64, project: &str, start: i64, end: i64) -> Result<bool> {
        let n = self.conn.execute(
            "UPDATE blocks SET session = CASE WHEN project = ?2 THEN session ELSE uuid END,
                    project = ?2, start = ?3, end = ?4, updated_at = ?5, synced = 0
              WHERE id = ?1 AND deleted = 0",
            params![id, project, start, end, clock()],
        )?;
        Ok(n > 0)
    }

    /// Removes a block (marks it, so the deletion syncs); false when there is no such block.
    pub fn delete_block(&self, id: i64) -> Result<bool> {
        Ok(self.conn.execute(
            "UPDATE blocks SET deleted = 1, updated_at = ?2, synced = 0 WHERE id = ?1 AND deleted = 0",
            params![id, clock()],
        )? > 0)
    }

    /// Moves this machine's blocks from one project name to another (a folder that turned
    /// out to be a clone of another repository). Returns how many blocks moved.
    pub fn rename_project(&self, from: &str, to: &str, machine: &str) -> Result<usize> {
        Ok(self.conn.execute(
            "UPDATE blocks SET project = ?2, updated_at = ?4, synced = 0
              WHERE project = ?1 AND machine = ?3 AND deleted = 0",
            params![from, to, machine, clock()],
        )?)
    }

    /// Machines with blocks, most time first.
    pub fn machines(&self) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT machine FROM blocks WHERE deleted = 0 GROUP BY machine ORDER BY SUM(end - start) DESC",
        )?;
        let rows = stmt.query_map([], |r| r.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    // ---------- sync ----------

    /// Changes made here that the sync files do not have yet.
    pub fn unsynced(&self) -> Result<Vec<Event>> {
        let mut stmt = self.conn.prepare(
            "SELECT uuid, machine, project, editor, start, end, updated_at, deleted, session
               FROM blocks WHERE synced = 0 ORDER BY updated_at, id",
        )?;
        let rows = stmt.query_map([], |r| {
            let (id, at, deleted): (String, i64, bool) = (r.get(0)?, r.get(6)?, r.get(7)?);
            Ok(if deleted {
                Event::Delete { id, at }
            } else {
                Event::Put {
                    id,
                    machine: r.get(1)?,
                    project: r.get(2)?,
                    editor: r.get(3)?,
                    start: r.get(4)?,
                    end: r.get(5)?,
                    at,
                    session: r.get(8)?,
                }
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Marks a change as written, unless the block changed again since.
    pub fn mark_synced(&self, uuid: &str, at: i64) -> Result<()> {
        self.conn
            .execute("UPDATE blocks SET synced = 1 WHERE uuid = ?1 AND updated_at = ?2", params![uuid, at])?;
        Ok(())
    }

    /// Applies a change from a sync file; the newest change to a block wins.
    /// Returns whether anything changed.
    pub fn apply(&self, e: &Event) -> Result<bool> {
        let current: Option<i64> = self
            .conn
            .query_row("SELECT updated_at FROM blocks WHERE uuid = ?1", params![e.id()], |r| r.get(0))
            .optional()?;
        if current.is_some_and(|at| at >= e.at()) {
            return Ok(false);
        }
        match e {
            Event::Put { id, machine, project, editor, start, end, at, session } => {
                self.conn.execute(
                    "INSERT INTO blocks (uuid, machine, project, editor, start, end, updated_at, deleted, synced, session)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, 1, ?8)
                     ON CONFLICT(uuid) DO UPDATE SET machine = ?2, project = ?3, editor = ?4,
                         start = ?5, end = ?6, updated_at = ?7, deleted = 0, synced = 1, session = ?8",
                    params![id, machine, project, editor, start, end.max(start), at, session],
                )?;
            }
            // A deletion of a block not seen yet still leaves a mark, so an older copy
            // arriving later does not bring it back.
            Event::Delete { id, at } => {
                self.conn.execute(
                    "INSERT INTO blocks (uuid, project, start, end, updated_at, deleted, synced)
                     VALUES (?1, '', 0, 0, ?2, 1, 1)
                     ON CONFLICT(uuid) DO UPDATE SET updated_at = ?2, deleted = 1, synced = 1",
                    params![id, at],
                )?;
            }
        }
        Ok(true)
    }

    pub fn meta(&self, key: &str) -> Result<Option<String>> {
        Ok(self.conn.query_row("SELECT value FROM meta WHERE key = ?1", params![key], |r| r.get(0)).optional()?)
    }

    pub fn set_meta(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO meta (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = ?2",
            params![key, value],
        )?;
        Ok(())
    }

    /// How far a sync file has been read.
    pub fn file_offset(&self, path: &str) -> Result<u64> {
        let v: Option<i64> = self
            .conn
            .query_row("SELECT offset FROM sync_files WHERE path = ?1", params![path], |r| r.get(0))
            .optional()?;
        Ok(v.unwrap_or(0) as u64)
    }

    pub fn set_file_offset(&self, path: &str, offset: u64) -> Result<()> {
        self.conn.execute(
            "INSERT INTO sync_files (path, offset) VALUES (?1, ?2) ON CONFLICT(path) DO UPDATE SET offset = ?2",
            params![path, offset as i64],
        )?;
        Ok(())
    }
}

impl Sink for Store {
    fn open_block(&mut self, project: &str, editor: &str, start: i64) -> Result<i64> {
        let since = (start - self.session_gap).max(day_start(start));
        let session: Option<String> = self
            .conn
            .query_row(
                "SELECT COALESCE(session, uuid) FROM blocks
                  WHERE machine = ?1 AND project = ?2 AND editor = ?3 AND deleted = 0
                    AND end >= ?4 AND start <= ?5
                  ORDER BY end DESC, id DESC LIMIT 1",
                params![self.machine, project, editor, since, start],
                |r| r.get(0),
            )
            .optional()?;
        self.conn.execute(
            "INSERT INTO blocks (uuid, machine, project, editor, start, end, updated_at, session)
             VALUES (lower(hex(randomblob(16))), ?1, ?2, ?3, ?4, ?4, ?5, ?6)",
            params![self.machine, project, editor, start, clock(), session],
        )?;
        let id = self.conn.last_insert_rowid();
        if session.is_none() {
            self.conn.execute("UPDATE blocks SET session = uuid WHERE id = ?1", params![id])?;
        }
        Ok(id)
    }

    fn set_end(&mut self, id: i64, end: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE blocks SET end = MAX(start, ?2), updated_at = MAX(updated_at, ?3), synced = 0 WHERE id = ?1",
            params![id, end, clock()],
        )?;
        Ok(())
    }

    fn resumable(&mut self, project: &str, editor: &str, since: i64) -> Result<Option<i64>> {
        let last: Option<(i64, String, String, i64)> = self
            .conn
            .query_row(
                "SELECT id, project, editor, end FROM blocks WHERE machine = ?1 AND deleted = 0
                  ORDER BY end DESC, id DESC LIMIT 1",
                params![self.machine],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()?;
        Ok(last.filter(|(_, p, e, end)| p == project && e == editor && *end >= since).map(|(id, ..)| id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals_clip_blocks_to_the_window() {
        let mut s = Store::in_memory().unwrap();
        let a = s.open_block("shop", "VS Code", 100).unwrap();
        s.set_end(a, 400).unwrap();
        let b = s.open_block("web", "VS Code", 500).unwrap();
        s.set_end(b, 560).unwrap();
        assert_eq!(s.totals(0, 1000).unwrap(), vec![("shop".into(), 300), ("web".into(), 60)]);
        assert_eq!(s.totals(300, 520).unwrap(), vec![("shop".into(), 100), ("web".into(), 20)]);
        assert_eq!(s.project_total("shop").unwrap(), 300);
    }

    #[test]
    fn edit_delete_and_overlap() {
        let mut s = Store::in_memory().unwrap();
        let a = s.open_block("shop", "VS Code", 100).unwrap();
        s.set_end(a, 200).unwrap();
        let b = s.open_block("web", "VS Code", 300).unwrap();
        s.set_end(b, 400).unwrap();

        assert_eq!(s.blocks(150, 350).unwrap().len(), 2);
        assert_eq!(s.blocks(200, 300).unwrap().len(), 0);
        assert_eq!(s.first_start().unwrap(), Some(100));

        assert!(!s.overlaps(a, 150, 350).unwrap(), "web is another project");
        let c = s.open_block("shop", "Claude Code", 150).unwrap();
        s.set_end(c, 350).unwrap();
        assert!(s.overlaps(a, 100, 300).unwrap(), "two shop blocks at once");
        s.delete_block(c).unwrap();
        assert!(!s.overlaps(a, 100, 300).unwrap());
        assert!(s.update_block(a, "codeclock", 120, 250).unwrap());
        assert_eq!(s.projects().unwrap(), vec![("codeclock".into(), 130), ("web".into(), 100)]);

        assert!(s.delete_block(b).unwrap());
        assert!(!s.delete_block(b).unwrap());
        assert!(!s.update_block(b, "x", 1, 2).unwrap());
    }

    /// Blocks of a project come back to within the gap, on the same day, share a session;
    /// other projects in between have sessions of their own.
    #[test]
    fn sessions() {
        let mut s = Store::in_memory().unwrap();
        let noon = day_start(1_800_000_000) + 12 * 3600;
        let mut add = |p: &str, e: &str, from: i64, to: i64| {
            let id = s.open_block(p, e, noon + from).unwrap();
            s.set_end(id, noon + to).unwrap();
            id
        };
        add("shop", "VS Code", 0, 600);
        add("api", "VS Code", 600, 620);
        add("shop", "VS Code", 620, 900);
        add("api", "VS Code", 900, 2600); // 28 min after api's last block
        add("shop", "VS Code", 2600 + 1801, 2600 + 1900); // 31 min after: a new session
        add("shop", "Claude Code", 4600, 4700); // another editor: its own session
        let late = add("shop", "VS Code", 4600, 4610);
        let b = s.blocks(noon, noon + 10_000).unwrap();
        let sess: Vec<_> = b.iter().map(|b| b.session.clone().unwrap()).collect();
        assert_eq!(sess[0], b[0].uuid);
        assert_eq!(sess[2], sess[0], "back to shop within the gap");
        assert_eq!(sess[3], sess[1], "back to api within the gap");
        assert_ne!(sess[4], sess[0], "more than the gap after");
        let (claude, vscode) = if b[5].editor == "Claude Code" { (5, 6) } else { (6, 5) };
        assert_eq!(sess[claude], b[claude].uuid);
        assert_eq!(sess[vscode], sess[4]);

        // Moved to another project, a block leaves its session; edited times keep it.
        assert!(s.update_block(late, "shop", noon + 4600, noon + 4620).unwrap());
        assert_eq!(s.blocks(noon + 4600, noon + 4601).unwrap().iter().find(|x| x.id == late).unwrap().session.as_ref(), Some(&sess[4]));
        assert!(s.update_block(late, "web", noon + 4600, noon + 4620).unwrap());
        let moved = s.blocks(noon + 4600, noon + 4601).unwrap().into_iter().find(|x| x.id == late).unwrap();
        assert_eq!(moved.session, Some(moved.uuid));

        // A session never runs past midnight.
        let next_day = day_start(noon) + 86_400;
        let a = s.open_block("night", "VS Code", next_day - 300).unwrap();
        s.set_end(a, next_day - 60).unwrap();
        let b = s.open_block("night", "VS Code", next_day + 60).unwrap();
        s.set_end(b, next_day + 90).unwrap();
        let both = s.blocks(next_day - 300, next_day + 120).unwrap();
        assert_eq!(both.len(), 2);
        assert_ne!(both[0].session, both[1].session);
    }

    /// Changes written before sessions existed still read; sessions go out and come in.
    #[test]
    fn sessions_through_the_sync_files() {
        let old = r#"{"op":"put","id":"u1","machine":"arch-linux","project":"shop","editor":"VS Code","start":100,"end":200,"at":5}"#;
        let e: Event = serde_json::from_str(old).unwrap();
        assert!(matches!(&e, Event::Put { session: None, .. }));
        assert!(!serde_json::to_string(&e).unwrap().contains("session"));

        let mut a = Store::in_memory().unwrap();
        let id = a.open_block("shop", "VS Code", 100).unwrap();
        a.set_end(id, 200).unwrap();
        let ev = a.unsynced().unwrap();
        assert!(matches!(&ev[0], Event::Put { session: Some(_), .. }));
        let b = Store::in_memory().unwrap();
        b.apply(&ev[0]).unwrap();
        b.apply(&e).unwrap();
        let blocks = b.blocks(0, 1000).unwrap();
        assert_eq!(blocks.iter().filter(|x| x.session.is_some()).count(), 1);
    }

    #[test]
    fn migrates_a_version_0_database() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE blocks (id INTEGER PRIMARY KEY, project TEXT NOT NULL,
                 source TEXT NOT NULL DEFAULT 'editor', editor TEXT NOT NULL DEFAULT '',
                 start INTEGER NOT NULL, end INTEGER NOT NULL);
             INSERT INTO blocks (project, start, end) VALUES ('shop', 100, 200), ('web', 300, 400);",
        )
        .unwrap();
        let s = Store::init(conn).unwrap();
        let b = s.blocks(0, 1000).unwrap();
        assert_eq!(b.len(), 2);
        assert_eq!(b[0].uuid.len(), 32);
        assert_ne!(b[0].uuid, b[1].uuid);
        assert!(!b[0].machine.is_empty());
        assert_eq!(s.unsynced().unwrap().len(), 2);
    }

    #[test]
    fn newest_change_wins_and_deletions_stick() {
        let s = Store::in_memory().unwrap();
        let put = |project: &str, at| Event::Put {
            id: "u1".into(),
            machine: "arch-linux".into(),
            project: project.into(),
            editor: "VS Code".into(),
            start: 100,
            end: 200,
            at,
            session: None,
        };
        assert!(s.apply(&put("shop", 10)).unwrap());
        assert!(!s.apply(&put("shop", 10)).unwrap(), "same change twice is ignored");
        assert!(!s.apply(&put("old", 5)).unwrap(), "older change loses");
        assert!(s.apply(&put("codeclock", 20)).unwrap());
        assert_eq!(s.projects().unwrap(), vec![("codeclock".into(), 100)]);
        assert!(s.unsynced().unwrap().is_empty(), "applied changes are not sent back");

        assert!(s.apply(&Event::Delete { id: "u1".into(), at: 30 }).unwrap());
        assert!(!s.apply(&put("shop", 25)).unwrap(), "an older copy does not undo the deletion");
        assert!(s.projects().unwrap().is_empty());

        // A deletion seen before the block itself.
        assert!(s.apply(&Event::Delete { id: "u2".into(), at: 50 }).unwrap());
        let mut late = put("shop", 40);
        if let Event::Put { id, .. } = &mut late {
            *id = "u2".into();
        }
        assert!(!s.apply(&late).unwrap());
        assert!(s.projects().unwrap().is_empty());
    }

    #[test]
    fn local_changes_are_listed_until_marked() {
        let mut s = Store::in_memory().unwrap();
        let a = s.open_block("shop", "VS Code", 100).unwrap();
        s.set_end(a, 200).unwrap();
        let ev = s.unsynced().unwrap();
        assert_eq!(ev.len(), 1);
        s.mark_synced(ev[0].id(), ev[0].at()).unwrap();
        assert!(s.unsynced().unwrap().is_empty());
        s.delete_block(a).unwrap();
        assert!(matches!(s.unsynced().unwrap()[..], [Event::Delete { .. }]));
    }

    #[test]
    fn rename_only_touches_this_machine() {
        let mut s = Store::in_memory().unwrap();
        s.set_machine("laptop-linux");
        let a = s.open_block("shop-test", "VS Code", 100).unwrap();
        s.set_end(a, 200).unwrap();
        s.apply(&Event::Put {
            id: "other".into(),
            machine: "arch-linux".into(),
            project: "shop-test".into(),
            editor: "VS Code".into(),
            start: 300,
            end: 350,
            at: 1,
            session: None,
        })
        .unwrap();
        assert_eq!(s.rename_project("shop-test", "shop", "laptop-linux").unwrap(), 1);
        assert_eq!(s.projects().unwrap(), vec![("shop".into(), 100), ("shop-test".into(), 50)]);
    }

    #[test]
    fn end_never_goes_before_start() {
        let mut s = Store::in_memory().unwrap();
        let a = s.open_block("shop", "VS Code", 100).unwrap();
        s.set_end(a, 50).unwrap();
        assert_eq!(s.project_total("shop").unwrap(), 0);
    }
}
