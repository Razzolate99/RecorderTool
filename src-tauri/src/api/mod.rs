use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

use crate::db::Database;
use crate::recorder::clips::{self, clip_path_for_bookmark};
use crate::recorder::sessions::{
    self, SessionDetail, SessionSummary, StorageStats,
};
use crate::recorder::service::recordings_dir;

#[tauri::command]
pub fn list_sessions(app: AppHandle) -> Result<Vec<SessionSummary>, String> {
    sessions::list_sessions(&app).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn get_session_detail(app: AppHandle, session_path: String) -> Result<SessionDetail, String> {
    sessions::get_session_detail(&app, &session_path).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn get_storage_stats(app: AppHandle) -> Result<StorageStats, String> {
    sessions::get_storage_stats(&app).map_err(|err| err.to_string())
}

#[tauri::command]
pub async fn extract_bookmark_clip(
    app: AppHandle,
    session_path: String,
    bookmark_id: i64,
) -> Result<clips::ClipInfo, String> {
    let bookmark = app
        .state::<Database>()
        .list_bookmarks_for_session(&session_path)
        .map_err(|err| err.to_string())?
        .into_iter()
        .find(|b| b.id == bookmark_id)
        .ok_or_else(|| "bookmark not found".to_string())?;

    clips::extract_clip(&app, &session_path, &bookmark)
        .await
        .map_err(|err| err.to_string())
}

#[tauri::command]
pub fn delete_session(app: AppHandle, session_path: String) -> Result<(), String> {
    sessions::delete_session_files(&app, &session_path).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn delete_bookmark(app: AppHandle, bookmark_id: i64) -> Result<(), String> {
    clips::delete_clip_file(&app, bookmark_id);
    app.state::<Database>()
        .delete_bookmark(bookmark_id)
        .map_err(|err| err.to_string())
}

#[tauri::command]
pub fn export_bookmark_clip(app: AppHandle, bookmark_id: i64) -> Result<String, String> {
    let clip_path = clip_path_for_bookmark(&app, bookmark_id).map_err(|err| err.to_string())?;
    if !clip_path.exists() {
        return Err("clip is not ready yet".into());
    }

    let downloads = app.path().download_dir().map_err(|err| err.to_string())?;
    std::fs::create_dir_all(&downloads).map_err(|err| err.to_string())?;

    let file_name = clip_path
        .file_name()
        .ok_or_else(|| "invalid clip path".to_string())?;
    let dest = downloads.join(file_name);
    std::fs::copy(&clip_path, &dest).map_err(|err| err.to_string())?;
    Ok(dest.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn open_recordings_folder(app: AppHandle) -> Result<(), String> {
    let dir = recordings_dir(&app).map_err(|err| err.to_string())?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|err| err.to_string())
}

#[tauri::command]
pub fn cleanup_orphan_clips(app: AppHandle) -> Result<u32, String> {
    let db = app.state::<Database>();
    let clips_dir = clips::clips_dir(&app).map_err(|err| err.to_string())?;
    let mut removed = 0u32;

    let mut valid_ids = std::collections::HashSet::new();
    for session in sessions::list_sessions(&app).map_err(|err| err.to_string())? {
        if let Ok(bookmarks) = db.list_bookmarks_for_session(&session.path) {
            for bookmark in bookmarks {
                valid_ids.insert(bookmark.id);
            }
        }
    }

    for entry in std::fs::read_dir(&clips_dir).map_err(|err| err.to_string())? {
        let entry = entry.map_err(|err| err.to_string())?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }

        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let Some(id_str) = stem.strip_prefix("bookmark-") else {
            continue;
        };
        let Ok(bookmark_id) = id_str.parse::<i64>() else {
            continue;
        };

        if !valid_ids.contains(&bookmark_id) {
            let _ = std::fs::remove_file(&path);
            removed += 1;
        }
    }

    Ok(removed)
}
