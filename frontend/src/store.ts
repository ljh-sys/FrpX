import { create } from "zustand";
import * as api from "./api";
import type { LogEntry, PageId, Settings, Status } from "./types";
import { extractValue } from "./utils";

export type ChipState = "stopped" | "running" | "error";
export type FabIcon = "play" | "stop" | "download";

export interface HomeUi {
  chipState: ChipState;
  chipText: string;
  fabIcon: FabIcon;
  fabRunning: boolean;
  hint: string;
}

interface AppState {
  activePage: PageId;
  frpcInstalled: boolean;
  status: Status | null;
  settings: Settings;
  appVersion: string;
  logs: LogEntry[];
  logLastIndex: number;
  /** Bumped to force a versions reload (e.g. FAB click when frpc missing). */
  versionsReloadNonce: number;
  home: HomeUi;

  setPage: (page: PageId) => void;
  setSettings: (settings: Settings) => void;
  setAppVersion: (version: string) => void;
  setLogs: (logs: LogEntry[]) => void;
  appendLog: (entry: LogEntry) => void;
  resetLogs: () => void;
  requestVersionsReload: () => void;
  setHomeHint: (hint: string) => void;
  updateHomeGuided: (hint: string) => void;
  updateHomeStatus: (running: boolean, error?: string) => void;
  applyStatus: (status: Status) => void;
  checkFrpcInstalled: () => Promise<void>;
  refreshStatus: () => Promise<void>;
  toggleFrpc: () => Promise<void>;
  loadSettings: () => Promise<void>;
  saveSetting: (patch: Partial<Settings>) => Promise<void>;
}

const MAX_LOG_LINES = 500;

export const useStore = create<AppState>((set, get) => ({
  activePage: "home",
  frpcInstalled: true,
  status: null,
  settings: { close_behavior: "exit", autostart: false, auto_start_frpc: false },
  appVersion: "v2.0.0",
  logs: [],
  logLastIndex: 0,
  versionsReloadNonce: 0,
  home: {
    chipState: "stopped",
    chipText: "未启动",
    fabIcon: "play",
    fabRunning: false,
    hint: "点击按钮启动 frpc",
  },

  setPage: (page) => set({ activePage: page }),
  setSettings: (settings) => set({ settings }),
  setAppVersion: (version) => set({ appVersion: version }),

  setLogs: (logs) =>
    set({
      logs: logs.slice(-MAX_LOG_LINES),
      logLastIndex: logs.length > 0 ? logs[logs.length - 1].index : 0,
    }),

  appendLog: (entry) =>
    set((s) => {
      if (entry.index <= s.logLastIndex) return s;
      return {
        logs: [...s.logs, entry].slice(-MAX_LOG_LINES),
        logLastIndex: entry.index,
      };
    }),

  resetLogs: () => set({ logs: [], logLastIndex: 0 }),

  requestVersionsReload: () =>
    set((s) => ({ versionsReloadNonce: s.versionsReloadNonce + 1 })),

  setHomeHint: (hint) => set((s) => ({ home: { ...s.home, hint } })),

  updateHomeGuided: (hint) =>
    set({
      home: {
        chipState: "stopped",
        chipText: "未安装",
        fabIcon: "download",
        fabRunning: false,
        hint,
      },
    }),

  updateHomeStatus: (running, error) => {
    if (error) {
      set({
        home: {
          chipState: "error",
          chipText: "启动失败",
          fabIcon: "play",
          fabRunning: false,
          hint: error,
        },
      });
      return;
    }
    if (running) {
      // hint will be set by refreshStatus when server info is available
      set((s) => ({
        home: {
          ...s.home,
          chipState: "running",
          chipText: "运行中",
          fabIcon: "stop",
          fabRunning: true,
        },
      }));
    } else {
      set((s) => ({
        home: {
          ...s.home,
          chipState: "stopped",
          chipText: "已停止",
          fabIcon: "play",
          fabRunning: false,
          hint: "点击按钮启动 frpc",
        },
      }));
    }
  },

  applyStatus: (status) => {
    set({ status });
    get().updateHomeStatus(status.running);
    if (status.running && status.config) {
      get().setHomeHint(status.config.server);
    }
  },

  checkFrpcInstalled: async () => {
    try {
      const data = await api.hasFrpc();
      set({ frpcInstalled: data.exists });
      if (!data.exists) {
        get().updateHomeGuided("点击下载 frpc");
      }
    } catch {
      /* App not ready yet */
    }
  },

  refreshStatus: async () => {
    try {
      const hData = await api.hasFrpc();
      set({ frpcInstalled: hData.exists });
      if (!hData.exists) {
        get().updateHomeGuided("点击下载 frpc");
        return;
      }
      const status = await api.getStatus();
      get().applyStatus(status);
    } catch {
      /* App not ready yet */
    }
  },

  toggleFrpc: async () => {
    if (!get().frpcInstalled) {
      set({ activePage: "versions" });
      get().requestVersionsReload();
      return;
    }

    const running = get().home.fabRunning;

    if (running) {
      get().setHomeHint("");
      const data = await api.stopFrpc();
      if (data.ok) get().updateHomeStatus(false);
      else get().updateHomeStatus(true, data.error || "停止失败");
    } else {
      try {
        const cfg = await api.getConfig();
        const server = extractValue(cfg.content, "serverAddr");
        const port = extractValue(cfg.content, "serverPort");
        if (server) {
          get().setHomeHint(server + ":" + (port || "7000"));
        }
      } catch {
        /* ignore */
      }
      const data = await api.startFrpc();
      if (data.ok) get().updateHomeStatus(true);
      else get().updateHomeStatus(false, data.error || "启动失败");
    }
  },

  loadSettings: async () => {
    try {
      const data = await api.getSettings();
      set({
        settings: {
          close_behavior: data.close_behavior || "exit",
          autostart: data.autostart || false,
          auto_start_frpc: data.auto_start_frpc || false,
        },
      });
    } catch {
      /* ignore */
    }
  },

  saveSetting: async (patch) => {
    const next = { ...get().settings, ...patch };
    set({ settings: next });
    try {
      await api.saveSettings(next);
    } catch {
      /* ignore */
    }
  },
}));
