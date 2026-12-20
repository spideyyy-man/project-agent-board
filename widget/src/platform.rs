use rune::WindowHandle;
use std::sync::{Mutex, MutexGuard};

pub static WINDOW: Mutex<Option<WindowHandle>> = Mutex::new(None);
pub static INITIAL: Mutex<Option<(i32, i32)>> = Mutex::new(None);

pub fn window_guard() -> MutexGuard<'static, Option<WindowHandle>> {
    WINDOW
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(windows)]
mod win32 {
    #[repr(C)]
    pub struct Point {
        pub x: i32,
        pub y: i32,
    }

    #[repr(C)]
    pub struct Rect {
        pub left: i32,
        pub top: i32,
        pub right: i32,
        pub bottom: i32,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        pub fn GetCursorPos(point: *mut Point) -> i32;
        pub fn GetWindowRect(hwnd: isize, rect: *mut Rect) -> i32;
        pub fn GetAsyncKeyState(vkey: i32) -> i16;
        pub fn EnumWindows(
            callback: unsafe extern "system" fn(isize, isize) -> i32,
            lparam: isize,
        ) -> i32;
        pub fn GetWindowThreadProcessId(hwnd: isize, pid: *mut u32) -> u32;
        pub fn IsWindowVisible(hwnd: isize) -> i32;
    }
}

#[cfg(windows)]
static WIDGET_HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

#[cfg(windows)]
unsafe extern "system" fn find_widget_window(hwnd: isize, _lparam: isize) -> i32 {
    use std::sync::atomic::Ordering;
    let mut pid = 0u32;
    unsafe { win32::GetWindowThreadProcessId(hwnd, &mut pid) };
    if pid != std::process::id() || unsafe { win32::IsWindowVisible(hwnd) } == 0 {
        return 1;
    }
    let mut rect = win32::Rect {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    unsafe { win32::GetWindowRect(hwnd, &mut rect) };
    if rect.right > rect.left && rect.bottom > rect.top {
        WIDGET_HWND.store(hwnd, Ordering::Relaxed);
        return 0;
    }
    1
}

#[cfg(windows)]
pub fn cursor_over_window() -> bool {
    use std::sync::atomic::Ordering;

    let mut point = win32::Point { x: 0, y: 0 };
    unsafe {
        if win32::GetCursorPos(&mut point) == 0 {
            return false;
        }
    }
    if let Some(p) = window_guard().as_ref().and_then(|h| h.placement()) {
        let (w, h) = (p.content_size.0 as i32, p.content_size.1 as i32);
        if w > 0 && h > 0 {
            let (x, y) = p.content_position;
            return point.x >= x && point.x < x + w && point.y >= y && point.y < y + h;
        }
    }

    let mut hwnd = WIDGET_HWND.load(Ordering::Relaxed);
    if hwnd == 0 {
        unsafe { win32::EnumWindows(find_widget_window, 0) };
        hwnd = WIDGET_HWND.load(Ordering::Relaxed);
        if hwnd == 0 {
            return false;
        }
    }
    let mut rect = win32::Rect {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    unsafe {
        if win32::GetWindowRect(hwnd, &mut rect) == 0 {
            WIDGET_HWND.store(0, Ordering::Relaxed);
            return false;
        }
    }
    point.x >= rect.left && point.x < rect.right && point.y >= rect.top && point.y < rect.bottom
}

#[cfg(not(windows))]
pub fn cursor_over_window() -> bool {
    false
}

#[cfg(windows)]
pub fn lbutton_down() -> bool {
    unsafe { win32::GetAsyncKeyState(0x01) < 0 }
}

#[cfg(not(windows))]
pub fn lbutton_down() -> bool {
    false
}
