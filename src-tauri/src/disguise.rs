//! A plain title and icon, so the window does not say what it is on the taskbar.

use tauri::{AppHandle, Manager};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateIconFromResourceEx, SendMessageW, HICON, ICON_BIG, ICON_SMALL, LR_DEFAULTCOLOR,
    WM_SETICON,
};

const SMALL: &[u8] = include_bytes!("../icons/notes-32.png");
const BIG: &[u8] = include_bytes!("../icons/notes-256.png");

/// `own` holds our real icons while the plain ones are shown.
pub fn apply(app: &AppHandle, on: bool, own: &mut Option<[isize; 2]>) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let _ = window.set_title(if on { "Notes" } else { "Kakurega" });
    let Ok(handle) = window.hwnd() else {
        return;
    };
    let set =
        |which, icon: isize| unsafe { SendMessageW(handle.0, WM_SETICON, which as usize, icon) };
    match (on, *own) {
        (true, None) => {
            *own = Some([
                set(ICON_SMALL, load(SMALL, 32)),
                set(ICON_BIG, load(BIG, 256)),
            ]);
        }
        (false, Some([small, big])) => {
            set(ICON_SMALL, small);
            set(ICON_BIG, big);
            *own = None;
        }
        _ => {}
    }
}

fn load(png: &[u8], size: i32) -> isize {
    let icon: HICON = unsafe {
        CreateIconFromResourceEx(
            png.as_ptr(),
            png.len() as u32,
            1,
            0x0003_0000,
            size,
            size,
            LR_DEFAULTCOLOR,
        )
    };
    icon as isize
}
