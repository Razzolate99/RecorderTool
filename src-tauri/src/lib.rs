mod api;
mod db;
mod hotkeys;
mod overlay;
mod process;
mod recorder;
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, WindowEvent,
};

/// Saves the note for the currently pending bookmark (set when the global
/// hotkey was pressed) and dismisses the overlay, handing focus back to the
/// game.
#[tauri::command]
fn submit_bookmark_note(app: AppHandle, note: String) -> Result<(), String> {
    let recorder = app.state::<recorder::RecorderState>();

    let offset_secs = recorder
        .take_pending_bookmark()
        .ok_or_else(|| "no pending bookmark".to_string())?;
    let session = recorder
        .current_session()
        .ok_or_else(|| "no active recording session".to_string())?;

    let created_at_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or_default();

    let bookmark = app
        .state::<db::Database>()
        .insert_bookmark(&session.path, offset_secs, &note, created_at_ms)
        .map_err(|err| err.to_string())?;

    overlay::hide(&app);
    let _ = app.emit("bookmark-saved", bookmark);
    Ok(())
}

/// Dismisses the overlay without saving a note (e.g. the user pressed Escape).
#[tauri::command]
fn dismiss_overlay_without_saving(app: AppHandle) -> Result<(), String> {
    app.state::<recorder::RecorderState>().take_pending_bookmark();
    overlay::hide(&app);
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(recorder::RecorderState::new())
        .invoke_handler(tauri::generate_handler![
            submit_bookmark_note,
            dismiss_overlay_without_saving,
            api::list_sessions,
            api::get_session_detail,
            api::get_storage_stats,
            api::extract_bookmark_clip,
            api::delete_session,
            api::delete_bookmark,
            api::export_bookmark_clip,
            api::open_recordings_folder,
            api::cleanup_orphan_clips,
        ])        .setup(|app| {
            let show_item = MenuItem::with_id(app, "show", "Show", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let tray_menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&tray_menu)
                .tooltip("LoL Recorder — watching for League of Legends")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;

            let database = db::Database::init(app.handle()).expect("failed to initialize database");
            app.manage(database);

            if let Err(err) = hotkeys::register(app.handle()) {
                eprintln!("[hotkeys] failed to register bookmark hotkey (Ctrl+Shift+F10): {err:?}");
            }

            process::monitor::spawn(app.handle().clone());

            // Probe for the best available hardware encoder once at startup
            // so the first recording doesn't pay the probing cost.
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let encoder = recorder::encoder::probe_best_encoder(&handle).await;
                handle.state::<recorder::RecorderState>().set_encoder(encoder);
                println!("[recorder] selected encoder: {encoder:?}");
                let _ = handle.emit("encoder-detected", encoder);
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            // Keep the app running quietly in the tray instead of quitting
            // when the user closes the main window.
            if let WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
