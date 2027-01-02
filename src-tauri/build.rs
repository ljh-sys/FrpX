fn main() {
    // The bundled frpc must be staged before compiling (scripts/fetch-frpc.sh).
    let target = std::env::var("TARGET").unwrap_or_default();
    let file = match target.as_str() {
        "x86_64-unknown-linux-gnu" => "frpc-x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu" => "frpc-aarch64-unknown-linux-gnu",
        "x86_64-pc-windows-msvc" => "frpc-x86_64-pc-windows-msvc.exe",
        "aarch64-pc-windows-msvc" => "frpc-aarch64-pc-windows-msvc.exe",
        "x86_64-apple-darwin" => "frpc-x86_64-apple-darwin",
        "aarch64-apple-darwin" => "frpc-aarch64-apple-darwin",
        _ => "",
    };
    if !file.is_empty() && !std::path::Path::new("binaries").join(file).exists() {
        panic!("missing bundled frpc for {target}; run: scripts/fetch-frpc.sh {target}");
    }
    if !std::path::Path::new("binaries/frpc.version").exists() {
        panic!("missing binaries/frpc.version; run: scripts/fetch-frpc.sh");
    }
    tauri_build::build()
}
