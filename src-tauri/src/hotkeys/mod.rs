use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use crate::overlay;
use crate::recorder::RecorderState;

/// Registers the global bookmark hotkey (Ctrl+Shift+F10). Works regardless
/// of which window has focus, including while the game is focused.
pub fn register(app: &AppHandle) -> anyhow::Result<()> {
    let shortcut = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::F10);

    let handle = app.clone();
    app.global_shortcut()
        .on_shortcut(shortcut, move |_app, _shortcut, event| {
            if event.state() != ShortcutState::Pressed {
                return;
            }

            let handle = handle.clone();
            tauri::async_runtime::spawn(async move {
                handle_bookmark_hotkey(&handle);
            });
        })?;

    Ok(())
}

fn handle_bookmark_hotkey(app: &AppHandle) {
    let recorder = app.state::<RecorderState>();

    let Some(session) = recorder.current_session() else {
        println!("[hotkeys] bookmark hotkey pressed but no recording is active, ignoring");
        return;
    };

    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(session.started_at_ms);
    let offset_secs = (now_ms.saturating_sub(session.started_at_ms)) as f64 / 1000.0;

    println!("[hotkeys] bookmark at {offset_secs:.1}s, opening note overlay");
    recorder.set_pending_bookmark(offset_secs);
    overlay::show(app, offset_secs);
}
