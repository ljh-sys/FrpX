<div align="center">

# FrpX

**frp 轻量级桌面客户端：下载、配置、启动、日志，一个窗口完成，不用再敲命令行。**

[![Go](https://img.shields.io/badge/Go-1.25+-00ADD8?style=flat-square&logo=go)](https://go.dev/)
[![Wails](https://img.shields.io/badge/Wails-v2-DF0000?style=flat-square&logo=wails)](https://wails.io)
[![License](https://img.shields.io/badge/License-MIT-blue?style=flat-square)](LICENSE)
[![Windows](https://img.shields.io/badge/Windows-10%2F11-0078D4?style=flat-square&logo=windows)](https://www.microsoft.com/windows)

[下载安装](#download) &nbsp;|&nbsp; [快速开始](#quick-start) &nbsp;|&nbsp; [特性](#features) &nbsp;|&nbsp; [界面预览](#screenshots) &nbsp;|&nbsp; [架构](#architecture) &nbsp;|&nbsp; [常见问题](#faq)

</div>

---

<a name="why"></a>

## 为什么做 FrpX

每次用命令行启动 frpc 都要重复几件事：找到配置、改参数、切回终端、看日志。也试过其他图形客户端，但大多把 TOML 配置拆成几十个表单字段，改一个不常用的选项还得等作者适配。

FrpX 选择另一条路：保留 TOML 原文直接编辑，把下载 frpc、启停进程和实时日志放在同一个窗口里。可执行文件单文件免安装，所有运行时文件都在同目录 `data/` 下，拷到 U 盘就能用。

<a name="features"></a>

## 特性

- **一键启停**：主页按钮控制 frpc，显示运行状态与当前服务器地址；启动前会自动清理残留的 `frpc.exe` 进程。
- **直接编辑 TOML**：内置 CodeMirror 编辑器，支持 TOML 语法高亮，保存即写入 `data/frpc.toml`。
- **多版本管理**：从 GitHub 获取 frp 最近 10 个发行版，筛选 Windows amd64 压缩包，一键下载并解压出 `frpc.exe`，记录当前版本。
- **代理自动回退**：下载与查询版本时按「环境变量代理 → Windows 注册表系统代理 → 直连」顺序尝试，国内外网络环境均可用。
- **实时日志**：同时捕获 frpc 的 stdout 与 stderr，过滤 ANSI 颜色码，按级别着色，保留最近 500 行；采用增量拉取，不在前端全量刷新。
- **常用设置**：支持关闭窗口行为（直接退出 / 最小化到托盘）、开机自启（写入当前用户注册表 Run 项）、启动 FrpX 时自动拉起 frpc。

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

- Windows 10 / 11（依赖系统自带 WebView2）
- 无需安装 Go、Node.js 等开发环境

### 使用步骤

1. 到 [Releases](https://github.com/ljh-sys/FrpX/releases) 页面下载最新版 `FrpX.exe`，放到任意目录（U 盘也可）。
2. 双击运行。首次启动会在同目录生成 `data/` 和默认配置 `data/frpc.toml`。
3. 进入「版本」页下载一个 frpc，进入「配置」页填写服务器信息，回到主页点击启动。

### 运行时文件

| 路径 | 说明 |
| --- | --- |
| `data/frpc.exe` | 已下载的 frpc 二进制，切换版本时会被替换 |
| `data/frpc.toml` | frpc 客户端配置，缺失时自动生成默认模板 |
| `data/frpx_settings.json` | FrpX 自身设置（关闭行为、自启等） |
| `data/frpc.version` | 当前 frpc 版本号标记 |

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
| 分发形式 | 单文件，约 11 MB | 通常带安装包，体积更大 |
| 适合人群 | 看得懂 TOML，希望怎么配就怎么配 | 完全不想接触配置文件 |

简而言之：如果你觉得「表单还不如直接写文件」，FrpX 就是为此设计的。

<a name="architecture"></a>

## 架构

```text
FrpX.exe（Go + Wails v2 + WebView2）
├── Go 后端
│   ├── main.go      窗口、设置读写、注册表自启
│   ├── app.go       暴露给前端的绑定方法
│   ├── frpc.go      frpc 子进程管理与日志环形缓冲
│   └── update.go    GitHub Releases 查询、代理探测、下载解压
└── 前端（go:embed 打进可执行文件）
    ├── index.html   五个页面骨架
    ├── app.js       页面逻辑、轮询与 Wails 绑定调用
    └── style.css    Material 风格界面
```

前端通过 `window.go.main.App.<Method>()` 直接调用 Go 方法，不需要额外的 HTTP 服务。

### 仓库结构

```text
frontend/    前端页面与交互逻辑
docs/        界面截图
app.go       Wails 绑定与配置读写
frpc.go      frpc 进程与日志
update.go    frp 版本查询与下载
main.go      入口、窗口与系统设置
```

<a name="build"></a>

## 从源码构建

### 前置依赖

- Go 1.25+
- [Wails CLI v2](https://wails.io/docs/gettingstarted/installation)
- GCC（MSYS2 mingw64）
- 系统 WebView2

### 编译

```powershell
$env:CGO_ENABLED = 1

# 直接构建
wails build

# 或带上体积优化参数
wails build -ldflags "-s -w -H windowsgui"
```

产物位于 `build/bin/FrpX.exe`。如需开发调试，使用 `wails dev` 可获得前端热重载。必须使用 `wails build`（会带上 `desktop,production` 构建标签），直接 `go build` 会因缺少 Wails 生成代码而失败。

<a name="faq"></a>

## 常见问题

<details>
<summary><strong>frpc.exe 被杀毒软件拦截</strong></summary>

frp 属于内网穿透 / 反向代理工具，部分杀毒软件会误报。将 FrpX 所在目录加入 Windows Defender 排除项即可。

</details>

<details>
<summary><strong>任务栏或资源管理器图标没有更新</strong></summary>

Windows 按路径缓存图标。执行 `ie4uinit -ClearIconCache` 刷新缓存，或取消固定后重新固定，仍不生效时重启资源管理器。

</details>

<details>
<summary><strong>「版本」页获取失败</strong></summary>

先检查网络和代理。FrpX 会按「环境变量 → 注册表系统代理 → 直连」的顺序尝试访问 GitHub，两者都失败才会报错。也可以在浏览器中确认能否正常打开 GitHub Releases 页面。

</details>

<details>
<summary><strong>编辑器没有语法高亮</strong></summary>

编辑器使用 CodeMirror，脚本与样式从 CDN 加载。离线环境下会自动退化为普通文本框，仍可正常编辑和保存。

</details>

<details>
<summary><strong>编译报错</strong></summary>

确认已设置 `CGO_ENABLED=1` 并安装了 GCC；同时检查是否使用了 `wails build` 而不是 `go build`。Go 版本需要 1.25 或更高。

</details>

<a name="contributing"></a>

## 贡献

欢迎提交 Issue 和 Pull Request。新增功能前建议先开 Issue 讨论方案，避免与既有设计方向冲突。

<a name="license"></a>

## 许可证

本项目基于 [MIT License](LICENSE) 开源。

## 致谢

- [frp](https://github.com/fatedier/frp)：高性能反向代理
- [Wails](https://wails.io)：Go + WebView2 桌面应用框架
- [CodeMirror](https://codemirror.net/)：代码编辑器
