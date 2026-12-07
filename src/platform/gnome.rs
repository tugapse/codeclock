//! Focused window through GNOME Shell (GNOME 45 and later, Wayland and X11).
//!
//! GNOME does not let apps see the focused window on Wayland, so codeclock installs a small
//! GNOME Shell extension that exports one D-Bus method on GNOME Shell's own connection. Calls
//! go to `org.gnome.Shell`, a name only GNOME Shell can own, so the answer comes from the shell.
//!
//! GNOME Shell only finds new extensions when it starts, so after the first install the
//! extension loads at the next login. Until then (and while the extension is disabled, for
//! example on the lock screen) this source falls back to X11, which sees XWayland apps.

use std::path::PathBuf;
use std::process::Command;

use anyhow::{bail, Context, Result};
use zbus::blocking::Connection;

use super::x11::X11Focus;
use super::{FocusSource, WindowInfo};

const SHELL: &str = "org.gnome.Shell";
const PATH: &str = "/io/github/tugapse/Codeclock";
const IFACE: &str = "io.github.tugapse.Codeclock.Focus";
pub const UUID: &str = "codeclock@tugapse.github.io";

const FILES: [(&str, &str); 2] = [
    ("metadata.json", include_str!("gnome_extension/metadata.json")),
    ("extension.js", include_str!("gnome_extension/extension.js")),
];

pub struct GnomeFocus {
    conn: Connection,
    x11: Option<X11Focus>,
    /// Whether the last answer came from the extension (else from X11).
    extension: bool,
}

impl GnomeFocus {
    /// Works when GNOME Shell is on the session bus. Installs and enables the extension when needed.
    pub fn connect() -> Result<Self> {
        let conn = Connection::session().context("connecting to the D-Bus session bus")?;
        let dbus = zbus::blocking::fdo::DBusProxy::new(&conn)?;
        if !dbus.name_has_owner(SHELL.try_into()?).unwrap_or(false) {
            bail!("{SHELL} is not on the session bus (not a GNOME session?)");
        }
        let mut me = GnomeFocus { conn, x11: X11Focus::connect().ok(), extension: false };
        if me.ask_shell().is_err() {
            match install_extension() {
                Ok(true) => log::warn!(
                    "installed the codeclock GNOME Shell extension: log out and back in to load it; \
                     until then only XWayland windows are seen"
                ),
                Ok(false) => log::warn!(
                    "the codeclock GNOME Shell extension is installed but not loaded: log out and back \
                     in, and check that user extensions are allowed; until then only XWayland windows are seen"
                ),
                Err(e) => log::warn!("could not install the codeclock GNOME Shell extension: {e:#}"),
            }
        }
        Ok(me)
    }

    fn ask_shell(&mut self) -> Result<Option<WindowInfo>> {
        let reply = self.conn.call_method(Some(SHELL), PATH, Some(IFACE), "FocusedWindow", &())?;
        let (title, class, pid): (String, String, u32) = reply.body().deserialize()?;
        Ok(window_from(title, class, pid))
    }
}

fn window_from(title: String, class: String, pid: u32) -> Option<WindowInfo> {
    if title.is_empty() && class.is_empty() {
        return None;
    }
    Some(WindowInfo { class, title, pid: Some(pid).filter(|p| *p > 0) })
}

impl FocusSource for GnomeFocus {
    fn name(&self) -> &'static str {
        if self.extension { "gnome" } else { "gnome (extension not loaded, x11)" }
    }

    fn focused(&mut self) -> Result<Option<WindowInfo>> {
        match self.ask_shell() {
            Ok(w) => {
                if !self.extension {
                    log::info!("the codeclock GNOME Shell extension answers");
                }
                self.extension = true;
                Ok(w)
            }
            Err(e) => {
                if self.extension {
                    log::info!("the codeclock GNOME Shell extension stopped answering: {e:#}");
                }
                self.extension = false;
                // An X11 error is not worth dropping this source for: the extension may come back.
                Ok(self.x11.as_mut().and_then(|x| x.focused().ok()).flatten())
            }
        }
    }
}

fn extension_dir() -> Result<PathBuf> {
    let data = dirs::data_dir().context("no data directory")?;
    Ok(data.join("gnome-shell/extensions").join(UUID))
}

/// Writes the extension files (when missing or outdated) and adds it to GNOME's enabled
/// extensions. Returns whether anything changed.
pub fn install_extension() -> Result<bool> {
    let dir = extension_dir()?;
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    let mut changed = false;
    for (name, content) in FILES {
        let path = dir.join(name);
        if std::fs::read_to_string(&path).ok().as_deref() != Some(content) {
            std::fs::write(&path, content).with_context(|| format!("writing {}", path.display()))?;
            changed = true;
        }
    }

    let current = gsettings(&["get", "org.gnome.shell", "enabled-extensions"])?;
    let mut enabled = parse_strv(&current);
    if !enabled.iter().any(|u| u == UUID) {
        enabled.push(UUID.to_string());
        gsettings(&["set", "org.gnome.shell", "enabled-extensions", &format_strv(&enabled)])?;
        changed = true;
    }
    if gsettings(&["get", "org.gnome.shell", "disable-user-extensions"])?.trim() == "true" {
        log::warn!("GNOME has user extensions turned off: turn them on in the Extensions app");
    }
    Ok(changed)
}

fn gsettings(args: &[&str]) -> Result<String> {
    let out = Command::new("gsettings").args(args).output().context("running gsettings")?;
    if !out.status.success() {
        bail!("gsettings {}: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

/// Reads a GVariant string array as gsettings prints it: `['a', 'b']` or `@as []`.
fn parse_strv(s: &str) -> Vec<String> {
    s.split('\'').skip(1).step_by(2).map(str::to_string).collect()
}

fn format_strv(items: &[String]) -> String {
    let quoted: Vec<String> = items.iter().map(|i| format!("'{i}'")).collect();
    format!("[{}]", quoted.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strv_round_trip() {
        assert!(parse_strv("@as []\n").is_empty());
        let v = parse_strv("['ubuntu-dock@ubuntu.com', 'ding@rastersoft.com']\n");
        assert_eq!(v, ["ubuntu-dock@ubuntu.com", "ding@rastersoft.com"]);
        assert_eq!(format_strv(&v), "['ubuntu-dock@ubuntu.com', 'ding@rastersoft.com']");
    }

    #[test]
    fn answers_become_windows() {
        let w = window_from("main.rs - shop - Visual Studio Code".into(), "Code".into(), 4242).unwrap();
        assert_eq!((w.class.as_str(), w.pid), ("Code", Some(4242)));
        assert_eq!(window_from("".into(), "".into(), 0), None);
        assert_eq!(window_from("x".into(), "y".into(), 0).unwrap().pid, None);
    }

    #[test]
    fn extension_matches_this_module() {
        let (_, js) = FILES[1];
        assert!(js.contains(&format!("'{PATH}'")) && js.contains(IFACE) && js.contains("FocusedWindow"));
        assert!(FILES[0].1.contains(&format!("\"{UUID}\"")));
    }
}
