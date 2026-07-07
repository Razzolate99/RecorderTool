import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import type { BookmarkWithClip } from "../types/api";
import { formatOffset } from "../utils/format";

interface BookmarkClipCardProps {
  bookmark: BookmarkWithClip;
  sessionPath: string;
  onChanged: () => void;
}

export default function BookmarkClipCard({
  bookmark,
  sessionPath,
  onChanged,
}: BookmarkClipCardProps) {
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<string | null>(null);

  useEffect(() => {
    if (!bookmark.clipReady) {
      invoke("extract_bookmark_clip", {
        sessionPath,
        bookmarkId: bookmark.id,
      })
        .then(() => onChanged())
        .catch((err) => console.error("Clip extraction failed", err));
    }
  }, [bookmark.clipReady, bookmark.id, onChanged, sessionPath]);

  async function handleExport() {
    setBusy(true);
    setMessage(null);
    try {
      const dest = await invoke<string>("export_bookmark_clip", {
        bookmarkId: bookmark.id,
      });
      setMessage(`Exported to ${dest}`);
    } catch (err) {
      setMessage(String(err));
    } finally {
      setBusy(false);
    }
  }

  async function handleDelete() {
    if (!confirm("Delete this bookmark and its clip?")) return;
    setBusy(true);
    try {
      await invoke("delete_bookmark", { bookmarkId: bookmark.id });
      onChanged();
    } catch (err) {
      setMessage(String(err));
      setBusy(false);
    }
  }

  const videoSrc =
    bookmark.clipReady && bookmark.clipPath
      ? convertFileSrc(bookmark.clipPath)
      : null;

  return (
    <div className="overflow-hidden rounded-xl border border-neutral-800 bg-neutral-900">
      <div className="aspect-video bg-black">
        {videoSrc ? (
          <video
            src={videoSrc}
            controls
            className="h-full w-full"
            preload="metadata"
          />
        ) : (
          <div className="flex h-full items-center justify-center text-sm text-neutral-500">
            Generating clip…
          </div>
        )}
      </div>
      <div className="flex flex-col gap-3 p-4">
        <div className="flex items-start justify-between gap-3">
          <div>
            <p className="text-sm font-medium text-neutral-100">
              {bookmark.note || "Bookmark"}
            </p>
            <p className="text-xs text-neutral-500">
              at {formatOffset(bookmark.offsetSecs)} · last 30s
            </p>
          </div>
          <div className="flex shrink-0 gap-2">
            <button
              type="button"
              disabled={busy || !bookmark.clipReady}
              onClick={handleExport}
              className="rounded-md border border-neutral-700 px-2.5 py-1 text-xs text-neutral-300 hover:bg-neutral-800 disabled:opacity-50"
            >
              Export
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={handleDelete}
              className="rounded-md border border-red-900/60 px-2.5 py-1 text-xs text-red-300 hover:bg-red-950/40 disabled:opacity-50"
            >
              Delete
            </button>
          </div>
        </div>
        {message && <p className="text-xs text-neutral-400">{message}</p>}
      </div>
    </div>
  );
}
