<div align="center">

# FrpX

**frp 轻量级桌面客户端：内置最新 frpc，配置、启动、日志一个窗口完成，不用再敲命令行。**

[![Rust](https://img.shields.io/badge/Rust-stable-000000?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![Tauri](https://img.shields.io/badge/Tauri-2-FFC131?style=flat-square&logo=tauri)](https://tauri.app/)
[![React](https://img.shields.io/badge/React-19-61DAFB?style=flat-square&logo=react)](https://react.dev/)
[![License](https://img.shields.io/badge/License-MIT-blue?style=flat-square)](LICENSE)
[![Windows](https://img.shields.io/badge/Windows-10%2F11-0078D4?style=flat-square&logo=windows)](https://www.microsoft.com/windows)
[![Linux](https://img.shields.io/badge/Linux-x86__64%20%2F%20arm64-FCC624?style=flat-square&logo=linux&logoColor=black)](https://kernel.org/)
[![macOS](https://img.shields.io/badge/macOS-11%2B%20universal-000000?style=flat-square&logo=apple)](https://www.apple.com/macos/)

[下载安装](#download) &nbsp;|&nbsp; [快速开始](#quick-start) &nbsp;|&nbsp; [特性](#features) &nbsp;|&nbsp; [架构](#architecture) &nbsp;|&nbsp; [常见问题](#faq)

</div>

---

## 为什么做 FrpX

每次用命令行启动 frpc 都要重复几件事：找到配置、改参数、切回终端、看日志。也试过其他图形客户端，但大多把 TOML 配置拆成几十个表单字段，改一个不常用的选项还得等作者适配。

FrpX 选择另一条路：保留 TOML 原文直接编辑，把启停进程和实时日志放在同一个窗口里。最新版 frpc 已内置在安装包中，首次启动自动释放，离线可用、无需单独下载。运行时文件优先放在同目录 `data/` 下，便携版拷到 U 盘就能用；安装版则写入用户配置目录。支持 Windows、Linux 与 macOS。

<a name="features"></a>

## 特性

- **跨平台**：Windows 10/11（x64、arm64）、Linux（x86_64、arm64）、macOS 11+（Intel / Apple Silicon 通用二进制）。
- **一键启停**：主页按钮控制 frpc，显示运行状态与当前服务器地址；启动前自动清理残留 frpc 进程。
- **TOML 原文编辑**：内置 CodeMirror 6 编辑器，本地打包、离线可用，保留语法高亮与基础校验，不拆表单。
- **内置最新 frpc**：安装包自带当前最新版 frpc，首次启动自动释放到数据目录，无需联网、无需单独安装；应用自更新时同步升级 frpc。
- **完全离线可用**：配置、启停、日志均不依赖外网；编辑器与 frpc 都打包在应用内。
- **实时日志**：后端通过 Tauri Event 推送 frpc 输出，按级别着色，保留最近 500 条，支持清空。
- **常用设置**：关闭窗口行为（直接退出 / 最小化到托盘）、开机自启、启动 FrpX 时自动拉起 frpc；设置保存在本地 SQLite。
- **轻量分发**：Tauri 使用系统 WebView，产物体积与内存占用远低于 Electron；提供安装包、便携版与 AppImage。

<a name="download"></a>

## 下载安装

前往 [Releases](https://github.com/ljh-sys/FrpX/releases) 下载对应平台资产：

| 平台 | 资产 | 说明 |
| --- | --- | --- |
| Windows x64 | `FrpX-v*-Windows-Setup.exe` / `.msi` / `-Portable.zip` | 安装器或便携版 |
| Windows arm64 | `FrpX-v*-Windows-arm64-Setup.exe` / `.msi` / `-Portable.zip` | ARM64 安装器或便携版 |
| Linux x86_64 | `FrpX-v*-Linux-x86_64.deb` / `.rpm` / `.AppImage` / `.tar.gz` | Debian/Ubuntu、Fedora/RHEL、免安装 |
| Linux arm64 | `FrpX-v*-Linux-arm64.deb` / `.rpm` / `.AppImage` / `.tar.gz` | ARM64 桌面 |
| macOS 通用版 | `FrpX-v*-macOS.dmg` / `.zip` / `.tar.gz` | Intel 与 Apple Silicon 通用，内含 `FrpX.app` |
| 校验文件 | `SHA256SUMS.txt` | 所有资产 SHA-256 |

**环境要求**

- **Windows**：Windows 10/11，需系统 WebView2（一般自带）。
- **Linux**：GTK 3 与 WebKit2GTK 4.1 桌面环境（Ubuntu 22.04+、Debian 12+、Fedora 40+ 等）。
- **macOS**：macOS 11 Big Sur 或更高，Intel / Apple Silicon。发布包为 ad-hoc 签名、未经 Apple 公证，首次打开需右键「打开」或移除隔离属性。

```bash
# Linux deb / rpm
sudo apt install ./FrpX-v2.0.0-Linux-x86_64.deb
sudo dnf install ./FrpX-v2.0.0-Linux-x86_64.rpm

# AppImage
chmod +x FrpX-v2.0.0-Linux-x86_64.AppImage
./FrpX-v2.0.0-Linux-x86_64.AppImage

# macOS：打开 dmg 后将 FrpX.app 拖入 Applications
open FrpX-v2.0.0-macOS.dmg
# 首次运行若被 Gatekeeper 拦截
xattr -dr com.apple.quarantine /Applications/FrpX.app
```

安装版、AppImage 与 macOS `.app` 会把用户数据写入用户配置目录；便携版 / `tar.gz` 解压后优先在程序旁 `data/` 保存数据。Linux deb/rpm 包名为 `frp-x`，同时提供 `frpx` 包名兼容以便平滑升级；卸载时使用 `sudo apt remove frp-x` 或 `sudo dnf remove frp-x`。

<a name="quick-start"></a>

## 快速开始

1. 安装或解压 FrpX 并启动（frpc 已内置，自动就绪）。
2. 到「配置」页改好 `serverAddr` 和 `token`，保存。
3. 回主页点启动；到「日志」页查看实时输出。

<a name="architecture"></a>

## 架构

```
FrpX（Tauri 2 + Rust + React 19 + TypeScript）
├── Rust 后端（src-tauri）
│   ├── main.rs        窗口、托盘、单实例、自启、关闭行为
│   ├── commands.rs    前端 IPC 命令
│   ├── frpc.rs        frpc 子进程管理、日志环形缓冲、事件推送
│   ├── frpc_embed.rs  内置最新 frpc，启动时释放到数据目录
│   ├── settings.rs    SQLite 设置存储与 JSON 设置迁移
│   ├── state.rs       应用状态与数据目录解析
│   └── platform.rs    进程清理与可执行权限（Windows/Linux/macOS）
├── React 前端（frontend）
│   ├── src/pages      主页 / 配置 / 日志 / 设置
│   ├── src/editor     CodeMirror 6 TOML 编辑器（本地打包）
│   ├── src/api.ts     Tauri invoke 封装
│   └── src/style.css  原有 UI 样式（保持不变）
└── 打包分发           Tauri bundler：NSIS/MSI、deb/rpm/AppImage、dmg/app
```

前端通过 `@tauri-apps/api` 调用 Rust 命令，日志与状态通过 Tauri Event 实时推送，无需 HTTP 服务。

### 数据目录

解析顺序：

1. 环境变量 `FRPX_DATA_DIR`。
2. 可执行文件同级的 `data/`（仅便携版；安装版、AppImage、macOS `.app` 会跳过）。
3. 用户配置目录：
   - Linux：`$XDG_CONFIG_HOME/FrpX`，默认 `~/.config/FrpX`
   - Windows：`%AppData%\FrpX`
   - macOS：`~/Library/Application Support/FrpX`

目录内主要文件：`frpc.toml`、`frpc` / `frpc.exe`、`frpc.version`、`frpx.db`（设置）。

### 从源码构建

依赖：

- Node.js 22+
- Rust stable（edition 2021）
- Linux：`libgtk-3-dev`、`libwebkit2gtk-4.1-dev`、`libayatana-appindicator3-dev`、`librsvg2-dev`、`libxdo-dev`、`libssl-dev`、`patchelf`
- macOS：Xcode Command Line Tools
- Windows：WebView2、Visual Studio Build Tools（Rust MSVC 工具链）

```bash
npm ci
bash scripts/fetch-frpc.sh   # 下载并暂存内置 frpc（编译必需，产物不入库）
npm run tauri dev      # 开发调试
npm run tauri build    # 构建当前平台安装包
```

Linux 可指定 bundles：

```bash
npm run tauri build -- --bundles deb,rpm,appimage
```

macOS 通用二进制：

```bash
rustup target add x86_64-apple-darwin aarch64-apple-darwin
npm run tauri build -- --target universal-apple-darwin --bundles app,dmg
```

### CI / 发布

- `.github/workflows/build.yml`：前端类型检查/测试/构建、Rust 测试、多平台 Tauri 编译。
- `.github/workflows/release.yml`：推送符合 SemVer 2.0 的 `v*` 标签时构建安装包并发布 GitHub Release；带预发布后缀的标签标记为 prerelease；手动触发仅生成工作流产物。

<a name="versioning"></a>

## 版本号规范

版本号遵循 [Semantic Versioning 2.0](https://semver.org/)，标签统一使用 `vMAJOR.MINOR.PATCH`：

- `MAJOR`：不兼容的改动或重大架构调整
- `MINOR`：向后兼容的新功能
- `PATCH`：向后兼容的问题修复
- 预发布后缀如 `v2.1.0-rc.1` 会自动标记为 prerelease

当前版本为 `v2.2.0`（Tauri 2 + Rust + React 19 + TypeScript，内置最新 frpc）。历史版本变更见 [Releases](https://github.com/ljh-sys/FrpX/releases)。

<a name="faq"></a>

## 常见问题

<details>
<summary><strong>frpc 被杀毒软件拦截</strong></summary>

frp 属于内网穿透 / 反向代理工具，部分杀毒软件会误报。将 FrpX 所在目录加入排除项即可。Linux/macOS 上程序会自动设置 `frpc` 可执行权限。

</details>

<details>
<summary><strong>Windows 启动 frpc 提示「拒绝访问 (os error 5)」</strong></summary>

多为 Windows 安全中心 / 杀毒软件 / 智能应用控制（Smart App Control）拦截了未签名的 `frpc.exe`。请任选其一：

- 将 FrpX 数据目录（安装版为 `%AppData%\FrpX`）或其中的 `frpc.exe` 加入 Windows 安全中心「病毒和威胁防护 → 排除项」；
- 若开启了「智能应用控制」，将其关闭（设置 → 隐私和安全性 → Windows 安全中心 → 应用和浏览器控制）；
- 第三方杀毒软件请把 `frpc.exe` 加白名单。

处理后回主页重试；FrpX 也会自动重试数次以避开杀软的瞬时扫描锁。v2.2.2 起，遇到该拦截会弹出提示框，可**一键添加 Defender 排除项（需管理员授权）并自动重试**；若为智能应用控制则给出关闭指引。

</details>

<details>
<summary><strong>Linux 启动失败或提示缺少 WebKitGTK</strong></summary>

确认安装了 GTK 3 与 WebKit2GTK 4.1 运行库。Debian/Ubuntu：`libgtk-3-0`、`libwebkit2gtk-4.1-0`；Fedora：`gtk3`、`webkit2gtk4.1`。AppImage 首次运行需 `chmod +x`，缺少 FUSE 时安装 `libfuse2`。

</details>

<details>
<summary><strong>macOS 提示应用已损坏或无法验证开发者</strong></summary>

发布包使用 ad-hoc 签名，未经 Apple 公证。首次打开请右键 `FrpX.app` 选择「打开」，或执行：

```bash
xattr -dr com.apple.quarantine /Applications/FrpX.app
```

</details>

<details>
<summary><strong>编辑器没有语法高亮</strong></summary>

CodeMirror 6 已本地打包进应用，不依赖 CDN。若仍异常，请检查前端构建是否完整（`npm run build`）。

</details>

## 贡献

欢迎提交 Issue 和 Pull Request。新增功能前建议先开 Issue 讨论方案，避免与既有设计方向冲突。

## 许可证

本项目基于 [MIT License](LICENSE) 开源。

## 致谢

- [frp](https://github.com/fatedier/frp)：高性能反向代理
- [Tauri](https://tauri.app/)：轻量跨平台桌面框架
- [CodeMirror](https://codemirror.net/)：代码编辑器
