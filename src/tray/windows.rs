//! The tray icon on Windows: an icon in the notification area (`Shell_NotifyIcon`), owned by a
//! hidden window on a thread of its own that runs the window's message loop.
//!
//! - Left click opens the dashboard; right click shows the menu (today per project, Open
//!   history, Quit), the same as on Linux.
//! - The icon is drawn here, at the size the taskbar uses: green with a play mark while
//!   counting, grey with a pause mark otherwise.
//! - When Explorer restarts it broadcasts `TaskbarCreated`, and the icon is added again.

use std::cell::RefCell;
use std::ptr::{null, null_mut};
use std::sync::{Arc, Mutex, MutexGuard, mpsc};

use anyhow::{Result, anyhow, bail};
use windows_sys::Win32::Foundation::{ERROR_CLASS_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForSystem, GetSystemMetricsForDpi, SetThreadDpiAwarenessContext,
};
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconFromResourceEx, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyMenu,
    DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW, HICON, LR_DEFAULTCOLOR, MF_GRAYED, MF_SEPARATOR,
    MF_STRING, MSG, PostMessageW, RegisterClassW, RegisterWindowMessageW, SM_CXSMICON, SetForegroundWindow,
    TPM_BOTTOMALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, TranslateMessage, WM_APP, WM_LBUTTONUP, WM_NULL,
    WM_RBUTTONUP, WNDCLASSW, WS_OVERLAPPED,
};

use super::{CodeclockTray, TrayState, open_url};
use crate::platform::windows::wide;
use crate::report::fmt_dur;

/// Mouse events on the icon.
const WM_TRAY: u32 = WM_APP + 1;
/// The state changed: redraw the tooltip and the icon.
const WM_REFRESH: u32 = WM_APP + 2;
const ICON_ID: u32 = 1;
const CMD_OPEN: i32 = 1;
const CMD_QUIT: i32 = 2;

type Shared = Arc<Mutex<CodeclockTray>>;

/// What the window procedure needs. Lives on the tray thread; cloned out of `TRAY` before use so
/// that nothing stays borrowed while a menu runs its own message loop.
#[derive(Clone)]
struct Tray {
    shared: Shared,
    playing: HICON,
    paused: HICON,
    taskbar_created: u32,
}

thread_local! {
    static TRAY: RefCell<Option<Tray>> = const { RefCell::new(None) };
}

/// Lets the tracker change what the icon shows, from its own thread.
pub struct Handle {
    shared: Shared,
    /// The tray window, as a number: window handles are pointers, which are not `Send`.
    hwnd: usize,
}

impl Handle {
    pub fn update(&self, f: impl FnOnce(&mut CodeclockTray)) {
        f(&mut lock(&self.shared));
        // SAFETY: posting to our own window; harmless if it is already gone.
        unsafe { PostMessageW(self.hwnd as HWND, WM_REFRESH, 0, 0) };
    }
}

impl Drop for Handle {
    /// Removes the icon when the tracker stops, rather than leaving it until the mouse passes over it.
    fn drop(&mut self) {
        // SAFETY: the data names our window and icon id; nothing else is read.
        unsafe { Shell_NotifyIconW(NIM_DELETE, &base_data(self.hwnd as HWND)) };
    }
}

impl CodeclockTray {
    /// Adds the icon. Fails while there is no notification area (Explorer not running yet).
    pub fn spawn(self) -> Result<Handle> {
        let shared = Arc::new(Mutex::new(self));
        let (tx, rx) = mpsc::channel::<Result<usize>>();
        let for_thread = shared.clone();
        std::thread::Builder::new().name("tray".into()).spawn(move || {
            // SAFETY: the window, its icons and the menu are created and used on this thread only.
            match unsafe { create(for_thread) } {
                Ok(hwnd) => {
                    let _ = tx.send(Ok(hwnd as usize));
                    unsafe { message_loop() };
                }
                Err(e) => {
                    let _ = tx.send(Err(e));
                }
            }
        })?;
        let hwnd = rx.recv().map_err(|_| anyhow!("the tray thread stopped"))??;
        Ok(Handle { shared, hwnd })
    }
}

fn lock(shared: &Shared) -> MutexGuard<'_, CodeclockTray> {
    shared.lock().unwrap_or_else(|e| e.into_inner())
}

