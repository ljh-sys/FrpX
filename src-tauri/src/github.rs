//! GitHub release discovery, download and archive extraction for frpc.

use crate::platform;
use flate2::read::GzDecoder;
use reqwest::{Client, Proxy};
use serde::Deserialize;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;
use url::Url;

const GITHUB_API: &str = "https://api.github.com/repos/fatedier/frp/releases";
const TEST_URL: &str = "https://github.com/fatedier/frp/releases";
const USER_AGENT: &str = "FrpX/2.0";
const MAX_ARCHIVE_SIZE: usize = 200 * 1024 * 1024;

#[derive(Debug, Clone, Deserialize)]
pub struct Release {
    pub tag_name: String,
    #[serde(default)]
    pub published_at: Option<String>,
    #[serde(default)]
    pub assets: Vec<Asset>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Asset {
    pub name: String,
    pub browser_download_url: String,
}

pub fn strip_v(tag: &str) -> &str {
    tag.strip_prefix('v').unwrap_or(tag)
}

/// Map Rust OS/ARCH names to frp release naming (darwin, amd64, ...).
pub fn map_platform(os: &str, arch: &str) -> (String, String) {
    let os = match os {
        "macos" => "darwin",
        other => other,
    };
    let arch = match arch {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        "x86" => "386",
        other => other,
    };
    (os.to_string(), arch.to_string())
}

pub fn platform_parts() -> (String, String) {
    map_platform(std::env::consts::OS, std::env::consts::ARCH)
}

/// Platform string like "windows_amd64".
pub fn current_platform() -> String {
    let (os, arch) = platform_parts();
    format!("{os}_{arch}")
}

/// frp release architecture names to try for an arch (arm has a hard-float variant).
fn arch_candidates(arch: &str) -> Vec<&str> {
    match arch {
        "arm" => vec!["arm", "arm_hf"],
        other => vec![other],
    }
}

/// Find the release asset matching OS/arch: `_os_arch.` marker plus platform archive extension.
pub fn find_asset_for_platform<'a>(os: &str, arch: &str, release: &'a Release) -> Option<&'a Asset> {
    let ext = if os == "windows" { ".zip" } else { ".tar.gz" };
    for arch in arch_candidates(arch) {
        let marker = format!("_{os}_{arch}.");
        for asset in &release.assets {
            let name = asset.name.to_lowercase();
            if name.contains(&marker) && name.ends_with(ext) {
                return Some(asset);
            }
        }
    }
    None
}

