import { useCallback, useEffect, useRef, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import * as api from "../api";
import { RefreshIcon } from "../components/icons";
import { useStore } from "../store";
import type { VersionItem } from "../types";

export default function VersionsPage() {
  const active = useStore((s) => s.activePage === "versions");
  const reloadNonce = useStore((s) => s.versionsReloadNonce);

  const query = useQuery({
    queryKey: ["versions"],
    queryFn: api.getVersions,
    enabled: false,
    staleTime: Infinity,
    gcTime: Infinity,
  });
  const { data, isError, refetch } = query;

  // Legacy shows 加载中… while a (re)load is in flight.
  const [loading, setLoading] = useState(false);
  const [downloading, setDownloading] = useState<Set<string>>(new Set());
  const [labels, setLabels] = useState<Record<string, string>>({});

  const loadVersions = useCallback(() => {
    setLoading(true);
    // A reload wipes transient button labels (legacy re-renders the list).
    setLabels({});
    refetch().finally(() => setLoading(false));
  }, [refetch]);

  // Load on first visit (or when the list has no items), and force a reload
  // when requested (FAB click while frpc is missing).
  const prevNonce = useRef(reloadNonce);
  useEffect(() => {
    if (!active) {
      prevNonce.current = reloadNonce;
      return;
    }
    const forced = reloadNonce !== prevNonce.current;
    prevNonce.current = reloadNonce;
    const hasItems =
      !isError &&
      !!data &&
      !data.error &&
      (data.versions?.length ?? 0) > 0;
    if (forced || !hasItems) loadVersions();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [active, reloadNonce]);

  const removeDownloading = (tag: string) =>
    setDownloading((prev) => {
      const next = new Set(prev);
      next.delete(tag);
      return next;
    });

  const handleDownload = async (v: VersionItem) => {
    setDownloading((prev) => new Set(prev).add(v.tag));
    // Starting a download clears transient labels on all other buttons.
    setLabels({ [v.tag]: "下载中…" });
    try {
      const result = await api.downloadVersion(v.tag, v.url);
      if (result.ok) {
        setLabels((prev) => ({ ...prev, [v.tag]: "完成 ✓" }));
        void useStore.getState().checkFrpcInstalled();
        removeDownloading(v.tag);
        setTimeout(() => {
          loadVersions();
          void useStore.getState().refreshStatus();
        }, 1200);
      } else {
        removeDownloading(v.tag);
        setLabels((prev) => ({ ...prev, [v.tag]: "下载失败" }));
        setTimeout(() => loadVersions(), 3000);
      }
    } catch {
      removeDownloading(v.tag);
      setLabels((prev) => ({ ...prev, [v.tag]: "网络错误" }));
      setTimeout(() => loadVersions(), 3000);
    }
  };

  const anyDownloading = downloading.size > 0;

  let listContent;
  if (loading) {
    listContent = <div className="loading">加载中…</div>;
  } else if (isError) {
    listContent = <div className="error-text">网络错误，请检查网络连接</div>;
  } else if (!data) {
    listContent = <div className="loading">加载中…</div>;
  } else if (data.error) {
    listContent = <div className="error-text">获取失败，请检查网络连接</div>;
  } else if (!data.versions || data.versions.length === 0) {
    listContent = <div className="loading">无可用版本</div>;
  } else {
    const current = data.current;
    listContent = data.versions.map((v) => {
      const isInstalled = v.tag === current;
      const dateStr = v.date?.match(/^(\d{4}-\d{2}-\d{2})/)?.[1] ?? "";
      return (
        <div className="version-item" key={v.tag}>
          <div className="version-item-main">
            <div className="version-item-line1">
              <span className="version-tag">{v.tag}</span>
            </div>
            {dateStr ? <span className="version-date">{dateStr}</span> : null}
          </div>
          <div className="version-item-action">
            {isInstalled ? (
              <button className="btn-text-sm btn-active" disabled>
                使用中
              </button>
            ) : (
              <button
                className="btn-text-sm"
                disabled={anyDownloading}
                onClick={() => void handleDownload(v)}
              >
                {labels[v.tag] ?? (downloading.has(v.tag) ? "下载中…" : "获取")}
              </button>
            )}
          </div>
        </div>
      );
    });
  }

  return (
    <div id="page-versions" className={"page" + (active ? " active" : "")}>
      <div className="content-scroll">
        <div className="page-title-row">
          <h2 className="page-title">frpc 版本</h2>
          <div className="page-actions">
            <button className="btn-text" onClick={() => loadVersions()}>
              <RefreshIcon />
              刷新
            </button>
          </div>
        </div>
        <div className="version-cards" id="versionList">
          {listContent}
        </div>
      </div>
    </div>
  );
}
