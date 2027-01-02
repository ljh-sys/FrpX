//! The latest frpc is embedded into the executable at compile time (staged by
//! scripts/fetch-frpc.sh), so the app works fully offline and users never need
//! to download frpc separately.

use std::path::Path;

pub const BUNDLED_VERSION: &str = include_str!("../binaries/frpc.version");

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub const FRPC_BYTES: &[u8] = include_bytes!("../binaries/frpc-x86_64-unknown-linux-gnu");
#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
pub const FRPC_BYTES: &[u8] = include_bytes!("../binaries/frpc-aarch64-unknown-linux-gnu");
#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
pub const FRPC_BYTES: &[u8] = include_bytes!("../binaries/frpc-x86_64-pc-windows-msvc.exe");
#[cfg(all(target_os = "windows", target_arch = "aarch64"))]
pub const FRPC_BYTES: &[u8] = include_bytes!("../binaries/frpc-aarch64-pc-windows-msvc.exe");
#[cfg(all(target_os = "macos", target_arch = "x86_64"))]
pub const FRPC_BYTES: &[u8] = include_bytes!("../binaries/frpc-x86_64-apple-darwin");
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
pub const FRPC_BYTES: &[u8] = include_bytes!("../binaries/frpc-aarch64-apple-darwin");

/// Install the bundled frpc into the data dir if it is missing or older than
/// the bundled version. User config is never touched.
pub fn ensure(data_dir: &Path) -> Result<(), String> {
    let dest = data_dir.join(crate::platform::FRPC_BINARY_NAME);
    let marker = data_dir.join("frpc.version");
    let current = std::fs::read_to_string(&marker).unwrap_or_default();
    if dest.exists() && current.trim() == BUNDLED_VERSION.trim() {
        return Ok(());
    }

    let tmp = dest.with_extension("tmp");
    std::fs::write(&tmp, FRPC_BYTES).map_err(|e| e.to_string())?;
    crate::platform::ensure_executable(&tmp).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&dest);
    std::fs::rename(&tmp, &dest).map_err(|e| e.to_string())?;
    std::fs::write(&marker, BUNDLED_VERSION).map_err(|e| e.to_string())?;
    Ok(())
}