pub fn get_local_version(data_dir: &Path) -> String {
    std::fs::read_to_string(data_dir.join("frpc.version"))
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

// ── HTTP client resolution ──

/// Read proxy settings from environment variables.
fn env_proxy() -> Option<Url> {
    for key in ["HTTPS_PROXY", "https_proxy", "HTTP_PROXY", "http_proxy", "ALL_PROXY", "all_proxy"] {
        let p = std::env::var(key).unwrap_or_default();
        let p = p.trim();
        if p.is_empty() {
            continue;
        }
        let p = if p.contains("://") { p.to_string() } else { format!("http://{p}") };
        if let Ok(u) = Url::parse(&p) {
            if u.host_str().is_some() {
                return Some(u);
            }
        }
    }
    None
}

fn build_client(timeout: Duration, proxy: Option<&Url>) -> Result<Client, String> {
    let mut builder = Client::builder().timeout(timeout).user_agent(USER_AGENT);
    builder = match proxy {
        Some(u) => builder.proxy(Proxy::all(u.as_str()).map_err(|e| e.to_string())?),
        // Explicitly disable environment proxies for the direct candidate.
        None => builder.no_proxy(),
    };
    builder.build().map_err(|e| e.to_string())
}

async fn test_connection(client: &Client) -> bool {
    match client.get(TEST_URL).send().await {
        Ok(resp) => resp.status() == reqwest::StatusCode::OK,
        Err(_) => false,
    }
}

/// Try environment proxy, OS proxy and direct connection; return a client with
/// the requested timeout using the first working route.
pub async fn resolve_client(timeout: Duration) -> Result<Client, String> {
    let mut candidates: Vec<Option<Url>> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for u in [env_proxy(), platform::os_proxy()].into_iter().flatten() {
        if seen.insert(u.as_str().to_string()) {
            candidates.push(Some(u));
        }
    }
    candidates.push(None); // direct connection

    for proxy in candidates {
        if let Ok(client) = build_client(Duration::from_secs(8), proxy.as_ref()) {
            if test_connection(&client).await {
                return build_client(timeout, proxy.as_ref());
            }
        }
    }
    Err("网络连接失败，请检查网络或代理设置".to_string())
}

/// Read a response body up to `cap` bytes (truncating like the legacy LimitReader).
async fn read_limited(mut resp: reqwest::Response, cap: usize) -> Result<Vec<u8>, reqwest::Error> {
    let mut body = Vec::new();
    while let Some(chunk) = resp.chunk().await? {
        let remaining = cap.saturating_sub(body.len());
        if remaining == 0 {
            break;
        }
        body.extend_from_slice(&chunk[..chunk.len().min(remaining)]);
        if body.len() >= cap {
            break;
        }
    }
    Ok(body)
}

/// Fetch recent frp releases from GitHub.
pub async fn fetch_releases() -> Result<Vec<Release>, String> {
    let client = resolve_client(Duration::from_secs(30)).await?;
    let resp = client
        .get(format!("{GITHUB_API}?per_page=10"))
        .header("Accept", "application/vnd.github.v3+json")
        .send()
        .await
        .map_err(|e| format!("网络连接失败: {e}"))?;

    let status = resp.status().as_u16();
    let body = read_limited(resp, 2 * 1024 * 1024).await.map_err(|_| "读取数据失败".to_string())?;

    if status == 403 || status == 429 {
        return Err("GitHub API 请求过于频繁，请稍后重试".to_string());
    }
    if status != 200 {
        return Err(format!("GitHub API 返回错误 ({status})"));
    }
    serde_json::from_slice(&body).map_err(|_| "解析版本数据失败".to_string())
}

/// Download a release archive (max 200MB).
pub async fn download_archive(url: &str) -> Result<Vec<u8>, String> {
    let client = resolve_client(Duration::from_secs(120)).await?;
    let resp = client.get(url).send().await.map_err(|e| format!("download failed: {e}"))?;
    if resp.status() != reqwest::StatusCode::OK {
        return Err(format!("download failed: HTTP {}", resp.status().as_u16()));
    }
    let data = read_limited(resp, MAX_ARCHIVE_SIZE).await.map_err(|e| format!("read archive failed: {e}"))?;
    if data.is_empty() {
        return Err("download failed: empty response".to_string());
    }
    Ok(data)
}

// ── Archive extraction ──

/// Detect the archive format by URL extension or magic bytes, then extract frpc.
pub fn extract_archive(data: &[u8], url: &str, data_dir: &Path, version: &str) -> Result<(), String> {
    let lower = url.to_lowercase();
    if lower.ends_with(".zip") {
        extract_from_zip(data, data_dir, version)
    } else if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        extract_from_tar_gz(data, data_dir, version)
    } else if data.starts_with(b"PK") {
        extract_from_zip(data, data_dir, version)
    } else if data.starts_with(&[0x1f, 0x8b]) {
        extract_from_tar_gz(data, data_dir, version)
    } else {
        Err("unsupported archive format".to_string())
    }
}

fn is_frpc_binary_name(name: &str) -> bool {
    let base = name.rsplit('/').next().unwrap_or(name);
    base == "frpc" || base == "frpc.exe"
}

pub fn extract_from_zip(data: &[u8], data_dir: &Path, version: &str) -> Result<(), String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(data)).map_err(|e| format!("zip open failed: {e}"))?;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
        if file.is_dir() || !is_frpc_binary_name(file.name()) {
            continue;
        }
        let mut buf = Vec::new();
        file.read_to_end(&mut buf).map_err(|e| e.to_string())?;
        return write_frpc_binary(&buf, data_dir, version);
    }
    Err("frpc binary not found in release archive".to_string())
}

