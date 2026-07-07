use std::sync::Mutex;

use rusqlite::Connection;
use serde::Serialize;
use tauri::{AppHandle, Manager};

/// A bookmarked moment within a recorded match: how far into the recording
/// it occurred, and the note the user typed for it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bookmark {
    pub id: i64,
    pub session_path: String,
    pub offset_secs: f64,
    pub note: String,
    pub created_at_ms: i64,
}

/// Tauri-managed handle to the local SQLite database used for bookmarks
/// (and, in a later phase, match/session metadata).
pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn init(app: &AppHandle) -> anyhow::Result<Self> {
        let dir = app.path().app_data_dir()?;
        std::fs::create_dir_all(&dir)?;
        let conn = Connection::open(dir.join("lol-recorder.sqlite3"))?;

        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS bookmarks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                session_path TEXT NOT NULL,
                offset_secs REAL NOT NULL,
                note TEXT NOT NULL,
                created_at_ms INTEGER NOT NULL
            );",
        )?;

        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn insert_bookmark(
        &self,
        session_path: &str,
        offset_secs: f64,
        note: &str,
        created_at_ms: i64,
    ) -> anyhow::Result<Bookmark> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO bookmarks (session_path, offset_secs, note, created_at_ms) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![session_path, offset_secs, note, created_at_ms],
        )?;
        Ok(Bookmark {
            id: conn.last_insert_rowid(),
            session_path: session_path.to_string(),
            offset_secs,
            note: note.to_string(),
            created_at_ms,
        })
    }

    // Used by the Post-Game Review UI (Phase 4).
    pub fn list_bookmarks_for_session(&self, session_path: &str) -> anyhow::Result<Vec<Bookmark>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, session_path, offset_secs, note, created_at_ms
             FROM bookmarks WHERE session_path = ?1 ORDER BY offset_secs ASC",
        )?;
        let rows = stmt.query_map([session_path], |row| {
            Ok(Bookmark {
                id: row.get(0)?,
                session_path: row.get(1)?,
                offset_secs: row.get(2)?,
                note: row.get(3)?,
                created_at_ms: row.get(4)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn delete_bookmark(&self, id: i64) -> anyhow::Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM bookmarks WHERE id = ?1", [id])?;
        Ok(())
    }
}
