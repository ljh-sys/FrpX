import { useEffect, useLayoutEffect, useRef } from "react";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import * as api from "../api";
import { TrashIcon } from "../components/icons";
import { useStore } from "../store";
import type { LogEntry } from "../types";
import { getLogClass } from "../utils";

export default function LogsPage() {
  const active = useStore((s) => s.activePage === "logs");
  const logs = useStore((s) => s.logs);
  const terminalRef = useRef<HTMLDivElement>(null);
  const wasAtBottomRef = useRef(true);

  // Accumulate logs only while the logs page is visible; the backend keeps
  // its own buffer, so we re-sync from get_logs on every visit.
  useEffect(() => {
    if (!active) return;
    let cancelled = false;
    let unlisten: UnlistenFn | undefined;

    (async () => {
      try {
        const entries = await api.getLogs();
        if (!cancelled) useStore.getState().setLogs(entries);
      } catch {
        /* ignore */
      }
      try {
        const u = await listen<LogEntry>("frpc-log", (e) => {
          useStore.getState().appendLog(e.payload);
        });
        if (cancelled) u();
        else unlisten = u;
      } catch {
        /* ignore */
      }
    })();

    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, [active]);

  // Auto-scroll only if the terminal was at the bottom (<30px).
  useLayoutEffect(() => {
    const el = terminalRef.current;
    if (el && wasAtBottomRef.current) {
      el.scrollTop = el.scrollHeight;
    }
  }, [logs, active]);

  const handleScroll = () => {
    const el = terminalRef.current;
    if (!el) return;
    wasAtBottomRef.current =
      el.scrollHeight - el.scrollTop - el.clientHeight < 30;
  };

  const handleClear = async () => {
    try {
      await api.clearLogs();
      useStore.getState().resetLogs();
    } catch {
      /* ignore */
    }
  };

  return (
    <div id="page-logs" className={"page" + (active ? " active" : "")}>
      <div className="log-page">
        <div className="page-title-row">
          <h2 className="page-title">运行日志</h2>
          <div className="page-actions">
            <button className="btn-text" onClick={() => void handleClear()}>
              <TrashIcon />
              清空
            </button>
          </div>
        </div>
        <div
          className="log-terminal"
          id="logTerminal"
          ref={terminalRef}
          onScroll={handleScroll}
        >
          {logs.map((l) => (
            <div className="log-line" key={l.index}>
              <span className="log-time">{l.time}</span>
              <span className={"log-text " + getLogClass(l.level, l.text)}>
                {l.text}
              </span>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
