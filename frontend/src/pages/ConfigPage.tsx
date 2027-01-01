import { useCallback, useEffect, useRef, useState } from "react";
import * as api from "../api";
import { CheckIcon, RefreshIcon, SaveIcon } from "../components/icons";
import TomlEditor, { type TomlEditorHandle } from "../editor/TomlEditor";
import { useStore } from "../store";
import { validateTOML } from "../utils";

type SaveState =
  | { kind: "idle" }
  | { kind: "saved" }
  | { kind: "error"; message: string };

export default function ConfigPage() {
  const active = useStore((s) => s.activePage === "config");
  const editorRef = useRef<TomlEditorHandle>(null);
  const loadedOnce = useRef(false);
  const [saveState, setSaveState] = useState<SaveState>({ kind: "idle" });
  const resetTimer = useRef<number | undefined>(undefined);

  const loadConfig = useCallback(async () => {
    try {
      const data = await api.getConfig();
      if (data.content !== undefined) {
        editorRef.current?.setValue(data.content);
      }
    } catch (e) {
      console.error("Failed to load config:", e);
    }
  }, []);

  // Legacy initializes the editor on first visit to the config page.
  useEffect(() => {
    if (active && !loadedOnce.current) {
      loadedOnce.current = true;
      void loadConfig();
    }
  }, [active, loadConfig]);

  useEffect(() => () => window.clearTimeout(resetTimer.current), []);

  const flashSaveState = (state: SaveState, ms: number) => {
    window.clearTimeout(resetTimer.current);
    setSaveState(state);
    resetTimer.current = window.setTimeout(() => setSaveState({ kind: "idle" }), ms);
  };

  const handleSave = async () => {
    const content = editorRef.current?.getValue() ?? "";
    const errors = validateTOML(content);
    if (errors.length > 0) {
      flashSaveState({ kind: "error", message: errors[0] }, 2000);
      return;
    }
    try {
      const data = await api.saveConfig(content);
      if (data.ok) {
        flashSaveState({ kind: "saved" }, 1500);
      }
    } catch (e) {
      console.error("Failed to save config:", e);
    }
  };

  return (
    <div id="page-config" className={"page" + (active ? " active" : "")}>
      <div className="content-scroll">
        <div className="page-title-row">
          <h2 className="page-title">frpc.toml</h2>
          <div className="page-actions">
            <button className="btn-text" onClick={() => void loadConfig()}>
              <RefreshIcon />
              重新加载
            </button>
            <button
              className={"btn-filled" + (saveState.kind === "saved" ? " saved" : "")}
              style={
                saveState.kind === "error"
                  ? { background: "#EA4335" }
                  : undefined
              }
              onClick={() => void handleSave()}
            >
              {saveState.kind === "error" ? (
                "✗ " + saveState.message
              ) : saveState.kind === "saved" ? (
                <>
                  <CheckIcon /> 已保存
                </>
              ) : (
                <>
                  <SaveIcon /> 保存
                </>
              )}
            </button>
          </div>
        </div>
        <TomlEditor ref={editorRef} />
      </div>
    </div>
  );
}
