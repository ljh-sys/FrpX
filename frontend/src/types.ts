export type CloseBehavior = "exit" | "tray";

export interface Settings {
  close_behavior: CloseBehavior;
  autostart: boolean;
  auto_start_frpc: boolean;
}

export interface Status {
  running: boolean;
  frpc_version?: string;
  config?: { server: string };
}

export interface OkResult {
  ok: boolean;
  error?: string;
}

export interface ConfigResult {
  content: string;
}

export interface HasFrpcResult {
  exists: boolean;
}

export interface LogEntry {
  index: number;
  time: string;
  level: string;
  text: string;
}

export type PageId = "home" | "config" | "logs" | "settings";

export interface UpdateCapability {
  supported: boolean;
  kind: string;
}

export interface SecurityState {
  windows: boolean;
  sac: string;
  excluded: boolean;
}