unsafe fn create(shared: Shared) -> Result<HWND> {
    unsafe {
        // Sharp icon and menu on scaled displays: this thread's windows handle their own DPI.
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let instance = GetModuleHandleW(null());
        let class = wide("codeclock-tray");
        let mut wc: WNDCLASSW = std::mem::zeroed();
        wc.lpfnWndProc = Some(wndproc);
        wc.hInstance = instance;
        wc.lpszClassName = class.as_ptr();
        // A retry after a failed attempt finds the class already registered.
        if RegisterClassW(&wc) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
            bail!("could not register the tray window class: error {}", GetLastError());
        }
        // A hidden top-level window rather than a message-only one: only top-level windows
        // receive the `TaskbarCreated` broadcast.
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            class.as_ptr(),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if hwnd.is_null() {
            bail!("could not create the tray window: error {}", GetLastError());
        }
        let size = GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForSystem()).clamp(16, 256);
        let tray = Tray {
            shared,
            playing: draw_icon(size, true),
            paused: draw_icon(size, false),
            taskbar_created: RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
        };
        if Shell_NotifyIconW(NIM_ADD, &icon_data(hwnd, &tray)) == 0 {
            DestroyWindow(hwnd);
            DestroyIcon(tray.playing);
            DestroyIcon(tray.paused);
            bail!("no notification area to add the icon to");
        }
        TRAY.with(|t| *t.borrow_mut() = Some(tray));
        Ok(hwnd)
    }
}

