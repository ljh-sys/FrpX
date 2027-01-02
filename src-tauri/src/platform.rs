//! Platform-specific process control and executable permissions.

use std::path::Path;
use std::process::Command;

pub const FRPC_BINARY_NAME: &str = if cfg!(windows) { "frpc.exe" } else { "frpc" };

/// CREATE_NO_WINDOW
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[cfg(windows)]
fn hide_window(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

/// Put frpc in its own process group (Unix) or hide its console window (Windows).
#[cfg(unix)]
pub fn configure_process(cmd: &mut Command) {
    use std::os::unix::process::CommandExt;
    cmd.process_group(0);
}

#[cfg(windows)]
pub fn configure_process(cmd: &mut Command) {
    hide_window(cmd);
}

/// Ensure the frpc binary can be executed.
#[cfg(unix)]
pub fn ensure_executable(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
}

#[cfg(windows)]
pub fn ensure_executable(path: &Path) -> std::io::Result<()> {
    // Clear read-only and strip Mark-of-the-Web so security tools are less
    // likely to refuse execution of the freshly written frpc.exe.
    let mut perms = std::fs::metadata(path)?.permissions();
    if perms.readonly() {
        perms.set_readonly(false);
        std::fs::set_permissions(path, perms)?;
    }
    let zone = format!("{}:Zone.Identifier", path.display());
    let _ = std::fs::remove_file(zone);
    Ok(())
}

/// Terminate all frpc processes owned by the current user.
/// On Linux we scan /proc directly so it works without pkill/killall installed.
#[cfg(target_os = "linux")]
pub fn kill_all_frpc() {
    use std::os::unix::fs::MetadataExt;
    use std::time::{Duration, Instant};

    let my_uid = unsafe { libc::getuid() };
    let mut pids: Vec<i32> = Vec::new();
    let Ok(entries) = std::fs::read_dir("/proc") else { return };
    for entry in entries.flatten() {
        let Some(pid) = entry.file_name().to_str().and_then(|s| s.parse::<i32>().ok()) else {
            continue;
        };
        if pid <= 1 || pid == std::process::id() as i32 {
            continue;
        }
        let proc_dir = entry.path();
        let Ok(meta) = std::fs::metadata(&proc_dir) else { continue };
        if meta.uid() != my_uid {
            continue;
        }
        let Ok(comm) = std::fs::read_to_string(proc_dir.join("comm")) else { continue };
        if comm.trim() == "frpc" {
            pids.push(pid);
        }
    }
    if pids.is_empty() {
        return;
    }

    // Ask processes to exit gracefully first.
    for &pid in &pids {
        unsafe { libc::kill(pid, libc::SIGTERM) };
    }
    let deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline {
        if !pids.iter().any(|&pid| unsafe { libc::kill(pid, 0) == 0 }) {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    // Force kill remaining processes.
    for &pid in &pids {
        if unsafe { libc::kill(pid, 0) == 0 } {
            unsafe { libc::kill(pid, libc::SIGKILL) };
        }
    }
}

#[cfg(target_os = "macos")]
pub fn kill_all_frpc() {
    let _ = Command::new("pkill").args(["-x", "frpc"]).status();
}

#[cfg(windows)]
pub fn kill_all_frpc() {
    let mut cmd = Command::new("taskkill");
    cmd.args(["/F", "/IM", FRPC_BINARY_NAME]);
    hide_window(&mut cmd);
    let _ = cmd.status();
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub fn kill_all_frpc() {}

/// Force-kill a single process by pid (used when graceful stop times out).
#[cfg(unix)]
pub fn force_kill_pid(pid: u32) {
    unsafe { libc::kill(pid as i32, libc::SIGKILL) };
}

#[cfg(windows)]
pub fn force_kill_pid(pid: u32) {
    let mut cmd = Command::new("taskkill");
    cmd.args(["/F", "/PID", &pid.to_string()]);
    hide_window(&mut cmd);
    let _ = cmd.status();
}
