//! Tauri commands exposed to the frontend (names/shapes are a fixed contract).

use crate::{frpc, github, platform, settings::Settings, state::AppState};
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

#[derive(Debug, Serialize)]
pub struct VersionItem {
    pub tag: String,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
}

#[derive(Debug, Default, Serialize)]
pub struct VersionsResult {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub versions: Option<Vec<VersionItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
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
pub async fn get_versions(state: State<'_, AppState>) -> Result<VersionsResult, ()> {
    let releases = match github::fetch_releases().await {
        Ok(releases) => releases,
        Err(e) => return Ok(VersionsResult { error: Some(e), ..Default::default() }),
    };

    let (os, arch) = github::platform_parts();
    let mut latest = None;
    let mut versions = Vec::new();
    for release in &releases {
        if let Some(asset) = github::find_asset_for_platform(&os, &arch, release) {
            let tag = github::strip_v(&release.tag_name).to_string();
            if latest.is_none() {
                latest = Some(tag.clone());
            }
            versions.push(VersionItem {
                tag,
                url: asset.browser_download_url.clone(),
                date: release.published_at.clone(),
            });
        }
    }

    Ok(VersionsResult {
        latest,
        current: Some(github::get_local_version(&state.inner.data_dir)),
        platform: Some(github::current_platform()),
        versions: Some(versions),
        error: None,
    })
}

#[tauri::command]
pub async fn download_version(state: State<'_, AppState>, tag: String, url: String) -> Result<OkResult, ()> {
    let st = state.inner.clone();
    // Stop frpc before replacing the binary.
    let _ = tauri::async_runtime::spawn_blocking({
        let st = st.clone();
        move || st.frpc.stop()
    })
    .await;

    let result = async {
        let data = github::download_archive(&url).await?;
        let dir = st.data_dir.clone();
        tauri::async_runtime::spawn_blocking(move || github::extract_archive(&data, &url, &dir, &tag))
            .await
            .map_err(|e| e.to_string())?
    }
    .await;

    Ok(match result {
        Ok(()) => OkResult::ok(),
        Err(e) => OkResult::err(e),
    })
}

#[tauri::command]
pub async fn uninstall_frpc(state: State<'_, AppState>) -> Result<OkResult, ()> {
    let st = state.inner.clone();
    let _ = tauri::async_runtime::spawn_blocking(move || {
        st.frpc.stop();
        let _ = std::fs::remove_file(st.data_dir.join(platform::FRPC_BINARY_NAME));
        let _ = std::fs::remove_file(st.data_dir.join("frpc.version"));
    })
    .await;
    Ok(OkResult::ok())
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
