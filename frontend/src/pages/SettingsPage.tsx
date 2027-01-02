import { useEffect, useState } from "react";
import { DropdownArrow } from "../components/icons";
import { useStore } from "../store";
import { useUpdater } from "../update";
import type { CloseBehavior } from "../types";

export default function SettingsPage() {
  const active = useStore((s) => s.activePage === "settings");
  const settings = useStore((s) => s.settings);
  const appVersion = useStore((s) => s.appVersion);
  const [open, setOpen] = useState(false);

  useEffect(() => {
    if (active) void useStore.getState().loadSettings();
  }, [active]);

  // Close the dropdown when clicking anywhere outside of it.
  useEffect(() => {
    const onClick = (e: MouseEvent) => {
      if (!(e.target as Element).closest(".dropdown")) setOpen(false);
    };
    document.addEventListener("click", onClick);
    return () => document.removeEventListener("click", onClick);
  }, []);

  const closeLabel =
    settings.close_behavior === "tray" ? "最小化到托盘" : "直接退出";

  const upPhase = useUpdater((s) => s.phase);
  const upSupported = useUpdater((s) => s.supported);
  const upVersion = useUpdater((s) => s.version);
  const upBusy = upPhase === "checking" || upPhase === "downloading" || upPhase === "installing";
  const updateSublabel = !upSupported
    ? "当前安装方式请通过包管理器或重新下载更新"
    : upPhase === "available"
      ? `发现新版本 v${upVersion}`
      : upPhase === "uptodate"
        ? `已是最新（${appVersion}）`
        : upPhase === "checking"
          ? "检查中…"
          : `当前版本 ${appVersion}`;

  const selectBehavior = (value: CloseBehavior) => {
    setOpen(false);
    void useStore.getState().saveSetting({ close_behavior: value });
  };

  return (
    <div id="page-settings" className={"page" + (active ? " active" : "")}>
      <div className="content-scroll">
        <div className="page-title-row">
          <h2 className="page-title">设置</h2>
        </div>
        <div className="settings-list">
          <div className="setting-row">
            <div className="setting-text">
              <div className="setting-label">关闭窗口行为</div>
              <div className="setting-sublabel">关闭窗口时执行的操作</div>
            </div>
            <div
              className={"dropdown" + (open ? " open" : "")}
              id="dropdownCloseBehavior"
            >
              <button
                className="dropdown-btn"
                onClick={() => setOpen((o) => !o)}
              >
                <span id="dropdownCloseLabel">{closeLabel}</span>
                <DropdownArrow />
              </button>
              <div className="dropdown-menu">
                <div
                  className={
                    "dropdown-item" +
                    (settings.close_behavior === "exit" ? " active" : "")
                  }
                  data-value="exit"
                  onClick={() => selectBehavior("exit")}
                >
                  直接退出
                </div>
                <div
                  className={
                    "dropdown-item" +
                    (settings.close_behavior === "tray" ? " active" : "")
                  }
                  data-value="tray"
                  onClick={() => selectBehavior("tray")}
                >
                  最小化到托盘
                </div>
              </div>
            </div>
          </div>
          <div className="setting-row">
            <div className="setting-text">
              <div className="setting-label">开机自启</div>
              <div className="setting-sublabel">系统启动时自动运行 FrpX</div>
            </div>
            <label className="switch">
              <input
                type="checkbox"
                id="settingAutoStart"
                checked={settings.autostart}
                onChange={(e) =>
                  void useStore
                    .getState()
                    .saveSetting({ autostart: e.target.checked })
                }
              />
              <span className="switch-track"></span>
            </label>
          </div>
          <div className="setting-row">
            <div className="setting-text">
              <div className="setting-label">自动启动 frpc</div>
              <div className="setting-sublabel">启动 FrpX 时自动启动 frpc</div>
            </div>
            <label className="switch">
              <input
                type="checkbox"
                id="settingAutoStartFrpc"
                checked={settings.auto_start_frpc}
                onChange={(e) =>
                  void useStore
                    .getState()
                    .saveSetting({ auto_start_frpc: e.target.checked })
                }
              />
              <span className="switch-track"></span>
            </label>
          </div>
          <div className="setting-row">
            <div className="setting-text">
              <div className="setting-label">应用更新</div>
              <div className="setting-sublabel">{updateSublabel}</div>
            </div>
            <button
              className="btn-text"
              disabled={upBusy || !upSupported}
              onClick={() => void useUpdater.getState().check(true)}
            >
              检查更新
            </button>
          </div>
        </div>
        <div className="about-section">
          <div className="about-brand">
            <span className="about-logo">
              Frp<span className="logo-accent">X</span>
            </span>
            <span className="about-version" id="frpxVersion">
              {appVersion}
            </span>
          </div>
          <span className="about-desc">frp 轻量级桌面客户端</span>
        </div>
      </div>
    </div>
  );
}
