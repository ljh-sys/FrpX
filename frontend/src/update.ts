import { create } from "zustand";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import * as api from "./api";

export type UpdatePhase =
  | "idle"
  | "checking"
  | "available"
  | "downloading"
  | "installing"
  | "uptodate"
  | "unsupported"
  | "error";

let pending: Update | null = null;

interface UpdaterState {
  phase: UpdatePhase;
  supported: boolean;
  kind: string;
  version: string;
  notes: string;
  progress: number;
  error: string;
  open: boolean;
  init: () => Promise<void>;
  check: (manual?: boolean) => Promise<void>;
  install: () => Promise<void>;
  dismiss: () => void;
}

export const useUpdater = create<UpdaterState>((set, get) => ({
  phase: "idle",
  supported: true,
  kind: "",
  version: "",
  notes: "",
  progress: 0,
  error: "",
  open: false,

  async init() {
    const cap = await api
      .getUpdateCapability()
      .catch(() => ({ supported: false, kind: "unknown" }));
    set({ supported: cap.supported, kind: cap.kind });
    if (cap.supported) await get().check(false);
  },

  async check(manual = false) {
    if (!get().supported) {
      set({ phase: "unsupported" });
      return;
    }
    set({ phase: "checking", error: "" });
    try {
      const u = await check();
      if (u) {
        pending = u;
        set({
          phase: "available",
          version: u.version,
          notes: u.body ?? "",
          progress: 0,
          open: true,
        });
      } else {
        pending = null;
        set({ phase: manual ? "uptodate" : "idle", open: false });
      }
    } catch (e) {
      set({ phase: "error", error: String(e), open: manual });
    }
  },

  async install() {
    if (!pending) return;
    set({ phase: "downloading", progress: 0, error: "" });
    try {
      let total = 0;
      let got = 0;
      await pending.downloadAndInstall((ev) => {
        if (ev.event === "Started") {
          total = ev.data.contentLength ?? 0;
        } else if (ev.event === "Progress") {
          got += ev.data.chunkLength;
          set({ progress: total ? Math.min(99, Math.round((got / total) * 100)) : 0 });
        } else if (ev.event === "Finished") {
          set({ phase: "installing", progress: 100 });
        }
      });
      // The installer replaces the app in place; restart into the new version.
      await relaunch();
    } catch (e) {
      set({ phase: "error", error: String(e), open: true });
    }
  },

  dismiss() {
    set({ open: false });
  },
}));
