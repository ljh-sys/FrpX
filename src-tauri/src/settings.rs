//! App settings persisted in SQLite, with migration from the legacy JSON file.

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const LEGACY_SETTINGS_FILE: &str = "frpx_settings.json";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "default_close_behavior")]
    pub close_behavior: String,
    #[serde(default)]
    pub autostart: bool,
    #[serde(default)]
    pub auto_start_frpc: bool,
}

fn default_close_behavior() -> String {
    "exit".to_string()
}

impl Default for Settings {
    fn default() -> Self {
        Self { close_behavior: default_close_behavior(), autostart: false, auto_start_frpc: false }
    }
}

impl Settings {
    /// Empty close behavior falls back to "exit" (legacy behavior).
    pub fn normalize(&mut self) {
        if self.close_behavior.is_empty() {
            self.close_behavior = default_close_behavior();
        }
    }
}

/// Open (and initialize) the settings database in the data directory.
pub fn open_db(data_dir: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(data_dir.join("frpx.db"))?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);",
    )?;
    Ok(conn)
}

/// Load settings from SQLite; on first run migrate the legacy JSON file if present.
pub fn load(conn: &Connection, data_dir: &Path) -> Settings {
    if let Ok(value) = conn.query_row(
        "SELECT value FROM settings WHERE key = 'settings'",
        [],
        |row| row.get::<_, String>(0),
    ) {
        if let Ok(mut s) = serde_json::from_str::<Settings>(&value) {
            s.normalize();
            return s;
        }
    }

    let mut settings = migrate_legacy_json(data_dir).unwrap_or_default();
    settings.normalize();
    let _ = store(conn, &settings);
    settings
}

/// Persist settings to SQLite.
pub fn store(conn: &Connection, settings: &Settings) -> rusqlite::Result<()> {
    let value = serde_json::to_string(settings).expect("settings serialize");
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('settings', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [&value],
    )?;
    Ok(())
}

/// Read the legacy frpx_settings.json written by the Go/Wails version.
pub fn migrate_legacy_json(data_dir: &Path) -> Option<Settings> {
    let data = std::fs::read(data_dir.join(LEGACY_SETTINGS_FILE)).ok()?;
    let mut settings: Settings = serde_json::from_slice(&data).ok()?;
    settings.normalize();
    Some(settings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::TempDir;

    #[test]
    fn defaults() {
        let s = Settings::default();
        assert_eq!(s.close_behavior, "exit");
        assert!(!s.autostart);
        assert!(!s.auto_start_frpc);
    }

    #[test]
    fn deserialize_partial_uses_defaults() {
        let s: Settings = serde_json::from_str(r#"{"autostart":true}"#).unwrap();
        assert_eq!(s.close_behavior, "exit");
        assert!(s.autostart);
        assert!(!s.auto_start_frpc);
    }

    #[test]
    fn normalize_empty_close_behavior() {
        let mut s = Settings { close_behavior: String::new(), autostart: false, auto_start_frpc: true };
        s.normalize();
        assert_eq!(s.close_behavior, "exit");
    }

    #[test]
    fn db_roundtrip() {
        let dir = TempDir::new();
        let conn = open_db(dir.path()).unwrap();
        let s = Settings { close_behavior: "tray".into(), autostart: true, auto_start_frpc: true };
        store(&conn, &s).unwrap();
        assert_eq!(load(&conn, dir.path()), s);

        let s2 = Settings::default();
        store(&conn, &s2).unwrap();
        assert_eq!(load(&conn, dir.path()), s2);
    }

    #[test]
    fn migrates_legacy_json_on_first_load() {
        let dir = TempDir::new();
        std::fs::write(
            dir.path().join(LEGACY_SETTINGS_FILE),
            r#"{"close_behavior":"tray","autostart":true,"auto_start_frpc":false}"#,
        )
        .unwrap();
        let conn = open_db(dir.path()).unwrap();
        let s = load(&conn, dir.path());
        assert_eq!(s.close_behavior, "tray");
        assert!(s.autostart);
        // Persisted: a second load without the JSON file still returns it.
        std::fs::remove_file(dir.path().join(LEGACY_SETTINGS_FILE)).unwrap();
        assert_eq!(load(&conn, dir.path()), s);
    }

    #[test]
    fn legacy_json_empty_close_behavior_normalized() {
        let dir = TempDir::new();
        std::fs::write(dir.path().join(LEGACY_SETTINGS_FILE), r#"{"close_behavior":""}"#).unwrap();
        let s = migrate_legacy_json(dir.path()).unwrap();
        assert_eq!(s.close_behavior, "exit");
    }

    #[test]
    fn corrupt_legacy_json_falls_back_to_defaults() {
        let dir = TempDir::new();
        std::fs::write(dir.path().join(LEGACY_SETTINGS_FILE), "not json").unwrap();
        let conn = open_db(dir.path()).unwrap();
        assert_eq!(load(&conn, dir.path()), Settings::default());
    }
}
