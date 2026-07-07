use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use serde::Serialize;
use sysinfo::Disks;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_shell::process::{CommandChild, CommandEvent};
use tauri_plugin_shell::ShellExt;
use tokio::sync::Notify;
use tokio::time::sleep;

use super::encoder::{probe_best_encoder, EncoderKind};
use super::window::find_game_window;

const CAPTURE_WIDTH: u32 = 1920;
const CAPTURE_HEIGHT: u32 = 1080;
const CAPTURE_FRAMERATE: u32 = 60;
/// Recording is refused if the target drive has less free space than this,
/// so we don't fill the user's disk mid-match.
const MIN_FREE_DISK_BYTES: u64 = 2 * 1024 * 1024 * 1024; // 2 GB
/// How long we wait for FFmpeg to exit gracefully after asking it to quit
/// before we forcibly terminate it.
const GRACEFUL_STOP_TIMEOUT: Duration = Duration::from_secs(8);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingSession {
    pub path: String,
    pub started_at_ms: u128,
}

struct RecorderInner {
    child: Option<CommandChild>,
    session: Option<RecordingSession>,
    encoder: Option<EncoderKind>,
    /// Set right before we intentionally ask FFmpeg to stop, so the exit
    /// watcher can tell an intentional stop apart from a crash.
    expected_stop: bool,
    exited: Arc<Notify>,
    /// Raw handle of the game window being captured, cached so the bookmark
    /// overlay can hand focus back to the game after the user dismisses it.
    game_hwnd: Option<isize>,
    /// Offset (seconds into the recording) of a bookmark hotkey press that
    /// hasn't been given a note yet — set when the overlay opens, consumed
    /// when the note is submitted or the overlay is cancelled.
    pending_bookmark_secs: Option<f64>,
}

impl Default for RecorderInner {
    fn default() -> Self {
        Self {
            child: None,
            session: None,
            encoder: None,
            expected_stop: false,
            exited: Arc::new(Notify::new()),
            game_hwnd: None,
            pending_bookmark_secs: None,
        }
    }
}

/// Tauri-managed shared state for the currently running (if any) recording.
pub struct RecorderState {
    inner: Mutex<RecorderInner>,
}

impl RecorderState {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(RecorderInner::default()),
        }
    }

    pub fn set_encoder(&self, encoder: EncoderKind) {
        self.inner.lock().unwrap().encoder = Some(encoder);
    }

    pub fn encoder(&self) -> Option<EncoderKind> {
        self.inner.lock().unwrap().encoder
    }

    pub fn is_recording(&self) -> bool {
        self.inner.lock().unwrap().child.is_some()
    }

    pub fn current_session(&self) -> Option<RecordingSession> {
        self.inner.lock().unwrap().session.clone()
    }

    pub fn game_hwnd(&self) -> Option<isize> {
        self.inner.lock().unwrap().game_hwnd
    }

    pub fn set_pending_bookmark(&self, offset_secs: f64) {
        self.inner.lock().unwrap().pending_bookmark_secs = Some(offset_secs);
    }

    pub fn take_pending_bookmark(&self) -> Option<f64> {
        self.inner.lock().unwrap().pending_bookmark_secs.take()
    }
}

impl Default for RecorderState {
    fn default() -> Self {
        Self::new()
    }
}

