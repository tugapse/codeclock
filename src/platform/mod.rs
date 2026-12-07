//! Signals from the desktop: the focused window, idle time and screen lock.
//!
//! Each desktop exposes the focused window differently, so focus sources are small modules
//! chosen at startup: KWin (KDE, Wayland or X11), GNOME Shell (through an extension, Wayland or
//! X11) and X11 (which also covers XWayland apps on other Wayland desktops) on Linux, Win32 on
//! Windows. Sway and Hyprland modules come later.

#[cfg(unix)]
pub mod gnome;
#[cfg(unix)]
pub mod kwin;
#[cfg(unix)]
pub mod session;
#[cfg(unix)]
pub mod wayland_idle;
#[cfg(windows)]
pub mod windows;
#[cfg(unix)]
pub mod x11;

#[cfg(unix)]
pub use session::Session;
#[cfg(windows)]
pub use windows::Session;

use std::path::PathBuf;

use anyhow::Result;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct WindowInfo {
    /// X11 `WM_CLASS` class (or app id on Wayland sources, or the Win32 window class).
    pub class: String,
    pub title: String,
    pub pid: Option<u32>,
}

impl WindowInfo {
    /// The process name (`/proc/<pid>/comm`), empty when unknown.
    #[cfg(unix)]
    pub fn process_name(&self) -> String {
        self.pid
            .and_then(|p| std::fs::read_to_string(format!("/proc/{p}/comm")).ok())
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    }

    /// The process's executable name without `.exe` (`Code` for VS Code), empty when unknown.
    #[cfg(windows)]
    pub fn process_name(&self) -> String {
        self.pid.map(windows::process_name).unwrap_or_default()
    }

    /// The working directory of the window's process.
    #[cfg(unix)]
    pub fn cwd(&self) -> Option<PathBuf> {
        self.pid.and_then(|p| std::fs::read_link(format!("/proc/{p}/cwd")).ok())
    }

    /// Windows has no supported way to read another process's working directory: projects
    /// are found from the window title only.
    #[cfg(windows)]
    pub fn cwd(&self) -> Option<PathBuf> {
        None
    }
}

pub trait FocusSource {
    fn name(&self) -> &'static str;
    /// The focused window, or `None` when no window (or a window this source cannot see) has focus.
    fn focused(&mut self) -> Result<Option<WindowInfo>>;
}

/// The first focus source that works on this desktop: KWin when it is running (KDE, on
/// Wayland or X11), GNOME Shell when it is running, else X11 (which also sees XWayland apps on
/// other Wayland desktops).
#[cfg(unix)]
pub fn detect_focus() -> Option<Box<dyn FocusSource>> {
    match kwin::KwinFocus::connect() {
        Ok(f) => return Some(Box::new(f)),
        Err(e) => log::debug!("no KWin focus source: {e:#}"),
    }
    match gnome::GnomeFocus::connect() {
        Ok(f) => return Some(Box::new(f)),
        Err(e) => log::debug!("no GNOME Shell focus source: {e:#}"),
    }
    match x11::X11Focus::connect() {
        Ok(f) => Some(Box::new(f)),
        Err(e) => {
            log::warn!("no X11 focus source: {e:#}");
            None
        }
    }
}

/// The foreground window, which Windows always tells the processes of the same session.
#[cfg(windows)]
pub fn detect_focus() -> Option<Box<dyn FocusSource>> {
    Some(Box::new(windows::WindowsFocus))
}

/// One window by id, focused or not: an X11 window id on Linux, a window handle on Windows.
#[cfg(unix)]
pub fn window_info(id: u64) -> Result<WindowInfo> {
    let id = u32::try_from(id).map_err(|_| anyhow::anyhow!("X11 window ids have 32 bits"))?;
    x11::X11Focus::connect()?.info(id)
}

/// One window by id, focused or not: an X11 window id on Linux, a window handle on Windows.
#[cfg(windows)]
pub fn window_info(id: u64) -> Result<WindowInfo> {
    windows::WindowsFocus::info(id as usize as _)
}
