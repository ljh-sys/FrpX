import { useStore } from "../store";
import { DownloadIcon, PlayIcon, StopIcon } from "../components/icons";

export default function HomePage() {
  const active = useStore((s) => s.activePage === "home");
  const home = useStore((s) => s.home);
  const toggleFrpc = useStore((s) => s.toggleFrpc);

  const chipClass =
    "status-chip" +
    (home.chipState === "running"
      ? " running"
      : home.chipState === "error"
        ? " error"
        : "");

  return (
    <div id="page-home" className={"page" + (active ? " active" : "")}>
      <div className="home-center">
        <div className={chipClass} id="statusChip">
          <span className="status-dot"></span>
          <span id="statusChipText">{home.chipText}</span>
        </div>
        <button
          id="btnToggle"
          className={"fab" + (home.fabRunning ? " running" : "")}
          onClick={() => void toggleFrpc()}
        >
          <span
            className={"fab-icon" + (home.fabIcon === "play" ? " active" : "")}
            id="fabPlay"
          >
            <PlayIcon />
          </span>
          <span
            className={"fab-icon" + (home.fabIcon === "stop" ? " active" : "")}
            id="fabStop"
          >
            <StopIcon />
          </span>
          <span
            className={
              "fab-icon" + (home.fabIcon === "download" ? " active" : "")
            }
            id="fabDownload"
          >
            <DownloadIcon />
          </span>
        </button>
        <div className="home-hint" id="homeHint">
          {home.hint}
        </div>
      </div>
    </div>
  );
}
