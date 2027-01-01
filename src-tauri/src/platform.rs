//! Platform-specific process control, executable permissions and OS proxy detection.

use std::path::Path;
use std::process::Command;
use url::Url;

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
pub fn ensure_executable(_path: &Path) -> std::io::Result<()> {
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

/// Read the OS-level proxy configuration, if any.
#[cfg(target_os = "linux")]
pub fn os_proxy() -> Option<Url> {
    let mode = gsettings("org.gnome.system.proxy", "mode")?;
    if mode != "manual" {
        return None;
    }
    let mut host = gsettings("org.gnome.system.proxy.https", "host").unwrap_or_default();
    let mut port = gsettings("org.gnome.system.proxy.https", "port").unwrap_or_default();
    if host.is_empty() {
        host = gsettings("org.gnome.system.proxy.http", "host").unwrap_or_default();
        port = gsettings("org.gnome.system.proxy.http", "port").unwrap_or_default();
    }
    proxy_url(&host, &port)
}

#[cfg(target_os = "macos")]
pub fn os_proxy() -> Option<Url> {
    let out = command_output(Command::new("scutil").arg("--proxy"))?;
    let mut values = std::collections::HashMap::new();
    for line in out.lines() {
        if let Some((key, value)) = line.split_once(':') {
            values.insert(key.trim().to_string(), value.trim().to_string());
        }
    }
    let pick = |prefix: &str| -> Option<Url> {
        if values.get(&format!("{prefix}Enable")).map(String::as_str) != Some("1") {
            return None;
        }
        let host = values.get(&format!("{prefix}Proxy"))?;
        let port = values.get(&format!("{prefix}Port")).cloned().unwrap_or_default();
        proxy_url(host, &port)
    };
    pick("HTTPS").or_else(|| pick("HTTP"))
}

#[cfg(windows)]
pub fn os_proxy() -> Option<Url> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;
    let key = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings")
        .ok()?;
    let value: String = key.get_value("ProxyServer").ok()?;
    parse_windows_proxy_server(&value)
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub fn os_proxy() -> Option<Url> {
    None
}

/// Build `http://host[:port]` from host/port parts (port 0 or empty is omitted).
fn proxy_url(host: &str, port: &str) -> Option<Url> {
    if host.is_empty() {
        return None;
    }
    let addr = if port.is_empty() || port == "0" {
        host.to_string()
    } else {
        format!("{host}:{port}")
    };
    Url::parse(&format!("http://{addr}")).ok()
}

/// Parse the Windows `ProxyServer` registry value.
/// Accepts "proxy:8080" or "http=proxy:8080;https=proxy:8443" forms.
#[cfg_attr(not(windows), allow(dead_code))] // used on Windows and in tests
pub fn parse_windows_proxy_server(value: &str) -> Option<Url> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    if !value.contains('=') {
        return Url::parse(&format!("http://{value}")).ok();
    }
    for prefix in ["https=", "http="] {
        for part in value.split(';') {
            if let Some(addr) = part.trim().strip_prefix(prefix) {
                if let Ok(u) = Url::parse(&format!("http://{addr}")) {
                    return Some(u);
                }
            }
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn gsettings(schema: &str, key: &str) -> Option<String> {
    let mut cmd = Command::new("gsettings");
    cmd.args(["get", schema, key]);
    let out = command_output_timeout(cmd, 800)?;
    Some(out.trim().trim_matches('\'').to_string())
}

#[cfg(target_os = "macos")]
fn command_output(cmd: &mut Command) -> Option<String> {
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Run a command with a timeout, returning stdout on success.
#[cfg(target_os = "linux")]
fn command_output_timeout(mut cmd: Command, timeout_ms: u64) -> Option<String> {
    use std::io::Read;
    use std::process::Stdio;
    use std::time::{Duration, Instant};

    cmd.stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = cmd.spawn().ok()?;
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    return None;
                }
                let mut out = String::new();
                child.stdout.take()?.read_to_string(&mut out).ok()?;
                return Some(out);
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(_) => return None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_proxy_plain() {
        let u = parse_windows_proxy_server("127.0.0.1:7890").unwrap();
        assert_eq!(u.as_str(), "http://127.0.0.1:7890/");
    }

    #[test]
    fn windows_proxy_prefers_https() {
        let u = parse_windows_proxy_server("http=127.0.0.1:80;https=127.0.0.1:443").unwrap();
        assert_eq!(u.host_str(), Some("127.0.0.1"));
        assert_eq!(u.port(), Some(443));
    }

    #[test]
    fn windows_proxy_http_fallback() {
        let u = parse_windows_proxy_server("ftp=host:21;http=host:8080").unwrap();
        assert_eq!(u.port(), Some(8080));
    }

    #[test]
    fn windows_proxy_empty() {
        assert!(parse_windows_proxy_server("").is_none());
        assert!(parse_windows_proxy_server("   ").is_none());
    }

    #[test]
    fn proxy_url_parts() {
        assert_eq!(proxy_url("h", "0").unwrap().as_str(), "http://h/");
        assert_eq!(proxy_url("h", "").unwrap().as_str(), "http://h/");
        assert_eq!(proxy_url("h", "8080").unwrap().as_str(), "http://h:8080/");
        assert!(proxy_url("", "8080").is_none());
    }
}
