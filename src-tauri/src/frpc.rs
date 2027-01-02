//! frpc child process management and log capture.

use crate::platform;
use chrono::Local;
use serde::Serialize;
use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

pub const LOG_BUF_SIZE: usize = 500;

#[derive(Debug, Clone, Serialize)]
pub struct LogEntry {
    pub index: i64,
    pub time: String,
    pub level: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Status {
    pub running: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frpc_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config: Option<ServerConfig>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ServerConfig {
    pub server: String,
}

/// Ring buffer of recent log lines with a monotonically increasing index.
#[derive(Default)]
pub struct LogBuffer {
    entries: VecDeque<LogEntry>,
    next_index: i64,
}

impl LogBuffer {
    pub fn push(&mut self, text: String) -> LogEntry {
        self.next_index += 1;
        let entry = LogEntry {
            index: self.next_index,
            time: Local::now().format("%H:%M:%S").to_string(),
            level: detect_level(&text).to_string(),
            text,
        };
        self.entries.push_back(entry.clone());
        if self.entries.len() > LOG_BUF_SIZE {
            self.entries.pop_front();
        }
        entry
    }

    pub fn entries(&self) -> Vec<LogEntry> {
        self.entries.iter().cloned().collect()
    }

    pub fn since(&self, since: i64) -> Vec<LogEntry> {
        self.entries.iter().filter(|e| e.index > since).cloned().collect()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.next_index = 0;
    }
}

/// Remove ANSI escape sequences (ESC ... letter) from a log line.
pub fn strip_ansi(s: &str) -> String {
    let mut out = Vec::with_capacity(s.len());
    let mut in_escape = false;
    for &b in s.as_bytes() {
        if b == 0x1b {
            in_escape = true;
            continue;
        }
        if in_escape {
            if b.is_ascii_alphabetic() {
                in_escape = false;
            }
            continue;
        }
        out.push(b);
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Detect the log level from frpc markers ([E]/[W]/[I]/[D]) or keywords.
pub fn detect_level(text: &str) -> &'static str {
    let upper: String = text.chars().take(50).collect::<String>().to_uppercase();
    if upper.contains("[E]") || upper.contains("ERROR") || upper.contains("FATAL") {
        "error"
    } else if upper.contains("[W]") || upper.contains("WARN") {
        "warn"
    } else if upper.contains("[I]") || upper.contains("INFO") {
        "info"
    } else if upper.contains("[D]") || upper.contains("DEBUG") {
        "debug"
    } else {
        ""
    }
}

/// Extract a top-level TOML value by key (line-based, like the legacy app).
pub fn extract_toml_value(content: &str, key: &str) -> String {
    for line in content.lines() {
        let line = line.trim();
        if line.starts_with(key) && line.contains('=') {
            if let Some((_, val)) = line.split_once('=') {
                return val.trim().trim_matches('"').to_string();
            }
        }
    }
    String::new()
}

/// Build the status payload; version/config are only included while running.
fn local_version(data_dir: &std::path::Path) -> String {
    std::fs::read_to_string(data_dir.join("frpc.version")).unwrap_or_default().trim().to_string()
}

pub fn build_status(data_dir: &Path, running: bool) -> Status {
    if !running {
        return Status { running: false, frpc_version: None, config: None };
    }
    let content = std::fs::read_to_string(data_dir.join("frpc.toml")).unwrap_or_default();
    let server = extract_toml_value(&content, "serverAddr");
    let port = extract_toml_value(&content, "serverPort");
    let config = if server.is_empty() {
        None
    } else {
        Some(ServerConfig { server: format!("{server}:{port}") })
    };
    Status { running: true, frpc_version: Some(local_version(data_dir)), config }
}

fn emit_status(app: &AppHandle, data_dir: &Path, running: bool) {
    let _ = app.emit("frpc-status", build_status(data_dir, running));
}

/// Human-readable spawn failure, with a hint for security-software blocks.
fn spawn_error(e: &std::io::Error) -> String {
    if e.kind() == std::io::ErrorKind::PermissionDenied {
        format!(
            "failed to start frpc: {e}（权限不足或被安全软件拦截：请检查数据目录权限，或将 frpc 加入杀毒/安全中心排除项后重试）"
        )
    } else {
        format!("failed to start frpc: {e}")
    }
}

struct Inner {
    running: bool,
    /// Bumped on every start so stale waiter threads cannot clobber new state.
    generation: u64,
    pid: Option<u32>,
    done: Option<mpsc::Receiver<()>>,
}

pub struct FrpcManager {
    data_dir: PathBuf,
    app: AppHandle,
    inner: Arc<Mutex<Inner>>,
    logs: Arc<Mutex<LogBuffer>>,
}

impl FrpcManager {
    pub fn new(data_dir: PathBuf, app: AppHandle) -> Self {
        Self {
            data_dir,
            app,
            inner: Arc::new(Mutex::new(Inner { running: false, generation: 0, pid: None, done: None })),
            logs: Arc::new(Mutex::new(LogBuffer::default())),
        }
    }

    pub fn running(&self) -> bool {
        self.inner.lock().unwrap().running
    }

    pub fn logs(&self) -> Vec<LogEntry> {
        self.logs.lock().unwrap().entries()
    }

    pub fn logs_since(&self, since: i64) -> Vec<LogEntry> {
        self.logs.lock().unwrap().since(since)
    }

    pub fn clear_logs(&self) {
        self.logs.lock().unwrap().clear();
    }

    /// Kill all existing frpc processes, then launch a fresh one.
    pub fn start(&self) -> Result<(), String> {
        let mut guard = self.inner.lock().unwrap();
        platform::kill_all_frpc();
        guard.running = false;
        guard.pid = None;
        guard.done = None;
        guard.generation += 1;
        let generation = guard.generation;

        let name = platform::FRPC_BINARY_NAME;
        let frpc_path = self.data_dir.join(name);
        let meta = std::fs::metadata(&frpc_path).map_err(|_| format!("{name} not found"))?;
        if meta.is_dir() {
            return Err(format!("{name} not found"));
        }
        platform::ensure_executable(&frpc_path)
            .map_err(|e| format!("failed to make {name} executable: {e}"))?;

        let mut cmd = Command::new(&frpc_path);
        cmd.arg("-c")
            .arg(self.data_dir.join("frpc.toml"))
            .current_dir(&self.data_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        platform::configure_process(&mut cmd);
        // Security software can briefly lock a freshly written exe; retry a
        // couple of times before surfacing the error.
        let mut spawned = None;
        let mut last_err = String::new();
        for attempt in 0..3u64 {
            let _ = platform::ensure_executable(&frpc_path);
            match cmd.spawn() {
                Ok(c) => {
                    spawned = Some(c);
                    break;
                }
                Err(e) => {
                    last_err = spawn_error(&e);
                    if attempt < 2 {
                        thread::sleep(Duration::from_millis(300 * (attempt + 1)));
                    }
                }
            }
        }
        let mut child = spawned.ok_or(last_err)?;
        let pid = child.id();

        let stdout = child.stdout.take().expect("piped stdout");
        let stderr = child.stderr.take().expect("piped stderr");
        let readers: Vec<_> = [Box::new(stdout) as Box<dyn Read + Send>, Box::new(stderr) as Box<dyn Read + Send>]
            .into_iter()
            .map(|r| {
                let logs = Arc::clone(&self.logs);
                let app = self.app.clone();
                thread::spawn(move || read_log_stream(r, logs, app))
            })
            .collect();

        let (tx, rx) = mpsc::channel();
        let inner = Arc::clone(&self.inner);
        let app = self.app.clone();
        let data_dir = self.data_dir.clone();
        thread::spawn(move || {
            let _ = child.wait();
            for handle in readers {
                let _ = handle.join();
            }
            let _ = tx.send(());
            let changed = {
                let mut guard = inner.lock().unwrap();
                if guard.generation == generation && guard.running {
                    guard.running = false;
                    guard.pid = None;
                    guard.done = None;
                    true
                } else {
                    false
                }
            };
            if changed {
                emit_status(&app, &data_dir, false);
            }
        });

        guard.running = true;
        guard.pid = Some(pid);
        guard.done = Some(rx);
        drop(guard);
        emit_status(&self.app, &self.data_dir, true);
        Ok(())
    }

    /// Kill all frpc processes and wait up to 3s for the managed child to exit.
    pub fn stop(&self) {
        let (generation, pid, done) = {
            let mut guard = self.inner.lock().unwrap();
            (guard.generation, guard.pid, guard.done.take())
        };
        platform::kill_all_frpc();
        if let Some(rx) = done {
            if rx.recv_timeout(Duration::from_secs(3)).is_err() {
                if let Some(pid) = pid {
                    platform::force_kill_pid(pid);
                }
                let _ = rx.recv_timeout(Duration::from_secs(1));
            }
        }
        let changed = {
            let mut guard = self.inner.lock().unwrap();
            if guard.generation == generation && guard.running {
                guard.running = false;
                guard.pid = None;
                true
            } else {
                false
            }
        };
        if changed {
            emit_status(&self.app, &self.data_dir, false);
        }
    }
}

fn read_log_stream<R: Read>(reader: R, logs: Arc<Mutex<LogBuffer>>, app: AppHandle) {
    for line in BufReader::new(reader).lines() {
        let Ok(line) = line else { break };
        let text = strip_ansi(&line).trim().to_string();
        if text.is_empty() {
            continue;
        }
        let entry = logs.lock().unwrap().push(text);
        let _ = app.emit("frpc-log", &entry);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_ansi_removes_color_codes() {
        assert_eq!(strip_ansi("\x1b[31mred\x1b[0m"), "red");
        assert_eq!(strip_ansi("\x1b[1;32m[I]\x1b[0m ok"), "[I] ok");
        assert_eq!(strip_ansi("plain text"), "plain text");
        assert_eq!(strip_ansi(""), "");
    }

    #[test]
    fn detect_level_markers_and_keywords() {
        assert_eq!(detect_level("[E] login failed"), "error");
        assert_eq!(detect_level("ERROR: something"), "error");
        assert_eq!(detect_level("fatal crash"), "error");
        assert_eq!(detect_level("[W] slow"), "warn");
        assert_eq!(detect_level("warning: slow"), "warn");
        assert_eq!(detect_level("[I] start proxy"), "info");
        assert_eq!(detect_level("info message"), "info");
        assert_eq!(detect_level("[D] trace"), "debug");
        assert_eq!(detect_level("debug trace"), "debug");
        assert_eq!(detect_level("no marker here"), "");
    }

    #[test]
    fn detect_level_priority() {
        assert_eq!(detect_level("[E] also INFO text"), "error");
        assert_eq!(detect_level("[W] also INFO text"), "warn");
    }

    #[test]
    fn toml_extraction() {
        let cfg = "serverAddr = \"127.0.0.1\"\nserverPort = 7200\n";
        assert_eq!(extract_toml_value(cfg, "serverAddr"), "127.0.0.1");
        assert_eq!(extract_toml_value(cfg, "serverPort"), "7200");
        assert_eq!(extract_toml_value(cfg, "missing"), "");
        assert_eq!(extract_toml_value("  serverAddr = \"example.com\"  ", "serverAddr"), "example.com");
        assert_eq!(extract_toml_value("# serverAddr = \"x\"", "serverAddr"), "");
    }

    #[test]
    fn log_buffer_index_and_cap() {
        let mut buf = LogBuffer::default();
        for i in 0..(LOG_BUF_SIZE + 10) {
            buf.push(format!("line {i}"));
        }
        let entries = buf.entries();
        assert_eq!(entries.len(), LOG_BUF_SIZE);
        assert_eq!(entries.first().unwrap().index, 11);
        assert_eq!(entries.last().unwrap().index, (LOG_BUF_SIZE + 10) as i64);
        assert_eq!(entries.last().unwrap().text, format!("line {}", LOG_BUF_SIZE + 9));
        assert!(entries.first().unwrap().time.len() == 8); // HH:MM:SS
    }

    #[test]
    fn log_buffer_since_and_clear() {
        let mut buf = LogBuffer::default();
        buf.push("a".into());
        buf.push("b".into());
        let since = buf.since(1);
        assert_eq!(since.len(), 1);
        assert_eq!(since[0].text, "b");
        assert_eq!(buf.since(2).len(), 0);
        buf.clear();
        assert!(buf.entries().is_empty());
        let entry = buf.push("c".into());
        assert_eq!(entry.index, 1); // index resets on clear
    }
}