unsafe fn message_loop() {
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let tray = TRAY.with(|t| t.borrow().clone());
    unsafe {
        let Some(tray) = tray else {
            // Messages sent while the window is being created, before the icon exists.
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        };
        match msg {
            WM_TRAY => {
                match lparam as u32 {
                    WM_LBUTTONUP => {
                        let url = lock(&tray.shared).dashboard.clone();
                        if let Some(url) = url {
                            open_url(&url);
                        }
                    }
                    WM_RBUTTONUP => show_menu(hwnd, &tray),
                    _ => {}
                }
                0
            }
            WM_REFRESH => {
                Shell_NotifyIconW(NIM_MODIFY, &icon_data(hwnd, &tray));
                0
            }
            m if m != 0 && m == tray.taskbar_created => {
                Shell_NotifyIconW(NIM_ADD, &icon_data(hwnd, &tray));
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

/// Today's projects, as the menu lists them.
fn project_lines(state: &TrayState) -> Vec<String> {
    if state.today.is_empty() {
        return vec!["No time yet today".into()];
    }
    state.today.iter().map(|(p, s)| format!("{p}   {}", fmt_dur(*s))).collect()
}

unsafe fn show_menu(hwnd: HWND, tray: &Tray) {
    // Copy what the menu shows: the lock must not be held while the menu is open, or a refresh
    // arriving meanwhile on this same thread would wait for it forever.
    let (headline, lines, dashboard) = {
        let t = lock(&tray.shared);
        (t.state.headline(), project_lines(&t.state), t.dashboard.clone())
    };
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        // "&" marks a keyboard shortcut in menus; "&&" is a literal one.
        let add = |flags, id: i32, text: &str| {
            let text = wide(text.replace('&', "&&"));
            AppendMenuW(menu, flags, id as usize, text.as_ptr());
        };
        add(MF_STRING | MF_GRAYED, 0, &headline);
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        for line in &lines {
            add(MF_STRING | MF_GRAYED, 0, line);
        }
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        if dashboard.is_some() {
            add(MF_STRING, CMD_OPEN, "Open history");
        }
        add(MF_STRING, CMD_QUIT, "Quit");

        let mut at = POINT { x: 0, y: 0 };
        GetCursorPos(&mut at);
        // Without this the menu stays open after a click elsewhere (documented Shell quirk).
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
            at.x,
            at.y,
            0,
            hwnd,
            null(),
        );
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);

        match cmd {
            CMD_OPEN => {
                if let Some(url) = dashboard {
                    open_url(&url);
                }
            }
            CMD_QUIT => {
                Shell_NotifyIconW(NIM_DELETE, &base_data(hwnd));
                std::process::exit(0);
            }
            _ => {}
        }
    }
}

/// The fields that name our icon, enough to delete it.
fn base_data(hwnd: HWND) -> NOTIFYICONDATAW {
    // SAFETY: NOTIFYICONDATAW is plain data, for which all zeros is a valid value.
    let mut d: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    d.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    d.hWnd = hwnd;
    d.uID = ICON_ID;
    d
}

/// Icon, tooltip and callback for the current state.
fn icon_data(hwnd: HWND, tray: &Tray) -> NOTIFYICONDATAW {
    let t = lock(&tray.shared);
    let mut d = base_data(hwnd);
    d.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    d.uCallbackMessage = WM_TRAY;
    d.hIcon = if t.state.current.is_some() { tray.playing } else { tray.paused };
    // The tooltip holds 127 characters: the headline, then today's projects while they fit.
    let mut tip = t.state.headline();
    for (p, s) in &t.state.today {
        tip.push_str(&format!("\n{p}: {}", fmt_dur(*s)));
    }
    let units: Vec<u16> = tip.encode_utf16().take(d.szTip.len() - 1).collect();
    d.szTip[..units.len()].copy_from_slice(&units);
    d
}

/// A round icon of `size` pixels: green with a play mark, or grey with a pause mark.
fn draw_icon(size: i32, playing: bool) -> HICON {
    let res = icon_resource(size as usize, playing);
    // SAFETY: the buffer is a complete icon resource of the length given.
    unsafe { CreateIconFromResourceEx(res.as_ptr(), res.len() as u32, 1, 0x0003_0000, size, size, LR_DEFAULTCOLOR) }
}

/// The icon as an icon resource, the format `CreateIconFromResourceEx` reads.
fn icon_resource(n: usize, playing: bool) -> Vec<u8> {
    const SAMPLES: usize = 4; // per side of each pixel, for smooth edges
    let s = n as f32;
    let (r, g, b): (u32, u32, u32) = if playing { (0x16, 0xa3, 0x4a) } else { (0x6b, 0x72, 0x80) };
    // The white mark, in fractions of the icon's size.
    let mark = |u: f32, v: f32| -> bool {
        if playing {
            // Triangle (0.38, 0.27), (0.38, 0.73), (0.75, 0.5).
            u >= 0.38 && (v - 0.5).abs() <= 0.23 * (0.75 - u) / 0.37
        } else {
            (0.27..=0.73).contains(&v) && ((0.31..=0.44).contains(&u) || (0.56..=0.69).contains(&u))
        }
    };

    let radius = s / 2.0;
    let mut pixels = vec![0u8; n * n * 4];
    for py in 0..n {
        for px in 0..n {
            let (mut inside, mut white) = (0u32, 0u32);
            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    let x = px as f32 + (sx as f32 + 0.5) / SAMPLES as f32;
                    let y = py as f32 + (sy as f32 + 0.5) / SAMPLES as f32;
                    if (x - radius).powi(2) + (y - radius).powi(2) <= radius * radius {
                        inside += 1;
                        white += u32::from(mark(x / s, y / s));
                    }
                }
            }
            if inside == 0 {
                continue;
            }
            let mix = |c: u32| ((c * (inside - white) + 255 * white) / inside) as u8;
            let alpha = (inside * 255 / (SAMPLES * SAMPLES) as u32) as u8;
            // Bitmaps are stored bottom-up, as blue, green, red, alpha.
            let i = ((n - 1 - py) * n + px) * 4;
            pixels[i..i + 4].copy_from_slice(&[mix(b), mix(g), mix(r), alpha]);
        }
    }

    // An icon resource: a BITMAPINFOHEADER declaring twice the height (colors, then mask), the
    // pixels, then the 1-bit AND mask, all zeros since the alpha channel decides.
    let mask = n.div_ceil(32) * 4 * n;
    let mut res = Vec::with_capacity(40 + pixels.len() + mask);
    for v in [40u32, n as u32, 2 * n as u32] {
        res.extend_from_slice(&v.to_le_bytes());
    }
    res.extend_from_slice(&1u16.to_le_bytes()); // planes
    res.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
    res.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    res.extend_from_slice(&((pixels.len() + mask) as u32).to_le_bytes());
    res.extend_from_slice(&[0u8; 16]); // resolution and palette: unused
    res.extend_from_slice(&pixels);
    res.resize(res.len() + mask, 0);
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_load_at_tray_sizes() {
        for size in [16, 20, 24, 32] {
            for playing in [true, false] {
                let icon = draw_icon(size, playing);
                assert!(!icon.is_null(), "{size} px, playing {playing}");
                unsafe { DestroyIcon(icon) };
            }
        }
    }
}
