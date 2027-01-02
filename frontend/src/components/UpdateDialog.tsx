import { useUpdater } from "../update";
import { useStore } from "../store";

export default function UpdateDialog() {
  const open = useUpdater((s) => s.open);
  const phase = useUpdater((s) => s.phase);
  const version = useUpdater((s) => s.version);
  const notes = useUpdater((s) => s.notes);
  const progress = useUpdater((s) => s.progress);
  const error = useUpdater((s) => s.error);
  const appVersion = useStore((s) => s.appVersion);
  const busy = phase === "downloading" || phase === "installing";

  if (!open) return null;

  return (
    <div className="update-overlay">
      <div className="update-modal" role="dialog" aria-modal="true">
        <div className="update-title">发现新版本</div>
        <div className="update-version">
          {appVersion} <span className="update-arrow">→</span> v{version}
        </div>
        {notes ? <pre className="update-notes">{notes}</pre> : null}
        {busy ? (
          <div className="update-progress">
            <div className="update-progress-bar" style={{ width: progress + "%" }} />
          </div>
        ) : null}
        {phase === "error" ? <div className="update-error">{error}</div> : null}
        <div className="update-actions">
          <button className="btn-text" onClick={() => useUpdater.getState().dismiss()} disabled={busy}>
            稍后
          </button>
          <button className="btn-filled" onClick={() => void useUpdater.getState().install()} disabled={busy}>
            {phase === "downloading" ? "下载中…" : phase === "installing" ? "安装中…" : "立即更新"}
          </button>
        </div>
      </div>
    </div>
  );
}