pub fn extract_from_tar_gz(data: &[u8], data_dir: &Path, version: &str) -> Result<(), String> {
    let gz = GzDecoder::new(Cursor::new(data));
    let mut archive = tar::Archive::new(gz);
    let entries = archive.entries().map_err(|e| format!("gzip open failed: {e}"))?;
    for entry in entries {
        let mut entry = entry.map_err(|e| format!("tar read failed: {e}"))?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let path = entry.path().map_err(|e| e.to_string())?.to_path_buf();
        let base = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        if base != "frpc" && base != "frpc.exe" {
            continue;
        }
        let mut buf = Vec::new();
        entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
        return write_frpc_binary(&buf, data_dir, version);
    }
    Err("frpc binary not found in release archive".to_string())
}

/// Write the binary via a .tmp file, make it executable and record the version.
fn write_frpc_binary(bytes: &[u8], data_dir: &Path, version: &str) -> Result<(), String> {
    std::fs::create_dir_all(data_dir).map_err(|e| e.to_string())?;
    let dest = data_dir.join(platform::FRPC_BINARY_NAME);
    let tmp = PathBuf::from(format!("{}.tmp", dest.display()));

    let result = (|| -> Result<(), String> {
        std::fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
        platform::ensure_executable(&tmp).map_err(|e| e.to_string())?;
        match std::fs::remove_file(&dest) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.to_string()),
        }
        std::fs::rename(&tmp, &dest).map_err(|e| e.to_string())?;
        std::fs::write(data_dir.join("frpc.version"), version).map_err(|e| e.to_string())?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::TempDir;
    use std::io::Write;

    fn release(assets: &[&str]) -> Release {
        Release {
            tag_name: "v0.61.0".into(),
            published_at: Some("2024-11-01T00:00:00Z".into()),
            assets: assets
                .iter()
                .map(|name| Asset { name: name.to_string(), browser_download_url: format!("https://example.com/{name}") })
                .collect(),
        }
    }

    #[test]
    fn platform_mapping() {
        assert_eq!(map_platform("macos", "aarch64"), ("darwin".into(), "arm64".into()));
        assert_eq!(map_platform("windows", "x86_64"), ("windows".into(), "amd64".into()));
        assert_eq!(map_platform("linux", "x86"), ("linux".into(), "386".into()));
        assert_eq!(map_platform("linux", "riscv64"), ("linux".into(), "riscv64".into()));
    }

    #[test]
    fn strip_v_tags() {
        assert_eq!(strip_v("v0.61.0"), "0.61.0");
        assert_eq!(strip_v("0.61.0"), "0.61.0");
    }

    #[test]
    fn asset_selection_linux() {
        let rel = release(&[
            "frp_0.61.0_windows_amd64.zip",
            "frp_0.61.0_linux_amd64.tar.gz",
            "frp_0.61.0_linux_arm64.tar.gz",
        ]);
        let asset = find_asset_for_platform("linux", "amd64", &rel).unwrap();
        assert_eq!(asset.name, "frp_0.61.0_linux_amd64.tar.gz");
        assert!(find_asset_for_platform("linux", "mips", &rel).is_none());
    }

    #[test]
    fn asset_selection_windows_zip() {
        let rel = release(&["frp_0.61.0_windows_amd64.zip", "frp_0.61.0_linux_amd64.tar.gz"]);
        let asset = find_asset_for_platform("windows", "amd64", &rel).unwrap();
        assert!(asset.name.ends_with(".zip"));
        // Windows must not pick the tar.gz
        let rel2 = release(&["frp_0.61.0_windows_amd64.tar.gz"]);
        assert!(find_asset_for_platform("windows", "amd64", &rel2).is_none());
    }

    #[test]
    fn asset_selection_case_insensitive_and_arm_hf() {
        let rel = release(&["FRP_0.61.0_Linux_ARM_HF.tar.gz"]);
        assert!(find_asset_for_platform("linux", "arm", &rel).is_some());
        let rel2 = release(&["frp_0.61.0_linux_arm.tar.gz", "frp_0.61.0_linux_arm_hf.tar.gz"]);
        let asset = find_asset_for_platform("linux", "arm", &rel2).unwrap();
        assert_eq!(asset.name, "frp_0.61.0_linux_arm.tar.gz"); // plain arm preferred
    }

    fn make_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for (name, data) in entries {
            writer.start_file(*name, options).unwrap();
            writer.write_all(data).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    fn make_tar_gz(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut builder = tar::Builder::new(Vec::new());
        for (name, data) in entries {
            let mut header = tar::Header::new_gnu();
            header.set_size(data.len() as u64);
            header.set_mode(0o755);
            header.set_entry_type(tar::EntryType::Regular);
            header.set_cksum();
            builder.append_data(&mut header, name, *data).unwrap();
        }
        let raw = builder.into_inner().unwrap();
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(&raw).unwrap();
        encoder.finish().unwrap()
    }

    fn assert_extracted(dir: &Path, content: &[u8], version: &str) {
        let binary = std::fs::read(dir.join(platform::FRPC_BINARY_NAME)).unwrap();
        assert_eq!(binary, content);
        assert_eq!(std::fs::read_to_string(dir.join("frpc.version")).unwrap(), version);
        assert!(!dir.join(format!("{}.tmp", platform::FRPC_BINARY_NAME)).exists());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(dir.join(platform::FRPC_BINARY_NAME)).unwrap().permissions().mode();
            assert_ne!(mode & 0o111, 0);
        }
    }

    #[test]
    fn extract_zip_fixture() {
        let dir = TempDir::new();
        let data = make_zip(&[
            ("frp_0.61.0/frps", b"server-binary"),
            ("frp_0.61.0/frpc", b"zip-binary-content"),
            ("frp_0.61.0/frpc.toml", b"config"),
        ]);
        extract_archive(&data, "https://example.com/frp_0.61.0_linux_amd64.zip", dir.path(), "0.61.0").unwrap();
        assert_extracted(dir.path(), b"zip-binary-content", "0.61.0");
    }

    #[test]
    fn extract_tar_gz_fixture() {
        let dir = TempDir::new();
        let data = make_tar_gz(&[
            ("frp_0.61.0_linux_amd64/frps", b"server-binary"),
            ("frp_0.61.0_linux_amd64/frpc", b"tar-binary-content"),
        ]);
        extract_archive(&data, "https://example.com/frp_0.61.0_linux_amd64.tar.gz", dir.path(), "0.61.0").unwrap();
        assert_extracted(dir.path(), b"tar-binary-content", "0.61.0");
    }

    #[test]
    fn extract_detects_magic_without_extension() {
        let dir = TempDir::new();
        let zip_data = make_zip(&[("frpc", b"magic-zip")]);
        extract_archive(&zip_data, "https://example.com/download?id=1", dir.path(), "1.0").unwrap();
        assert_extracted(dir.path(), b"magic-zip", "1.0");

        let tar_data = make_tar_gz(&[("frpc", b"magic-tar")]);
        extract_archive(&tar_data, "https://example.com/download?id=2", dir.path(), "2.0").unwrap();
        assert_extracted(dir.path(), b"magic-tar", "2.0");
    }

    #[test]
    fn extract_replaces_existing_binary() {
        let dir = TempDir::new();
        std::fs::write(dir.path().join(platform::FRPC_BINARY_NAME), b"old").unwrap();
        let data = make_tar_gz(&[("frpc", b"new")]);
        extract_from_tar_gz(&data, dir.path(), "9.9").unwrap();
        assert_extracted(dir.path(), b"new", "9.9");
    }

    #[test]
    fn extract_missing_binary_errors() {
        let dir = TempDir::new();
        let data = make_zip(&[("frp_0.61.0/frps", b"only-server")]);
        let err = extract_from_zip(&data, dir.path(), "0.61.0").unwrap_err();
        assert_eq!(err, "frpc binary not found in release archive");
        let err = extract_archive(b"not an archive", "https://example.com/file.bin", dir.path(), "x").unwrap_err();
        assert_eq!(err, "unsupported archive format");
    }

    #[test]
    fn local_version_marker() {
        let dir = TempDir::new();
        assert_eq!(get_local_version(dir.path()), "");
        std::fs::write(dir.path().join("frpc.version"), " 0.61.0\n").unwrap();
        assert_eq!(get_local_version(dir.path()), "0.61.0");
    }
}
