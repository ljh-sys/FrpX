import { useEffect } from "react";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import TopBar from "./components/TopBar";
import HomePage from "./pages/HomePage";
import ConfigPage from "./pages/ConfigPage";
import LogsPage from "./pages/LogsPage";
import SettingsPage from "./pages/SettingsPage";
import UpdateDialog from "./components/UpdateDialog";
import SecurityDialog from "./components/SecurityDialog";
import { useStore } from "./store";
import { useUpdater } from "./update";
import * as api from "./api";
import type { Status } from "./types";

export default function App() {
  useEffect(() => {
    const store = useStore.getState();
    void store.checkFrpcInstalled();
    void store.refreshStatus();
    api
      .getAppVersion()
      .then((v) => useStore.getState().setAppVersion(v))
      .catch(() => {});
    void useUpdater.getState().init();

    // Status refresh fallback (legacy polled every 3s).
    const timer = setInterval(() => {
      void useStore.getState().refreshStatus();
    }, 3000);

    // Live status updates pushed by the backend.
    let unlisten: UnlistenFn | undefined;
    let cancelled = false;
    listen<Status>("frpc-status", (e) => {
      const s = useStore.getState();
      if (!s.frpcInstalled) return;
      s.applyStatus(e.payload);
    })
      .then((u) => {
        if (cancelled) u();
        else unlisten = u;
      })
      .catch(() => {});

    return () => {
      clearInterval(timer);
      cancelled = true;
      unlisten?.();
    };
  }, []);

  // All pages stay mounted (like the legacy DOM); only the active one is shown.
  return (
    <>
      <TopBar />
      <main id="content">
        <HomePage />
        <ConfigPage />
        <LogsPage />
        <SettingsPage />
      </main>
      <UpdateDialog />
      <SecurityDialog />
    </>
  );
}
