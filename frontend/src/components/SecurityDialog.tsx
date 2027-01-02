import { useEffect, useState } from "react";
import { useStore } from "../store";
import * as api from "../api";
import type { SecurityState } from "../types";

export default function SecurityDialog() {
  const open = useStore((s) => s.blockOpen);
  const [sec, setSec] = useState<SecurityState | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  useEffect(() => {
    if (!open) return;
    setSec(null);
    setError("");
    api
      .getSecurityState()
      .then(setSec)
      .catch(() => setSec({ windows: true, sac: "unknown", excluded: false }));
  }, [open]);

  if (!open) return null;

  const sacOn = sec?.sac === "on";
  const canAutoFix = sec?.windows && !sacOn && !sec?.excluded;

  const fix = async () => {
    setBusy(true);
    setError("");
    const r = await api.addDefenderExclusion().catch((e) => ({ ok: false, error: String(e) }));
    setBusy(false);
    if (r.ok) {
      useStore.getState().closeBlock();
      void useStore.getState().toggleFrpc();
    } else {
      setError(r.error || "添加排除项失败");
    }
  };

  return (
    <div className="update-overlay">
      <div className="update-modal" role="dialog" aria-modal="true">
        <div className="update-title">启动被系统安全机制拦截</div>
        {sacOn ? (
          <pre className="update-notes">
            {`Windows「智能应用控制」(Smart App Control) 正在拦截未签名程序，需手动关闭：\n设置 → 隐私和安全性 → Windows 安全中心 → 应用和浏览器控制 → 智能应用控制 → 关闭。\n关闭后回主页重试。`}
          </pre>
        ) : (
          <pre className="update-notes">
            {`可为 FrpX 数据目录一键添加 Windows Defender 排除项（会弹出管理员授权），随后自动重试启动。\n若已加排除仍被拦截，多为智能应用控制或第三方杀毒，请手动加白名单。`}
          </pre>
        )}
        {sec?.excluded ? (
          <div className="update-version">检测到已存在 Defender 排除项。</div>
        ) : null}
        {error ? <div className="update-error">{error}</div> : null}
        <div className="update-actions">
          <button className="btn-text" onClick={() => useStore.getState().closeBlock()} disabled={busy}>
            关闭
          </button>
          {canAutoFix ? (
            <button className="btn-filled" onClick={() => void fix()} disabled={busy}>
              {busy ? "授权中…" : "添加排除项并重试"}
            </button>
          ) : null}
        </div>
      </div>
    </div>
  );
}
