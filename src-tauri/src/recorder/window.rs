use windows::Win32::Foundation::{BOOL, HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible,
};

/// A located game window: its raw handle (stored as `isize` since `HWND` is
/// not `Send`/`Sync`) and its title, used respectively for restoring input
/// focus later and for targeting FFmpeg's `gdigrab` capture.
#[derive(Debug, Clone)]
pub struct GameWindow {
    pub hwnd: isize,
    pub title: String,
}

struct FindContext {
    target_pid: u32,
    found: Option<GameWindow>,
}

/// Finds the first visible top-level window owned by the given process id.
pub fn find_game_window(pid: u32) -> Option<GameWindow> {
    let mut ctx = FindContext {
        target_pid: pid,
        found: None,
    };

    unsafe {
        let _ = EnumWindows(Some(enum_windows_proc), LPARAM(&mut ctx as *mut FindContext as isize));
    }

    ctx.found
}

unsafe extern "system" fn enum_windows_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam.0 as *mut FindContext);

    if !IsWindowVisible(hwnd).as_bool() {
        return BOOL(1);
    }

    let mut process_id: u32 = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut process_id));

    if process_id != ctx.target_pid {
        return BOOL(1);
    }

    let len = GetWindowTextLengthW(hwnd);
    if len <= 0 {
        return BOOL(1);
    }

    let mut buffer = vec![0u16; len as usize + 1];
    let copied = GetWindowTextW(hwnd, &mut buffer);
    if copied > 0 {
        let title = String::from_utf16_lossy(&buffer[..copied as usize]);
        if !title.trim().is_empty() {
            ctx.found = Some(GameWindow {
                hwnd: hwnd.0 as isize,
                title,
            });
            return BOOL(0); // stop enumeration, we found it
        }
    }

    BOOL(1)
}
