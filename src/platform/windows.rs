//! Windows: the focused window (`GetForegroundWindow`), idle time (`GetLastInputInfo`) and the
//! lock state of the session (`WTSQuerySessionInformation`), plus the Windows plumbing the rest
//! of codeclock needs: opening a URL, one tracker per session, starting with the session and
//! running without a console window.

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::ptr::{null, null_mut};

use anyhow::{Context, Result, bail, ensure};
use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HWND};
use windows_sys::Win32::System::Console::GetConsoleProcessList;
use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RegSetKeyValueW};
use windows_sys::Win32::System::RemoteDesktop::{
    WTS_CURRENT_SERVER_HANDLE, WTS_CURRENT_SESSION, WTS_SESSIONSTATE_LOCK, WTSFreeMemory, WTSINFOEXW,
    WTSQuerySessionInformationW, WTSSessionInfoEx,
};
use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::System::Threading::{
    CREATE_NEW_PROCESS_GROUP, CreateMutexW, DETACHED_PROCESS, OpenMutexW, OpenProcess,
    PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW, SYNCHRONIZATION_SYNCHRONIZE,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, SW_SHOWNORMAL,
};

use super::{FocusSource, WindowInfo};

/// Set on the copy of `codeclock run` that runs in the background, which logs to a file.
pub const BACKGROUND_ENV: &str = "CODECLOCK_BACKGROUND";

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE: &str = "codeclock";
/// Held by the running tracker; `Local\` makes it one per session.
const INSTANCE_LOCK: &str = r"Local\codeclock-run";

/// A NUL-terminated UTF-16 string for the `W` functions.
pub fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain(std::iter::once(0)).collect()
}

pub struct WindowsFocus;

impl WindowsFocus {
    /// Class, title and process of one window.
    pub fn info(hwnd: HWND) -> Result<WindowInfo> {
        let mut pid = 0u32;
        // SAFETY: plain calls on a window handle; Windows checks that it is valid and every
        // buffer passed is as long as the length given with it.
        unsafe {
            if GetWindowThreadProcessId(hwnd, &mut pid) == 0 {
                bail!("no window {hwnd:?}");
            }
            let mut class = [0u16; 256];
            let n = GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32).max(0) as usize;
            let len = GetWindowTextLengthW(hwnd).max(0) as usize;
            let mut title = vec![0u16; len + 1];
            let t = GetWindowTextW(hwnd, title.as_mut_ptr(), title.len() as i32).max(0) as usize;
            Ok(WindowInfo {
                class: String::from_utf16_lossy(&class[..n]),
                title: String::from_utf16_lossy(&title[..t]),
                pid: (pid != 0).then_some(pid),
            })
        }
    }
}

impl FocusSource for WindowsFocus {
    fn name(&self) -> &'static str {
        "windows"
    }

    fn focused(&mut self) -> Result<Option<WindowInfo>> {
        // SAFETY: no arguments; returns null while no window has focus (switching, locked).
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.is_null() {
            return Ok(None);
        }
        // The window may close between the two calls: treat that as no focus.
        Ok(Self::info(hwnd).ok())
    }
}

/// The executable name of a process without its folder and `.exe`, empty when unknown (a
/// process of another user, or one that already exited).
pub fn process_name(pid: u32) -> String {
    // SAFETY: the handle is checked before use and closed once; the buffer length is passed in.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return String::new();
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(h);
        if ok == 0 {
            return String::new();
        }
        let path = PathBuf::from(String::from_utf16_lossy(&buf[..len as usize]));
        path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
    }
}

/// Idle time and screen lock of the current Windows session.
pub struct Session;

impl Session {
    pub fn connect() -> Result<Self> {
        Ok(Session)
    }

