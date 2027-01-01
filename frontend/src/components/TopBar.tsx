import type { ReactElement } from "react";
import { useStore } from "../store";
import type { PageId } from "../types";
import {
  ConfigIcon,
  HomeIcon,
  LogsIcon,
  SettingsIcon,
  VersionsIcon,
} from "./icons";

const NAV_ITEMS: { page: PageId; label: string; icon: ReactElement }[] = [
  { page: "home", label: "主页", icon: <HomeIcon /> },
  { page: "config", label: "配置", icon: <ConfigIcon /> },
  { page: "versions", label: "版本", icon: <VersionsIcon /> },
  { page: "logs", label: "日志", icon: <LogsIcon /> },
  { page: "settings", label: "设置", icon: <SettingsIcon /> },
];

export default function TopBar() {
  const activePage = useStore((s) => s.activePage);
  const setPage = useStore((s) => s.setPage);

  return (
    <header id="topbar">
      <div className="topbar-left">
        <span className="logo-text">
          Frp<span className="logo-accent">X</span>
        </span>
      </div>
      <nav className="topbar-nav">
        {NAV_ITEMS.map((item) => (
          <div
            key={item.page}
            className={
              "nav-item" + (activePage === item.page ? " active" : "")
            }
            data-page={item.page}
            onClick={() => setPage(item.page)}
          >
            {item.icon}
            <span>{item.label}</span>
          </div>
        ))}
      </nav>
    </header>
  );
}