pub fn recordings_dir(app: &AppHandle) -> anyhow::Result<PathBuf> {
    let base = app
        .path()
        .video_dir()
        .or_else(|_| app.path().app_data_dir())?;
    let dir = base.join("LoL Recorder");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn free_disk_space_bytes(path: &Path) -> Option<u64> {
    let disks = Disks::new_with_refreshed_list();
    disks
        .iter()
        .filter(|disk| path.starts_with(disk.mount_point()))
        .max_by_key(|disk| disk.mount_point().as_os_str().len())
        .map(|disk| disk.available_space())
}

/// Starts recording the League of Legends window (identified by `pid`) to a
/// new file. Safe to call if a recording is already in progress — it is a
/// no-op in that case.
pub async fn start_recording(app: &AppHandle, pid: u32) -> anyhow::Result<()> {
    let state = app.state::<RecorderState>();
    if state.is_recording() {
        return Ok(());
    }

    let dir = recordings_dir(app)?;

    if let Some(free_bytes) = free_disk_space_bytes(&dir) {
        if free_bytes < MIN_FREE_DISK_BYTES {
            anyhow::bail!(
                "only {:.1} GB free, need at least {:.1} GB to start recording",
                free_bytes as f64 / 1e9,
                MIN_FREE_DISK_BYTES as f64 / 1e9
            );
        }
    }

    let encoder = match state.encoder() {
        Some(encoder) => encoder,
        None => {
            let probed = probe_best_encoder(app).await;
            state.set_encoder(probed);
            probed
        }
    };

    let game_window = find_game_window(pid)
        .ok_or_else(|| anyhow::anyhow!("could not find the League of Legends window"))?;

    let started_at = SystemTime::now();
    let millis = started_at.duration_since(SystemTime::UNIX_EPOCH)?.as_millis();
    let file_path = dir.join(format!("match-{millis}.mkv"));

    // Note: `-video_size` is deliberately omitted. For window-title capture,
    // gdigrab treats `-video_size` as a fixed crop *region* starting at the
    // window's origin, not a target output resolution — if the window is
    // smaller than that region, gdigrab fails outright. Instead we let
    // gdigrab capture the window at its actual current size and use a
    // `scale`+`pad` filter to normalize the output to our target resolution
    // regardless of what size the game window happens to be.
    let mut args: Vec<String> = vec![
        "-y".into(),
        "-f".into(),
        "gdigrab".into(),
        "-framerate".into(),
        CAPTURE_FRAMERATE.to_string(),
        "-i".into(),
        format!("title={}", game_window.title),
        "-vf".into(),
        format!(
            "scale={CAPTURE_WIDTH}:{CAPTURE_HEIGHT}:force_original_aspect_ratio=decrease,pad={CAPTURE_WIDTH}:{CAPTURE_HEIGHT}:(ow-iw)/2:(oh-ih)/2:color=black"
        ),
        "-c:v".into(),
        encoder.ffmpeg_name().into(),
    ];
    args.extend(encoder.extra_args().into_iter().map(String::from));
    args.push("-pix_fmt".into());
    args.push("yuv420p".into());
    args.push(file_path.to_string_lossy().into_owned());

    let sidecar = app.shell().sidecar("ffmpeg")?.args(args);
    let (mut rx, child) = sidecar.spawn()?;

    let session = RecordingSession {
        path: file_path.to_string_lossy().into_owned(),
        started_at_ms: millis,
    };

    let exited = Arc::new(Notify::new());
    {
        let mut inner = state.inner.lock().unwrap();
        inner.child = Some(child);
        inner.session = Some(session);
        inner.expected_stop = false;
        inner.exited = exited.clone();
        inner.game_hwnd = Some(game_window.hwnd);
    }

    let app_handle = app.clone();
    tauri::async_runtime::spawn(async move {
        while let Some(event) = rx.recv().await {
            if let CommandEvent::Terminated(payload) = event {
                let expected = {
                    let state = app_handle.state::<RecorderState>();
                    let inner = state.inner.lock().unwrap();
                    inner.expected_stop
                };

                if !expected {
                    eprintln!("[recorder] ffmpeg exited unexpectedly: {payload:?}");
                    let _ = app_handle.emit(
                        "recording-error",
                        "Recording stopped unexpectedly (FFmpeg crashed).",
                    );
                    let state = app_handle.state::<RecorderState>();
                    let mut inner = state.inner.lock().unwrap();
                    inner.child = None;
                    inner.session = None;
                }

                exited.notify_one();
                break;
            }
        }
    });

    Ok(())
}

/// Stops the current recording (if any), asking FFmpeg to finish the file
/// gracefully before forcibly killing it if it doesn't exit in time. Returns
/// the session that was being recorded, if there was one.
pub async fn stop_recording(app: &AppHandle) -> anyhow::Result<Option<RecordingSession>> {
    let state = app.state::<RecorderState>();

    let (child, session, exited) = {
        let mut inner = state.inner.lock().unwrap();
        inner.expected_stop = true;
        (inner.child.take(), inner.session.take(), inner.exited.clone())
    };

    let Some(mut child) = child else {
        return Ok(None);
    };

    // FFmpeg treats a "q" on stdin as its interactive quit key and finalizes
    // the output file, even when stdin is a redirected pipe rather than a
    // real console — this works reliably for gdigrab captures on Windows.
    if child.write(b"q").is_err() {
        let _ = child.kill();
        return Ok(session);
    }

    tokio::select! {
        _ = exited.notified() => {
            println!("[recorder] ffmpeg exited gracefully");
        }
        _ = sleep(GRACEFUL_STOP_TIMEOUT) => {
            eprintln!("[recorder] ffmpeg did not exit within {GRACEFUL_STOP_TIMEOUT:?}, forcing termination");
            let _ = child.kill();
        }
    }

    Ok(session)
}