    pub fn idle_method(&self) -> &'static str {
        "windows"
    }

    /// Seconds since the last keyboard or mouse input in this session.
    pub fn idle_secs(&mut self) -> Option<u64> {
        let mut info = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        // SAFETY: `info` is a valid LASTINPUTINFO with its size set.
        if unsafe { GetLastInputInfo(&mut info) } == 0 {
            return None;
        }
        // Both are milliseconds since boot that wrap after 49.7 days; the difference does not.
        let now = unsafe { GetTickCount() };
        Some(u64::from(now.wrapping_sub(info.dwTime)) / 1000)
    }

    /// Whether this session is locked (false when unknown).
    pub fn locked(&self) -> bool {
        let mut buf = null_mut();
        let mut bytes = 0u32;
        // SAFETY: on success Windows allocates a WTSINFOEXW that we read once and free.
        unsafe {
            let ok = WTSQuerySessionInformationW(
                WTS_CURRENT_SERVER_HANDLE,
                WTS_CURRENT_SESSION,
                WTSSessionInfoEx,
                &mut buf,
                &mut bytes,
            );
            if ok == 0 || buf.is_null() {
                return false;
            }
            let locked = bytes as usize >= size_of::<WTSINFOEXW>() && {
                let info = &*(buf as *const WTSINFOEXW);
                info.Level == 1 && info.Data.WTSInfoExLevel1.SessionFlags == WTS_SESSIONSTATE_LOCK as i32
            };
            WTSFreeMemory(buf.cast());
            locked
        }
    }
}

/// Opens a URL with the default browser.
pub fn open_url(url: &str) -> Result<()> {
    let (verb, file) = (wide("open"), wide(url));
    // SAFETY: both strings are NUL-terminated and outlive the call.
    let r = unsafe { ShellExecuteW(null_mut(), verb.as_ptr(), file.as_ptr(), null(), null(), SW_SHOWNORMAL) };
    // Values up to 32 are errors.
    ensure!(r as usize > 32, "ShellExecute failed ({})", r as usize);
    Ok(())
}

/// Takes this session's tracker lock for as long as the process runs, so the autostart copy
/// and one started by hand never count the same time twice.
pub fn claim_single_instance() -> Result<()> {
    let name = wide(INSTANCE_LOCK);
    // SAFETY: the name is NUL-terminated; the handle is kept open on purpose until exit.
    unsafe {
        let h = CreateMutexW(null(), 0, name.as_ptr());
        if h.is_null() {
            bail!("could not create the instance lock: error {}", GetLastError());
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            CloseHandle(h);
            bail!("codeclock is already running in this session (see its icon in the notification area)");
        }
    }
    Ok(())
}

/// Whether a tracker already runs in this session, without taking its lock.
pub fn already_running() -> bool {
    let name = wide(INSTANCE_LOCK);
    // SAFETY: the name is NUL-terminated; a handle we get is closed at once.
    unsafe {
        let h = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, name.as_ptr());
        if h.is_null() {
            return false;
        }
        CloseHandle(h);
        true
    }
}

/// Whether this process has a console window of its own, i.e. it was started from Explorer,
/// a shortcut or the autostart entry rather than from a terminal.
pub fn owns_console() -> bool {
    let mut pids = [0u32; 2];
    // SAFETY: the buffer holds the 2 entries announced.
    unsafe { GetConsoleProcessList(pids.as_mut_ptr(), pids.len() as u32) == 1 }
}

/// Whether this process is the background copy started by `start_in_background`.
pub fn in_background() -> bool {
    std::env::var_os(BACKGROUND_ENV).is_some()
}

/// Starts `codeclock run` again without a console, detached from this process.
pub fn start_in_background() -> Result<()> {
    let exe = std::env::current_exe().context("finding the codeclock executable")?;
    Command::new(exe)
        .arg("run")
        .env(BACKGROUND_ENV, "1")
        .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("starting codeclock in the background")?;
    Ok(())
}

/// Starts `<exe> run` at every sign-in (`HKCU\...\Run`), returning the registry key it wrote.
pub fn install_autostart(exe: &Path) -> Result<String> {
    let command = wide(format!("\"{}\" run", exe.display()));
    let (key, value) = (wide(RUN_KEY), wide(RUN_VALUE));
    // SAFETY: all strings are NUL-terminated; the data length is in bytes, NUL included.
    let r = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            REG_SZ,
            command.as_ptr().cast(),
            (command.len() * 2) as u32,
        )
    };
    ensure!(r == 0, "writing HKCU\\{RUN_KEY}\\{RUN_VALUE} failed: error {r}");
    Ok(format!(r"HKCU\{RUN_KEY}\{RUN_VALUE}"))
}
