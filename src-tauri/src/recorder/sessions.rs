use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::db::{Bookmark, Database};

use super::clips::{clip_path_for_bookmark, dir_size_bytes};
use super::service::recordings_dir;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSummary {
    pub path: String,
    pub started_at_ms: u64,
    pub file_size_bytes: u64,
    pub bookmark_count: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookmarkWithClip {
    pub id: i64,
    pub session_path: String,
    pub offset_secs: f64,
    pub note: String,
    pub created_at_ms: i64,
    pub clip_path: Option<String>,
    pub clip_ready: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionDetail {
    pub path: String,
    pub started_at_ms: u64,
    pub file_size_bytes: u64,
    pub bookmarks: Vec<BookmarkWithClip>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageStats {
    pub recordings_bytes: u64,
    pub clips_bytes: u64,
    pub free_bytes: u64,
    pub total_bytes: u64,
    pub recordings_dir: String,
}

pub fn list_sessions(app: &AppHandle) -> anyhow::Result<Vec<SessionSummary>> {
    let dir = recordings_dir(app)?;
    let db = app.state::<Database>();

    let mut sessions = Vec::new();
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        let path = entry.path();
        if !is_match_recording(&path) {
            continue;
        }

        let meta = entry.metadata()?;
        let started_at_ms = parse_started_at_ms(&path).unwrap_or_else(|| {
            meta.modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0)
        });

        let session_path = path.to_string_lossy().into_owned();
        let bookmark_count = db
            .list_bookmarks_for_session(&session_path)
            .map(|b| b.len())
            .unwrap_or(0);

        sessions.push(SessionSummary {
            path: session_path,
            started_at_ms,
            file_size_bytes: meta.len(),
            bookmark_count,
        });
    }

    sessions.sort_by(|a, b| b.started_at_ms.cmp(&a.started_at_ms));
    Ok(sessions)
}

pub fn get_session_detail(app: &AppHandle, session_path: &str) -> anyhow::Result<SessionDetail> {
    let path = PathBuf::from(session_path);
    if !path.exists() {
        anyhow::bail!("session not found");
    }

    let meta = fs::metadata(&path)?;
    let started_at_ms = parse_started_at_ms(&path).unwrap_or(0);
    let db = app.state::<Database>();
    let bookmarks = db.list_bookmarks_for_session(session_path)?;

    let bookmarks = bookmarks
        .into_iter()
        .map(|bookmark| bookmark_with_clip(app, bookmark))
        .collect();

    Ok(SessionDetail {
        path: session_path.to_string(),
        started_at_ms,
        file_size_bytes: meta.len(),
        bookmarks,
    })
}

pub fn get_storage_stats(app: &AppHandle) -> anyhow::Result<StorageStats> {
    let dir = recordings_dir(app)?;
    let clips_dir = dir.join("clips");

    let recordings_bytes = fs::read_dir(&dir)?
        .filter_map(Result::ok)
        .filter(|entry| is_match_recording(&entry.path()))
        .filter_map(|entry| entry.metadata().ok().map(|m| m.len()))
        .sum();

    let clips_bytes = dir_size_bytes(&clips_dir);

    let (free_bytes, total_bytes) = disk_space_for_path(&dir).unwrap_or((0, 0));

    Ok(StorageStats {
        recordings_bytes,
        clips_bytes,
        free_bytes,
        total_bytes,
        recordings_dir: dir.to_string_lossy().into_owned(),
    })
}

pub fn delete_session_files(app: &AppHandle, session_path: &str) -> anyhow::Result<()> {
    let path = PathBuf::from(session_path);
    if path.exists() {
        fs::remove_file(&path)?;
    }

    let db = app.state::<Database>();
    let bookmarks = db.list_bookmarks_for_session(session_path)?;
    for bookmark in bookmarks {
        super::clips::delete_clip_file(app, bookmark.id);
        db.delete_bookmark(bookmark.id)?;
    }

    Ok(())
}

fn bookmark_with_clip(app: &AppHandle, bookmark: Bookmark) -> BookmarkWithClip {
    let clip_path = clip_path_for_bookmark(app, bookmark.id).ok();
    let clip_ready = clip_path.as_ref().is_some_and(|p| p.exists());

    BookmarkWithClip {
        id: bookmark.id,
        session_path: bookmark.session_path,
        offset_secs: bookmark.offset_secs,
        note: bookmark.note,
        created_at_ms: bookmark.created_at_ms,
        clip_path: clip_path.map(|p| p.to_string_lossy().into_owned()),
        clip_ready,
    }
}

fn is_match_recording(path: &Path) -> bool {
    path.extension().and_then(|ext| ext.to_str()) == Some("mkv")
        && path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("match-"))
}

fn parse_started_at_ms(path: &Path) -> Option<u64> {
    let stem = path.file_stem()?.to_str()?;
    let millis = stem.strip_prefix("match-")?.parse::<u64>().ok()?;
    Some(millis)
}

fn disk_space_for_path(path: &Path) -> Option<(u64, u64)> {
    use sysinfo::Disks;

    let disks = Disks::new_with_refreshed_list();
    let disk = disks
        .iter()
        .filter(|disk| path.starts_with(disk.mount_point()))
        .max_by_key(|disk| disk.mount_point().as_os_str().len())?;

    Some((disk.available_space(), disk.total_space()))
}
