//! Application state and data directory resolution.

use crate::{frpc::FrpcManager, settings, settings::Settings};
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tauri::AppHandle;

/// Default frpc.toml written on first run (identical to the legacy app).
pub const DEFAULT_CONFIG: &str = r#"serverAddr = "127.0.0.1"
serverPort = 7200

auth.method = "token"
auth.token = ""

[[proxies]]
name = "my_service"
type = "tcp"
localIp = "127.0.0.1"
localPort = 25565
remotePort = 1000
"#;

#[derive(Clone)]
pub struct AppState {
    pub inner: Arc<AppInner>,
}

pub struct AppInner {
    pub data_dir: PathBuf,
    pub frpc: FrpcManager,
    pub app: AppHandle,
    settings: Mutex<Settings>,
    db: Mutex<Connection>,
}

impl AppInner {
    pub fn settings(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }

    pub fn store_settings(&self, settings: Settings) -> Result<(), String> {
        settings::store(&self.db.lock().unwrap(), &settings).map_err(|e| e.to_string())?;
        *self.settings.lock().unwrap() = settings;
        Ok(())
    }
}

impl AppState {
    pub fn new(app: AppHandle) -> Result<Self, Box<dyn std::error::Error>> {
        let data_dir = resolve_data_dir();
        std::fs::create_dir_all(&data_dir)?;
        ensure_default_config(&data_dir);
        crate::frpc_embed::ensure(&data_dir)?;

        let db = settings::open_db(&data_dir)?;
        let loaded = settings::load(&db, &data_dir);
        let frpc = FrpcManager::new(data_dir.clone(), app.clone());

        Ok(Self {
            inner: Arc::new(AppInner {
                data_dir,
                frpc,
                app,
                settings: Mutex::new(loaded),
                db: Mutex::new(db),
            }),
        })
    }
}

/// Write the default frpc.toml if it does not exist yet.
pub fn ensure_default_config(data_dir: &Path) {
    let cfg = data_dir.join("frpc.toml");
    if !cfg.exists() {
        let _ = std::fs::write(cfg, DEFAULT_CONFIG);
    }
}

/// Resolve the directory used for frpc, config and settings.
///
/// Order: FRPX_DATA_DIR env -> portable data/ next to the (symlink-resolved)
/// executable -> per-user config dir/FrpX -> ./data.
pub fn resolve_data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("FRPX_DATA_DIR") {
        let dir = dir.trim();
        if !dir.is_empty() && std::fs::create_dir_all(dir).is_ok() {
            return PathBuf::from(dir);
        }
    }

    if let Ok(exe) = std::env::current_exe() {
        let exe = exe.canonicalize().unwrap_or(exe);
        if let Some(exe_dir) = exe.parent() {
            // Installers place an "installed.flag" marker next to the executable;
            // AppImage runtimes expose APPIMAGE/APPDIR; macOS app bundles end in
            // .app/Contents/MacOS. In those cases use the per-user config dir.
            let marker_missing = matches!(
                std::fs::metadata(exe_dir.join("installed.flag")),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound
            );
            let is_appimage = std::env::var_os("APPIMAGE").is_some_and(|v| !v.is_empty())
                || std::env::var_os("APPDIR").is_some_and(|v| !v.is_empty());
            let is_app_bundle = exe_dir.to_string_lossy().replace('\\', "/").ends_with(".app/Contents/MacOS");
            if marker_missing && !is_appimage && !is_app_bundle {
                let portable = exe_dir.join("data");
                if std::fs::create_dir_all(&portable).is_ok() && dir_writable(&portable) {
                    return portable;
                }
            }
        }
    }

    let base = dirs::config_dir()
        .or_else(|| dirs::home_dir().map(|h| h.join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    let fallback = base.join("FrpX");
    if std::fs::create_dir_all(&fallback).is_ok() {
        return fallback;
    }
    // Last resort: current working directory.
    let last_resort = PathBuf::from("./data");
    let _ = std::fs::create_dir_all(&last_resort);
    last_resort
}

fn dir_writable(dir: &Path) -> bool {
    let probe = dir.join(format!(".frpx-write-test-{}", std::process::id()));
    match std::fs::File::create_new(&probe) {
        Ok(_) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::TempDir;

    #[test]
    fn default_config_written_once() {
        let dir = TempDir::new();
        ensure_default_config(dir.path());
        let cfg = dir.path().join("frpc.toml");
        assert_eq!(std::fs::read_to_string(&cfg).unwrap(), DEFAULT_CONFIG);
        std::fs::write(&cfg, "custom").unwrap();
        ensure_default_config(dir.path());
        assert_eq!(std::fs::read_to_string(&cfg).unwrap(), "custom");
    }

    #[test]
    fn default_config_matches_legacy() {
        assert!(DEFAULT_CONFIG.starts_with("serverAddr = \"127.0.0.1\"\nserverPort = 7200\n"));
        assert!(DEFAULT_CONFIG.contains("auth.method = \"token\""));
        assert!(DEFAULT_CONFIG.contains("remotePort = 1000\n"));
        assert_eq!(crate::frpc::extract_toml_value(DEFAULT_CONFIG, "serverAddr"), "127.0.0.1");
        assert_eq!(crate::frpc::extract_toml_value(DEFAULT_CONFIG, "serverPort"), "7200");
    }

    #[test]
    fn env_override_data_dir() {
        let dir = TempDir::new();
        let target = dir.path().join("custom-data");
        std::env::set_var("FRPX_DATA_DIR", &target);
        let resolved = resolve_data_dir();
        std::env::remove_var("FRPX_DATA_DIR");
        assert_eq!(resolved, target);
        assert!(target.is_dir());
    }
}
