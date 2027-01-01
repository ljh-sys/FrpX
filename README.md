<div align="center">

# FrpX

**frp 轻量级桌面客户端：下载、配置、启动、日志，一个窗口完成，不用再敲命令行。**

[![Go](https://img.shields.io/badge/Go-1.25+-00ADD8?style=flat-square&logo=go)](https://go.dev/)
[![Wails](https://img.shields.io/badge/Wails-v2-DF0000?style=flat-square&logo=wails)](https://wails.io)
[![License](https://img.shields.io/badge/License-MIT-blue?style=flat-square)](LICENSE)
[![Windows](https://img.shields.io/badge/Windows-10%2F11-0078D4?style=flat-square&logo=windows)](https://www.microsoft.com/windows)
[![Linux](https://img.shields.io/badge/Linux-x86__64%20%2F%20arm64-FCC624?style=flat-square&logo=linux&logoColor=black)](https://kernel.org/)
[![macOS](https://img.shields.io/badge/macOS-11%2B%20universal-000000?style=flat-square&logo=apple)](https://www.apple.com/macos/)

[下载安装](#download) &nbsp;|&nbsp; [快速开始](#quick-start) &nbsp;|&nbsp; [特性](#features) &nbsp;|&nbsp; [界面预览](#screenshots) &nbsp;|&nbsp; [架构](#architecture) &nbsp;|&nbsp; [常见问题](#faq)

</div>

---

<a name="why"></a>

## 为什么做 FrpX

每次用命令行启动 frpc 都要重复几件事：找到配置、改参数、切回终端、看日志。也试过其他图形客户端，但大多把 TOML 配置拆成几十个表单字段，改一个不常用的选项还得等作者适配。

FrpX 选择另一条路：保留 TOML 原文直接编辑，把下载 frpc、启停进程和实时日志放在同一个窗口里。可执行文件单文件免安装，运行时文件优先放在同目录 `data/` 下，拷到 U 盘就能用；在 Windows、Linux 与 macOS 桌面环境中均可运行。

<a name="features"></a>

## 特性

- **跨平台**：支持 Windows 10/11（x64、arm64）、Linux（x86_64、arm64，兼容 WebKitGTK 4.0 / 4.1 两代桌面环境）与 macOS 11+（Intel / Apple Silicon 通用二进制）。
- **一键启停**：主页按钮控制 frpc，显示运行状态与当前服务器地址；启动前会自动清理残留的 frpc 进程。
- **直接编辑 TOML**：内置 CodeMirror 编辑器，支持 TOML 语法高亮，保存即写入 `data/frpc.toml`。
- **多版本管理**：从 GitHub 获取 frp 最近 10 个发行版，按当前系统与 CPU 架构自动选择对应压缩包（Windows `.zip` / Linux 与 macOS `.tar.gz`），一键下载并解压出 `frpc.exe` 或 `frpc`，记录当前版本。
- **代理自动回退**：下载与查询版本时按「环境变量代理 → 系统代理（Windows 注册表 / Linux GNOME gsettings / macOS scutil）→ 直连」顺序尝试，国内外网络环境均可用。
- **实时日志**：同时捕获 frpc 的 stdout 与 stderr，过滤 ANSI 颜色码，按级别着色，保留最近 500 行；采用增量拉取，不在前端全量刷新。
- **常用设置**：支持关闭窗口行为（直接退出 / 最小化到托盘）、开机自启（Windows 写入当前用户注册表 Run 项，Linux 写入 XDG autostart `.desktop` 文件，macOS 写入 LaunchAgent）、启动 FrpX 时自动拉起 frpc。

<a name="screenshots"></a>

## 界面预览

| 主页 | 配置 | 版本 |
|:---:|:---:|:---:|
| <img src="docs/主页.png" width="280" alt="主页：启停按钮与运行状态"> | <img src="docs/配置.png" width="280" alt="配置：frpc.toml 编辑器"> | <img src="docs/版本.png" width="280" alt="版本：frpc 版本列表"> |

| 日志 | 设置 |
|:---:|:---:|
| <img src="docs/日志.png" width="280" alt="日志：实时运行日志"> | <img src="docs/设置.png" width="280" alt="设置：关闭行为、开机自启、自动启动 frpc"> |

<a name="download"></a>

## 下载安装

### 环境要求

**Windows**

- Windows 10 / 11（依赖系统自带 WebView2），支持 x64 与 arm64
- 无需安装 Go、Node.js 等开发环境

**macOS**

- macOS 11 Big Sur 或更高版本，支持 Intel 与 Apple Silicon（通用二进制）
- 下载包为 ad-hoc 签名、未经 Apple 公证，首次打开需在「系统设置 → 隐私与安全性」中允许，或右键点击应用选择「打开」

**Linux**

- 支持 GTK 3 与 WebKit2GTK 的桌面环境（X11 / Wayland 均可）
- 支持 x86_64 与 arm64
- 根据系统选择对应的发行包或构建版本：

| 发行版示例 | 推荐下载 | 运行时依赖 |
| --- | --- | --- |
| Ubuntu 22.04+ / Debian 13+ / Fedora 40+ / Arch | `FrpX-v*-Linux-x86_64.deb` / `.rpm` / `.AppImage` | `libgtk-3-0`、`libwebkit2gtk-4.1-0` |
| Ubuntu 22.04 arm64+ / Debian 13 arm64+ | `FrpX-v*-Linux-arm64.deb` / `.rpm` / `.AppImage` | `libgtk-3-0`、`libwebkit2gtk-4.1-0` |
| Ubuntu 22.04 / Debian 12（仅有 WebKitGTK 4.0） | `FrpX-v*-Linux-x86_64-webkit40.deb` / `.rpm` / `.tar.gz` | `libgtk-3-0`、`libwebkit2gtk-4.0-37` |

常见发行版安装依赖：

```bash
# Ubuntu 22.04+ / Debian 13+（WebKitGTK 4.1）
sudo apt update && sudo apt install -y libgtk-3-0 libwebkit2gtk-4.1-0

# Debian 12 / 仅有 WebKitGTK 4.0 的环境
sudo apt update && sudo apt install -y libgtk-3-0 libwebkit2gtk-4.0-37

# Fedora 40+
sudo dnf install -y gtk3 webkit2gtk4.1

# Arch Linux / Manjaro
sudo pacman -S --needed gtk3 webkit2gtk-4.1
```

### 安装包

每个发布版本通过 [Releases](https://github.com/ljh-sys/FrpX/releases) 提供以下文件（另附 `SHA256SUMS.txt`）：

| 平台 | 文件 | 说明 |
| --- | --- | --- |
| Windows x64 | `FrpX-v*-Windows-Setup.exe` | 安装向导，安装到当前用户目录，创建开始菜单与桌面快捷方式，支持卸载 |
| Windows x64 | `FrpX-v*-Windows-Portable.zip` | 绿色便携版，解压即用 |
| Windows arm64 | `FrpX-v*-Windows-arm64-Setup.exe` / `-Portable.zip` | Windows on ARM 版本 |
| Linux x86_64 | `FrpX-v*-Linux-x86_64.deb` / `.rpm` / `.AppImage` | WebKitGTK 4.1 版，安装命令见下 |
| Linux arm64 | `FrpX-v*-Linux-arm64.deb` / `.rpm` / `.AppImage` | WebKitGTK 4.1 版 |
| Linux x86_64（兼容） | `FrpX-v*-Linux-x86_64-webkit40.deb` / `.rpm` / `.tar.gz` | WebKitGTK 4.0 兼容版，适合 Debian 12 等旧环境 |
| macOS 通用版 | `FrpX-v*-macOS.dmg` / `.zip` / `.tar.gz` | Intel 与 Apple Silicon 通用，解压后得到 `FrpX.app` |

```bash
# Debian / Ubuntu
sudo apt install ./FrpX-v1.2.0-Linux-x86_64.deb

# Fedora / RHEL / openSUSE
sudo dnf install ./FrpX-v1.2.0-Linux-x86_64.rpm

# AppImage（无需安装）
chmod +x FrpX-v1.2.0-Linux-x86_64.AppImage
./FrpX-v1.2.0-Linux-x86_64.AppImage

# macOS（打开 dmg 后将 FrpX.app 拖入 Applications）
open FrpX-v1.2.0-macOS.dmg
# 首次运行若被 Gatekeeper 拦截，可移除隔离属性
xattr -dr com.apple.quarantine /Applications/FrpX.app
```

deb / rpm 包会把可执行文件安装为 `/usr/bin/frpx`，同时安装桌面菜单项、图标与 AppStream 元数据。Windows 安装版、AppImage 与 macOS `.app` 会把用户数据写入用户配置目录；只有便携版 / `tar.gz` 解压后才会在程序旁的 `data/` 目录保存数据。

### 使用步骤

1. 到 [Releases](https://github.com/ljh-sys/FrpX/releases) 页面或 CI 构建产物下载适合当前系统的安装包或压缩包。
2. Windows 运行安装器或解压便携版后双击 `FrpX.exe`；Linux 通过 `.deb` / `.rpm` 安装后从应用菜单启动 `FrpX`，或直接运行 tar.gz 中的 `frpx` / AppImage；macOS 将 `FrpX.app` 拖入 Applications 后启动。
3. 首次启动会生成 `data/` 目录和默认配置 `data/frpc.toml`（若程序所在目录不可写，则自动改用用户配置目录，见下表）。
4. 进入「版本」页下载一个 frpc，进入「配置」页填写服务器信息，回到主页点击启动。

### 运行时文件

| 路径 | 说明 |
| --- | --- |
| `data/frpc.exe` / `data/frpc` | 已下载的 frpc 二进制（Windows 为 `frpc.exe`，Linux / macOS 为 `frpc`），切换版本时会被替换 |
| `data/frpc.toml` | frpc 客户端配置，缺失时自动生成默认模板 |
| `data/frpx_settings.json` | FrpX 自身设置（关闭行为、自启等） |
| `data/frpc.version` | 当前 frpc 版本号标记 |

`data/` 目录解析顺序：

1. 环境变量 `FRPX_DATA_DIR` 指定的目录（便于自定义或调试）。
2. 可执行文件同级的 `data/` 目录（仅便携版 / 解压即用模式；安装版、AppImage 与 macOS `.app` 会跳过这一项）。
3. 用户配置目录：
   - Linux：`$XDG_CONFIG_HOME/FrpX`，默认 `~/.config/FrpX`
   - Windows：`%AppData%\FrpX`
   - macOS：`~/Library/Application Support/FrpX`

Windows 安装器会在程序旁放置 `installed.flag` 标记，因此即使安装目录可写，也会使用用户配置目录保存数据，不会在卸载时误删配置。macOS 通过可执行文件位于 `.app/Contents/MacOS` 自动识别安装包形态。

<a name="quick-start"></a>

## 快速开始

在「配置」页粘贴并修改一个最小可用配置：

```toml
serverAddr = "x.x.x.x"   # 替换为你的 frps 服务器地址
serverPort = 7000

auth.method = "token"
auth.token = "替换为你的 token"

[[proxies]]
name = "ssh"
type = "tcp"
localIP = "127.0.0.1"
localPort = 22
remotePort = 6000
```

保存后回到主页点击启动，再进入「日志」页确认出现 `start proxy success`，即表示穿透成功。

<a name="comparison"></a>

## 与其他客户端的区别

| | FrpX | 表单式客户端 |
| --- | --- | --- |
| 配置方式 | 直接编辑 TOML | 每个字段对应一个表单项 |
| 新增 frp 特性 | 写入 TOML 即可使用 | 需要等待客户端适配 |
| 分发形式 | 单文件便携版 / 安装包 / AppImage / deb / rpm / dmg / zip，约 4–11 MB | 通常带安装包，体积更大 |
| 支持平台 | Windows / Linux / macOS | 视实现而定 |
| 适合人群 | 看得懂 TOML，希望怎么配就怎么配 | 完全不想接触配置文件 |

简而言之：如果你觉得「表单还不如直接写文件」，FrpX 就是为此设计的。

<a name="architecture"></a>

## 架构

```text
FrpX（Go + Wails v2 + WebView2 / WebKitGTK / WKWebView）
├── Go 后端
│   ├── main.go             窗口、数据目录解析、设置读写
│   ├── platform_windows.go Windows 进程管理、注册表代理与自启
│   ├── platform_linux.go   Linux /proc 进程清理、XDG 自启、GNOME 代理
│   ├── platform_darwin.go  macOS 进程清理、LaunchAgent 自启、scutil 代理
│   ├── app.go              暴露给前端的绑定方法
│   ├── frpc.go             frpc 子进程管理与日志环形缓冲
│   └── update.go           GitHub Releases 查询、代理探测、zip / tar.gz 解压
└── 前端（go:embed 打进可执行文件）
    ├── index.html          五个页面骨架
    ├── app.js              页面逻辑、轮询与 Wails 绑定调用
    └── style.css           Material 风格界面
```

前端通过 `window.go.main.App.<Method>()` 直接调用 Go 方法，不需要额外的 HTTP 服务。

### 仓库结构

```text
frontend/                 前端页面与交互逻辑
docs/                     界面截图
assets/                   应用图标（ico / icns / png 多尺寸）
packaging/                Linux 桌面项、AppStream 元数据与 Windows NSIS 安装脚本
scripts/                  Linux（deb/rpm/tar.gz/AppImage）、Windows 与 macOS 打包脚本
.github/workflows/        多平台 CI 构建与 Release 发布流程
app.go                    Wails 绑定与配置读写
frpc.go                   frpc 进程与日志
update.go                 frp 版本查询、下载与解压
main.go                   入口、窗口与数据目录
platform_windows.go       Windows 平台适配
platform_linux.go         Linux 平台适配
platform_darwin.go        macOS 平台适配
update_test.go            平台资源筛选与解压测试
```

<a name="build"></a>

## 从源码构建

### 前置依赖

- Go 1.25+
- **Windows**：Windows 10/11，无需额外 C 编译器（`CGO_ENABLED=0` 即可构建）；如使用 Wails CLI，需安装 GCC 与 WebView2
- **macOS**：Xcode Command Line Tools（`xcode-select --install`），用于编译 cgo 与打包 `.app` / `.dmg`
- **Linux**：`libgtk-3-dev` 以及对应版本的 WebKitGTK 开发包：
  - WebKitGTK 4.0：`libwebkit2gtk-4.0-dev`
  - WebKitGTK 4.1：`libwebkit2gtk-4.1-dev`

```bash
# Ubuntu 22.04 / Debian 12（WebKitGTK 4.0）
sudo apt install -y libgtk-3-dev libwebkit2gtk-4.0-dev

# Ubuntu 24.04+ / Debian 13+（WebKitGTK 4.1）
sudo apt install -y libgtk-3-dev libwebkit2gtk-4.1-dev
```

### 编译

**Windows**

```powershell
$env:CGO_ENABLED = "0"
go build -tags "desktop,production" -ldflags "-s -w -H windowsgui" -o FrpX.exe .
```

**Linux（WebKitGTK 4.0，适用于 Ubuntu 22.04 / Debian 12 等旧发行版）**

```bash
CGO_ENABLED=1 go build -tags "desktop,production" -ldflags "-s -w" -o FrpX .
```

**Linux（WebKitGTK 4.1，适用于 Ubuntu 24.04+ / Debian 13+ / Fedora 40+ / Arch）**

```bash
CGO_ENABLED=1 go build -tags "desktop,production,webkit2_41" -ldflags "-s -w" -o FrpX .
```

**macOS（通用二进制，需在 macOS 上执行）**

```bash
CGO_ENABLED=1 CGO_CFLAGS="-mmacosx-version-min=11.0" \
  CGO_LDFLAGS="-framework UniformTypeIdentifiers -mmacosx-version-min=11.0" \
  GOOS=darwin GOARCH=arm64 go build -tags "desktop,production" -ldflags "-s -w" -o dist/FrpX-arm64 .
CGO_ENABLED=1 CGO_CFLAGS="-mmacosx-version-min=11.0" \
  CGO_LDFLAGS="-framework UniformTypeIdentifiers -mmacosx-version-min=11.0" \
  GOOS=darwin GOARCH=amd64 go build -tags "desktop,production" -ldflags "-s -w" -o dist/FrpX-amd64 .
lipo -create -output dist/FrpX dist/FrpX-amd64 dist/FrpX-arm64
```

产物位于当前目录 `FrpX.exe`、`FrpX` 或 `dist/FrpX`。也可以使用 Wails CLI 的 `wails build`（会自动带上 `desktop,production` 构建标签）；如需开发调试，使用 `wails dev` 可获得前端热重载。直接使用 `go build` 时必须手动保留 `-tags "desktop,production"`。

### 多平台 CI 构建

仓库内置两个 GitHub Actions 工作流：

- `.github/workflows/build.yml`：推送代码或 PR 时构建并上传原始可执行文件：

| 产物 | 平台 | 说明 |
| --- | --- | --- |
| `FrpX-windows-amd64.exe` | Windows x64 | 单文件，依赖系统 WebView2 |
| `FrpX-windows-arm64.exe` | Windows arm64 | 单文件，依赖系统 WebView2 |
| `FrpX-linux-amd64` | Linux x64 | 基于 Ubuntu 22.04 + WebKitGTK 4.0 构建 |
| `FrpX-linux-amd64-webkit41` | Linux x64 | 基于 Ubuntu 22.04 + WebKitGTK 4.1 构建（glibc 2.35 基线） |
| `FrpX-linux-arm64-webkit41` | Linux arm64 | 基于 Ubuntu 22.04 arm64 + WebKitGTK 4.1 构建 |
| `FrpX-macos-universal` | macOS 通用版 | 在 macOS 15 runner 上构建的 x86_64 + arm64 二进制 |

- `.github/workflows/release.yml`：推送符合 SemVer 2.0 的 `v*` 标签（如 `v1.2.0`、`v1.3.0-rc.1`）时自动构建安装包并发布 GitHub Release，带预发布后缀的标签会标记为 prerelease；不规范的标签会被直接拒绝。也可以在 Actions 页面手动触发（仅生成工作流产物，不创建 Release）：

| 平台 | 发布资产 |
| --- | --- |
| Windows | x64 / arm64 的 NSIS 安装器与便携版 zip |
| Linux | x86_64 / arm64 的 deb、rpm、AppImage 与 tar.gz |
| Linux 兼容版 | x86_64 的 WebKitGTK 4.0 deb、rpm 与 tar.gz |
| macOS | 通用版的 dmg、zip 与 tar.gz（内含 `FrpX.app`） |
| 校验文件 | `SHA256SUMS.txt` |

### 版本号规范

版本号遵循 [Semantic Versioning 2.0](https://semver.org/)，标签统一使用 `vMAJOR.MINOR.PATCH` 前缀：

- `MAJOR`：不兼容的改动或重大架构调整
- `MINOR`：向后兼容的新功能，例如新增操作系统支持或安装包格式
- `PATCH`：向后兼容的问题修复
- 需要提前验证时可使用预发布后缀，如 `v1.3.0-rc.1`，发布时会自动标记为 prerelease

`release.yml` 会在构建前校验标签格式，不符合 SemVer 的标签不会创建 Release。已发布版本的语义对应关系如下：

| 版本 | 主要内容 |
| --- | --- |
| `v1.0.0` | 初始 Windows 桌面客户端 |
| `v1.1.0` | 新增 Linux 跨平台支持与 Windows / Linux 安装包 |
| `v1.2.0` | 新增 macOS 通用二进制支持与 dmg / zip / tar.gz 分发 |

### 本地打包

在具备对应构建依赖的 Linux 环境中，可以对编译好的二进制直接打包：

```bash
# Linux：deb + rpm + tar.gz
scripts/package-linux.sh --binary dist/frpx --arch amd64 \
  --version 1.2.0 --tag v1.2.0 --out release-assets

# Linux：AppImage（首次运行会下载 linuxdeploy / appimagetool）
scripts/build-appimage.sh --binary dist/frpx --arch amd64 \
  --version 1.2.0 --tag v1.2.0 --out release-assets

# Windows（需要 makensis 和 zip，可在 Linux 上交叉打包）
scripts/package-windows.sh --binary dist/FrpX.exe --arch amd64 \
  --version 1.2.0 --tag v1.2.0 --out release-assets

# macOS（需在 macOS 上执行，生成 dmg / zip / tar.gz）
scripts/package-macos.sh --binary dist/FrpX --arch universal \
  --version 1.2.0 --tag v1.2.0 --out release-assets
```

<a name="faq"></a>

## 常见问题

<details>
<summary><strong>frpc 被杀毒软件拦截</strong></summary>

frp 属于内网穿透 / 反向代理工具，部分杀毒软件会误报。将 FrpX 所在目录加入 Windows Defender 排除项即可。Linux 上请确保 `data/frpc` 具有可执行权限（程序会自动设置）。

</details>

<details>
<summary><strong>Linux 启动失败或提示缺少 WebKitGTK</strong></summary>

确认安装了与构建版本匹配的 WebKitGTK：

- `FrpX-linux-amd64` 或文件名带 `-webkit40` 的包需要 `libwebkit2gtk-4.0`
- `FrpX-linux-amd64-webkit41`、`FrpX-linux-arm64-webkit41` 以及默认发布包（deb / rpm / AppImage）需要 `libwebkit2gtk-4.1`

可用 `ldd /usr/bin/frpx | grep -i webkit` 检查缺失的库。AppImage 已自带 GTK / WebKitGTK 库，但仍要求宿主机 glibc 版本不低于 Ubuntu 22.04（glibc 2.35）。若界面黑屏或白屏，可尝试设置 `WEBKIT_DISABLE_DMABUF_RENDERER=1` 或 `WEBKIT_DISABLE_COMPOSITING_MODE=1` 后启动；FrpX 默认已关闭 WebView 硬件加速以兼容更多 Linux 显卡与虚拟机环境。

</details>

<details>
<summary><strong>任务栏或资源管理器图标没有更新</strong></summary>

Windows 按路径缓存图标。执行 `ie4uinit -ClearIconCache` 刷新缓存，或取消固定后重新固定，仍不生效时重启资源管理器。Linux 桌面图标缓存可在注销或重启桌面环境后刷新。

</details>

<details>
<summary><strong>macOS 提示应用已损坏或无法验证开发者</strong></summary>

发布包使用 ad-hoc 签名，未经过 Apple 公证。首次打开时请右键点击 `FrpX.app` 选择「打开」，或在终端执行：

```bash
xattr -dr com.apple.quarantine /Applications/FrpX.app
```

</details>

<details>
<summary><strong>「版本」页获取失败</strong></summary>

先检查网络和代理。FrpX 会按「环境变量代理 → 系统代理（Windows 注册表 / Linux GNOME gsettings / macOS scutil）→ 直连」的顺序尝试访问 GitHub，全部失败才会报错。也可以在浏览器中确认能否正常打开 GitHub Releases 页面。

</details>

<details>
<summary><strong>编辑器没有语法高亮</strong></summary>

编辑器使用 CodeMirror，脚本与样式从 CDN 加载。离线环境下会自动退化为普通文本框，仍可正常编辑和保存。

</details>

<details>
<summary><strong>Linux 开机自启写到了哪里？</strong></summary>

Linux 下会在 `~/.config/autostart/frpx.desktop`（遵循 `$XDG_CONFIG_HOME`）创建或删除桌面自启项，适用于 GNOME、KDE、XFCE 等遵循 XDG Autostart 规范的桌面环境；无桌面环境的服务器或容器不会产生实际自启效果。

</details>

<details>
<summary><strong>编译报错</strong></summary>

确认 Go 版本为 1.25 或更高，并且：

- Linux 构建需安装对应 WebKitGTK 开发包并设置 `CGO_ENABLED=1`，WebKitGTK 4.1 环境需加 `webkit2_41` 构建标签。
- Windows 直接构建时设置 `CGO_ENABLED=0`，并保留 `desktop,production` 构建标签。

</details>

<a name="contributing"></a>

## 贡献

欢迎提交 Issue 和 Pull Request。新增功能前建议先开 Issue 讨论方案，避免与既有设计方向冲突。

<a name="license"></a>

## 许可证

本项目基于 [MIT License](LICENSE) 开源。

## 致谢

- [frp](https://github.com/fatedier/frp)：高性能反向代理
- [Wails](https://wails.io)：Go + WebView2 / WebKitGTK 桌面应用框架
- [CodeMirror](https://codemirror.net/)：代码编辑器
