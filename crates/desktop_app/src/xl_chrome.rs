//! The dedicated desk Chrome.
//!
//! Trends Desk reads run in their own Chrome profile
//! (`%LOCALAPPDATA%\Termy XL\desk-chrome`), launched minimized and parked
//! off-screen, so they never open, close, or focus anything in Jeremy's
//! everyday Chrome. On exit we kill only the instance we started.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// `%LOCALAPPDATA%\Termy XL\desk-chrome` — the desk profile's user-data-dir.
pub fn desk_chrome_dir() -> Option<PathBuf> {
    dirs::data_local_dir().map(|base| base.join("Termy XL").join("desk-chrome"))
}

/// Chrome flags: our own profile dir, no first-run, started minimized and
/// parked off-screen. Pure so it can be unit-tested.
pub fn chrome_args(profile_dir: &Path) -> Vec<String> {
    vec![
        format!("--user-data-dir={}", profile_dir.display()),
        "--no-first-run".to_string(),
        "--start-minimized".to_string(),
        "--window-position=-32000,-32000".to_string(),
    ]
}

pub fn find_chrome() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    for key in ["PROGRAMFILES", "PROGRAMFILES(X86)", "LOCALAPPDATA"] {
        if let Ok(base) = std::env::var(key) {
            candidates.push(PathBuf::from(base).join("Google/Chrome/Application/chrome.exe"));
        }
    }
    candidates.into_iter().find(|path| path.is_file())
}

/// Launch the desk Chrome hidden, minimized and off-screen. Returns the
/// child so the caller can kill exactly this instance on exit. Best-effort:
/// a missing Chrome returns `None` and the desk shows the setup prompt.
pub fn launch_desk_chrome() -> Option<Child> {
    let dir = desk_chrome_dir()?;
    let exe = find_chrome()?;
    let mut command = Command::new(exe);
    command
        .args(chrome_args(&dir))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    command.creation_flags(CREATE_NO_WINDOW);
    command.spawn().ok()
}

/// Kill only the Chrome instance we launched (and its child processes).
pub fn kill_desk_chrome(child: &mut Child) {
    #[cfg(windows)]
    {
        let pid = child.id().to_string();
        let mut command = Command::new("taskkill");
        command
            .args(["/PID", &pid, "/T", "/F"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let _ = command.creation_flags(CREATE_NO_WINDOW);
        let _ = command.status();
    }
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desk_chrome_args_are_our_own_offscreen_profile() {
        let dir = Path::new(r"C:\Users\jpana\AppData\Local\Termy XL\desk-chrome");
        let args = chrome_args(dir);
        assert!(
            args.iter()
                .any(|arg| arg.starts_with("--user-data-dir=") && arg.contains("desk-chrome"))
        );
        assert!(args.iter().any(|arg| arg == "--no-first-run"));
        assert!(args.iter().any(|arg| arg == "--start-minimized"));
        assert!(args.iter().any(|arg| arg == "--window-position=-32000,-32000"));
        assert!(!args.iter().any(|arg| arg == "--new-window"));
    }
}
