use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const OVERLAY_LABEL: &str = "overlay";
const OVERLAY_WIDTH: f64 = 420.0;
const OVERLAY_HEIGHT: f64 = 130.0;

/// Shows the bookmark note overlay, creating it on first use. Positioned
/// centered and always-on-top so it floats above the game.
pub fn show(app: &AppHandle, offset_secs: f64) {
    let window = match app.get_webview_window(OVERLAY_LABEL) {
        Some(window) => window,
        None => match create(app) {
            Ok(window) => window,
            Err(err) => {
                eprintln!("[overlay] failed to create overlay window: {err:?}");
                return;
            }
        },
    };

    let _ = window.show();
    let _ = window.set_focus();
    let _ = app.emit_to(OVERLAY_LABEL, "bookmark-pending", offset_secs);
}

fn create(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    WebviewWindowBuilder::new(
        app,
        OVERLAY_LABEL,
        WebviewUrl::App("index.html?window=overlay".into()),
    )
    .title("Bookmark")
    .inner_size(OVERLAY_WIDTH, OVERLAY_HEIGHT)
    .resizable(false)
    .decorations(false)
    .transparent(true)
    .always_on_top(true)
    .skip_taskbar(true)
    .center()
    .visible(false)
    .build()
}

/// Hides the overlay and hands focus back to the game window.
pub fn hide(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(OVERLAY_LABEL) {
        let _ = window.hide();
    }
    restore_game_focus(app);
}

fn restore_game_focus(app: &AppHandle) {
    use crate::recorder::RecorderState;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow;

    let Some(raw_hwnd) = app.state::<RecorderState>().game_hwnd() else {
        return;
    };

    unsafe {
        let _ = SetForegroundWindow(HWND(raw_hwnd as _));
    }
}
