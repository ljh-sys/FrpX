import { invoke } from "@tauri-apps/api/core";
import type {
  ConfigResult,
  HasFrpcResult,
  LogEntry,
  OkResult,
  Settings,
  Status,
  UpdateCapability,
  VersionsResult,
} from "./types";

export const hasFrpc = () => invoke<HasFrpcResult>("has_frpc");
export const getStatus = () => invoke<Status>("get_status");
export const startFrpc = () => invoke<OkResult>("start_frpc");
export const stopFrpc = () => invoke<OkResult>("stop_frpc");
export const getConfig = () => invoke<ConfigResult>("get_config");
export const saveConfig = (content: string) =>
  invoke<OkResult>("save_config", { content });
export const getVersions = () => invoke<VersionsResult>("get_versions");
export const downloadVersion = (tag: string, url: string) =>
  invoke<OkResult>("download_version", { tag, url });
export const uninstallFrpc = () => invoke<OkResult>("uninstall_frpc");
export const getLogs = () => invoke<LogEntry[]>("get_logs");
export const getLogsSince = (since: number) =>
  invoke<LogEntry[]>("get_logs_since", { since });
export const clearLogs = () => invoke<void>("clear_logs");
export const getSettings = () => invoke<Settings>("get_settings");
export const saveSettings = (settings: Settings) =>
  invoke<OkResult>("save_settings", { settings });
export const getAppVersion = () => invoke<string>("get_app_version");
export const getUpdateCapability = () =>
  invoke<UpdateCapability>("get_update_capability");
