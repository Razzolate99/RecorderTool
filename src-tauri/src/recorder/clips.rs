use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_shell::ShellExt;
use tokio::time::{sleep, Duration};

use crate::db::Bookmark;

use super::service::recordings_dir;

const CLIP_LEAD_SECS: f64 = 30.0;
const EXTRACT_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipInfo {
    pub bookmark_id: i64,
    pub path: String,
    pub start_secs: f64,
    pub duration_secs: f64,
}

/// Computes the start offset and duration for a bookmark clip (the 30 seconds
/// leading up to the bookmark moment).
pub fn clip_range(offset_secs: f64) -> (f64, f64) {
    let start = (offset_secs - CLIP_LEAD_SECS).max(0.0);
    let duration = (offset_secs - start).min(CLIP_LEAD_SECS);
    (start, duration)
}

pub fn clips_dir(app: &AppHandle) -> anyhow::Result<PathBuf> {
    let dir = recordings_dir(app)?.join("clips");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn clip_path_for_bookmark(app: &AppHandle, bookmark_id: i64) -> anyhow::Result<PathBuf> {
    Ok(clips_dir(app)?.join(format!("bookmark-{bookmark_id}.mp4")))
}

/// Extracts a single bookmark clip from the full match recording.
pub async fn extract_clip(
    app: &AppHandle,
    session_path: &str,
    bookmark: &Bookmark,
) -> anyhow::Result<ClipInfo> {
    let output = clip_path_for_bookmark(app, bookmark.id)?;
    if output.exists() {
        let (start_secs, duration_secs) = clip_range(bookmark.offset_secs);
        return Ok(ClipInfo {
            bookmark_id: bookmark.id,
            path: output.to_string_lossy().into_owned(),
            start_secs,
            duration_secs,
        });
    }

    let input = Path::new(session_path);
    if !input.exists() {
        anyhow::bail!("recording file not found: {session_path}");
    }

    let (start_secs, duration_secs) = clip_range(bookmark.offset_secs);
    run_ffmpeg_extract(app, input, &output, start_secs, duration_secs).await?;

    Ok(ClipInfo {
        bookmark_id: bookmark.id,
        path: output.to_string_lossy().into_owned(),
        start_secs,
        duration_secs,
    })
}

/// Extracts clips for every bookmark in a finished session.
pub async fn extract_all_for_session(app: &AppHandle, session_path: &str) -> anyhow::Result<Vec<ClipInfo>> {
    let bookmarks = app
        .state::<crate::db::Database>()
        .list_bookmarks_for_session(session_path)?;

    let mut clips = Vec::with_capacity(bookmarks.len());
    for bookmark in &bookmarks {
        match extract_clip(app, session_path, bookmark).await {
            Ok(clip) => clips.push(clip),
            Err(err) => eprintln!(
                "[clips] failed to extract clip for bookmark {}: {err:?}",
                bookmark.id
            ),
        }
    }
    Ok(clips)
}

async fn run_ffmpeg_extract(
    app: &AppHandle,
    input: &Path,
    output: &Path,
    start_secs: f64,
    duration_secs: f64,
) -> anyhow::Result<()> {
    let args = vec![
        "-y".into(),
        "-ss".into(),
        format!("{start_secs:.3}"),
        "-i".into(),
        input.to_string_lossy().into_owned(),
        "-t".into(),
        format!("{duration_secs:.3}"),
        "-c".into(),
        "copy".into(),
        "-avoid_negative_ts".into(),
        "make_zero".into(),
        output.to_string_lossy().into_owned(),
    ];

    let sidecar = app.shell().sidecar("ffmpeg")?.args(args);
    let (mut rx, child) = sidecar.spawn()?;

    let mut exit_code: Option<i32> = None;
    while let Some(event) = rx.recv().await {
        if let tauri_plugin_shell::process::CommandEvent::Terminated(payload) = event {
            exit_code = payload.code;
            break;
        }
    }

    if exit_code != Some(0) || !output.exists() {
        // Stream-copy can fail at non-keyframe cuts; fall back to a fast re-encode.
        if output.exists() {
            let _ = std::fs::remove_file(output);
        }
        return run_ffmpeg_extract_reencode(app, input, output, start_secs, duration_secs).await;
    }

    let _ = child.kill();
    Ok(())
}

async fn run_ffmpeg_extract_reencode(
    app: &AppHandle,
    input: &Path,
    output: &Path,
    start_secs: f64,
    duration_secs: f64,
) -> anyhow::Result<()> {
    let args = vec![
        "-y".into(),
        "-ss".into(),
        format!("{start_secs:.3}"),
        "-i".into(),
        input.to_string_lossy().into_owned(),
        "-t".into(),
        format!("{duration_secs:.3}"),
        "-c:v".into(),
        "libx264".into(),
        "-preset".into(),
        "veryfast".into(),
        "-crf".into(),
        "23".into(),
        "-c:a".into(),
        "aac".into(),
        output.to_string_lossy().into_owned(),
    ];

    let sidecar = app.shell().sidecar("ffmpeg")?.args(args);
    let (mut rx, _child) = sidecar.spawn()?;

    let started = std::time::Instant::now();
    let mut exit_code: Option<i32> = None;
    loop {
        tokio::select! {
            event = rx.recv() => {
                match event {
                    Some(tauri_plugin_shell::process::CommandEvent::Terminated(payload)) => {
                        exit_code = payload.code;
                        break;
                    }
                    None => break,
                    _ => {}
                }
            }
            _ = sleep(EXTRACT_TIMEOUT) => {
                anyhow::bail!("ffmpeg clip extraction timed out");
            }
        }
        if started.elapsed() > EXTRACT_TIMEOUT {
            anyhow::bail!("ffmpeg clip extraction timed out");
        }
    }

    if exit_code != Some(0) || !output.exists() {
        anyhow::bail!("ffmpeg clip extraction failed with code {exit_code:?}");
    }

    Ok(())
}

pub fn delete_clip_file(app: &AppHandle, bookmark_id: i64) {
    if let Ok(path) = clip_path_for_bookmark(app, bookmark_id) {
        let _ = std::fs::remove_file(path);
    }
}

pub fn dir_size_bytes(path: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(path) else {
        return 0;
    };

    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let meta = entry.metadata().ok()?;
            if meta.is_file() {
                Some(meta.len())
            } else if meta.is_dir() {
                Some(dir_size_bytes(&entry.path()))
            } else {
                None
            }
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clip_range_at_least_thirty_seconds_in() {
        let (start, duration) = clip_range(45.0);
        assert!((start - 15.0).abs() < f64::EPSILON);
        assert!((duration - 30.0).abs() < f64::EPSILON);
    }

    #[test]
    fn clip_range_near_start_of_recording() {
        let (start, duration) = clip_range(10.0);
        assert!((start - 0.0).abs() < f64::EPSILON);
        assert!((duration - 10.0).abs() < f64::EPSILON);
    }
}
