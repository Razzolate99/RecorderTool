import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import { useStorageStats } from "../hooks/useStorageStats";
import { formatBytes } from "../utils/format";

export default function StoragePanel() {
  const { stats, loading, refresh } = useStorageStats();
  const [message, setMessage] = useState<string | null>(null);

  const usedBytes = stats.recordingsBytes + stats.clipsBytes;
  const totalBytes = stats.totalBytes || usedBytes + stats.freeBytes;
  const usedPercent = totalBytes > 0 ? Math.round((usedBytes / totalBytes) * 100) : 0;

  async function handleOpenFolder() {
    try {
      await invoke("open_recordings_folder");
    } catch (err) {
      setMessage(String(err));
    }
  }

  async function handleCleanup() {
    try {
      const removed = await invoke<number>("cleanup_orphan_clips");
      setMessage(removed > 0 ? `Removed ${removed} orphan clip(s)` : "No orphan clips found");
      refresh();
    } catch (err) {
      setMessage(String(err));
    }
  }

  return (
    <aside className="flex w-64 shrink-0 flex-col border-l border-neutral-800 bg-neutral-900 p-5">
      <h2 className="mb-4 text-sm font-semibold text-neutral-300">Local Storage</h2>

      {loading ? (
        <p className="text-xs text-neutral-500">Loading…</p>
      ) : (
        <>
          <div className="mb-2 h-2 w-full overflow-hidden rounded-full bg-neutral-800">
            <div
              className="h-full rounded-full bg-indigo-500"
              style={{ width: `${Math.min(usedPercent, 100)}%` }}
            />
          </div>
          <p className="mb-4 text-xs text-neutral-400">
            {formatBytes(stats.freeBytes)} free · {formatBytes(usedBytes)} used by LoL Recorder
          </p>

          <dl className="mb-6 space-y-2 text-xs text-neutral-500">
            <div className="flex justify-between gap-2">
              <dt>Recordings</dt>
              <dd className="text-neutral-300">{formatBytes(stats.recordingsBytes)}</dd>
            </div>
            <div className="flex justify-between gap-2">
              <dt>Clips</dt>
              <dd className="text-neutral-300">{formatBytes(stats.clipsBytes)}</dd>
            </div>
          </dl>
        </>
      )}

      <div className="mt-auto flex flex-col gap-2">
        <button
          type="button"
          onClick={handleOpenFolder}
          className="rounded-md border border-neutral-700 px-3 py-2 text-left text-xs text-neutral-300 hover:bg-neutral-800"
        >
          Open recordings folder
        </button>
        <button
          type="button"
          onClick={handleCleanup}
          className="rounded-md border border-neutral-700 px-3 py-2 text-left text-xs text-neutral-300 hover:bg-neutral-800"
        >
          Clean up orphan clips
        </button>
        {message && <p className="text-xs text-neutral-500">{message}</p>}
      </div>
    </aside>
  );
}
