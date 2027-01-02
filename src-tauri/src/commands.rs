//! Tauri commands exposed to the frontend (names/shapes are a fixed contract).

use crate::{frpc, platform, settings::Settings, state::AppState};
use serde::Serialize;
use tauri::State;
use tauri_plugin_autostart::ManagerExt;

#[derive(Debug, Serialize)]
pub struct OkResult {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl OkResult {
    pub fn ok() -> Self {
        Self { ok: true, error: None }
    }

    pub fn err(error: impl Into<String>) -> Self {
        Self { ok: false, error: Some(error.into()) }
    }
}

#[derive(Debug, Serialize)]
pub struct HasFrpcResult {
    pub exists: bool,
}

#[derive(Debug, Serialize)]
pub struct ConfigResult {
    pub content: String,
}

#[tauri::command]
pub fn has_frpc(state: State<AppState>) -> HasFrpcResult {
    let path = state.inner.data_dir.join(platform::FRPC_BINARY_NAME);
    HasFrpcResult { exists: std::fs::metadata(path).is_ok() }
}

#[tauri::command]
pub fn get_status(state: State<AppState>) -> frpc::Status {
    frpc::build_status(&state.inner.data_dir, state.inner.frpc.running())
}

#[tauri::command]
pub async fn start_frpc(state: State<'_, AppState>) -> Result<OkResult, ()> {
    let st = state.inner.clone();
    Ok(match tauri::async_runtime::spawn_blocking(move || st.frpc.start()).await {
        Ok(Ok(())) => OkResult::ok(),
        Ok(Err(e)) => OkResult::err(e),
        Err(e) => OkResult::err(e.to_string()),
    })
}

#[tauri::command]
pub async fn stop_frpc(state: State<'_, AppState>) -> Result<OkResult, ()> {
    let st = state.inner.clone();
    Ok(match tauri::async_runtime::spawn_blocking(move || st.frpc.stop()).await {
        Ok(()) => OkResult::ok(),
        Err(e) => OkResult::err(e.to_string()),
    })
}

#[tauri::command]
pub fn get_config(state: State<AppState>) -> ConfigResult {
    let content = std::fs::read_to_string(state.inner.data_dir.join("frpc.toml")).unwrap_or_default();
    ConfigResult { content }
}

#[tauri::command]
pub fn save_config(state: State<AppState>, content: String) -> OkResult {
    match std::fs::write(state.inner.data_dir.join("frpc.toml"), content) {
        Ok(()) => OkResult::ok(),
        Err(e) => OkResult::err(e.to_string()),
    }
}

#[tauri::command]
pub fn get_logs(state: State<AppState>) -> Vec<frpc::LogEntry> {
    state.inner.frpc.logs()
}

#[tauri::command]
pub fn get_logs_since(state: State<AppState>, since: i64) -> Vec<frpc::LogEntry> {
    state.inner.frpc.logs_since(since)
}

#[tauri::command]
pub fn clear_logs(state: State<AppState>) {
    state.inner.frpc.clear_logs();
}

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Settings {
    state.inner.settings()
}

#[tauri::command]
pub fn save_settings(state: State<AppState>, settings: Settings) -> OkResult {
    let mut settings = settings;
    settings.normalize();
    if let Err(e) = state.inner.store_settings(settings.clone()) {
        return OkResult::err(e);
    }

    // Apply OS autostart integration; failures are logged but not fatal (legacy behavior).
    let autolaunch = state.inner.app.autolaunch();
    let result = if settings.autostart { autolaunch.enable() } else { autolaunch.disable() };
    if let Err(e) = result {
        eprintln!("update autostart failed: {e}");
    }
    OkResult::ok()
}

#[tauri::command]
pub fn get_app_version() -> String {
    format!("v{}", env!("CARGO_PKG_VERSION"))
}

#[derive(Debug, Serialize)]
pub struct UpdateCapability {
    pub supported: bool,
    pub kind: String,
}

/// Whether the Tauri in-place updater can run for this install.
/// Linux only self-updates when running as an AppImage; deb/rpm/portable
/// installs are updated through the package manager / a fresh download.
#[tauri::command]
pub fn get_update_capability() -> UpdateCapability {
    let kind = if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else if std::env::var_os("APPIMAGE").is_some_and(|v| !v.is_empty())
        || std::env::var_os("APPDIR").is_some_and(|v| !v.is_empty())
    {
        "appimage"
    } else if std::env::current_exe()
        .map(|p| p.starts_with("/usr") || p.starts_with("/opt"))
        .unwrap_or(false)
    {
        "package"
    } else {
        "portable"
    };
    UpdateCapability { supported: matches!(kind, "windows" | "macos" | "appimage"), kind: kind.to_string() }
}

#[derive(Debug, Serialize)]
pub struct SecurityState {
    pub windows: bool,
    /// Smart App Control: "on" | "eval" | "off" | "unknown".
    pub sac: String,
    pub excluded: bool,
}

fn reg_dword(key: &str, value: &str) -> Option<u32> {
    let out = std::process::Command::new("reg").args(["query", key, "/v", value]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        if line.contains(value) {
            let tok = line.split_whitespace().last()?;
            return u32::from_str_radix(tok.trim_start_matches("0x"), 16).ok();
        }
    }
    None
}

/// Report Windows security posture that can block unsigned frpc.exe.
#[tauri::command]
pub fn get_security_state(state: State<AppState>) -> SecurityState {
    if !cfg!(windows) {
        return SecurityState { windows: false, sac: "unknown".to_string(), excluded: false };
    }
    let sac = match reg_dword(r"HKLM\SYSTEM\CurrentControlSet\Control\CI\Policy", "VerifiedAndReputablePolicyState") {
        Some(1) => "on",
        Some(2) => "eval",
        Some(0) => "off",
        _ => "unknown",
    }
    .to_string();
    let dir = state.inner.data_dir.display().to_string();
    let ps = format!(
        "if ((Get-MpPreference).ExclusionPath -contains '{}') {{ 'yes' }} else {{ 'no' }}",
        dir.replace('\'', "''")
    );
    let excluded = std::process::Command::new("powershell")
        .args(["-NoProfile", "-Command", &ps])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "yes")
        .unwrap_or(false);
    SecurityState { windows: true, sac, excluded }
}

/// Add the data dir + frpc.exe to Windows Defender exclusions (elevated via UAC).
#[tauri::command]
pub fn add_defender_exclusion(state: State<AppState>) -> OkResult {
    if !cfg!(windows) {
        return OkResult::err("仅 Windows 支持添加 Defender 排除项");
    }
    let dir = state.inner.data_dir.display().to_string();
    let script = std::env::temp_dir().join("frpx-defender-exclusion.ps1");
    let body = format!(
        "Add-MpPreference -ExclusionPath '{}'\nAdd-MpPreference -ExclusionProcess 'frpc.exe'\n",
        dir.replace('\'', "''")
    );
    if let Err(e) = std::fs::write(&script, body) {
        return OkResult::err(e.to_string());
    }
    let arglist = format!("-NoProfile -ExecutionPolicy Bypass -File \"{}\"", script.display());
    let elevate = format!("Start-Process powershell -Verb RunAs -Wait -ArgumentList '{}'", arglist);
    let result = std::process::Command::new("powershell")
        .args(["-NoProfile", "-Command", &elevate])
        .status();
    let _ = std::fs::remove_file(&script);
    match result {
        Ok(s) if s.success() => OkResult::ok(),
        Ok(_) => OkResult::err("添加排除项失败（可能取消了管理员授权）"),
        Err(e) => OkResult::err(e.to_string()),
    }
}
