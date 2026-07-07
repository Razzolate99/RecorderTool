import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";
import type { SessionDetail } from "../types/api";
import { formatBytes, formatMatchDate } from "../utils/format";
import BookmarkClipCard from "./BookmarkClipCard";

interface MatchDetailProps {
  sessionPath: string;
  onBack: () => void;
  onChanged: () => void;
}

export default function MatchDetail({ sessionPath, onBack, onChanged }: MatchDetailProps) {
  const [detail, setDetail] = useState<SessionDetail | null>(null);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const loadDetail = useCallback(async () => {
    try {
      setError(null);
      const result = await invoke<SessionDetail>("get_session_detail", { sessionPath });
      setDetail(result);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  }, [sessionPath]);

  useEffect(() => {
    loadDetail();
  }, [loadDetail]);

  async function handleDeleteSession() {
    if (!confirm("Delete this full match recording and all its bookmarks?")) return;
    setBusy(true);
    try {
      await invoke("delete_session", { sessionPath });
      onChanged();
      onBack();
    } catch (err) {
      setError(String(err));
      setBusy(false);
    }
  }

  async function handleOpenFolder() {
    try {
      await invoke("open_recordings_folder");
    } catch (err) {
      setError(String(err));
    }
  }

  if (loading) {
    return <p className="text-sm text-neutral-500">Loading match…</p>;
  }

  if (!detail) {
    return (
      <div>
        <button type="button" onClick={onBack} className="mb-4 text-sm text-neutral-400 hover:text-neutral-200">
          ← Back
        </button>
        <p className="text-sm text-red-300">{error ?? "Match not found"}</p>
      </div>
    );
  }

  const fullMatchSrc = convertFileSrc(detail.path);

  return (
    <div className="flex flex-col gap-6">
      <div className="flex items-center justify-between gap-4">
        <button type="button" onClick={onBack} className="text-sm text-neutral-400 hover:text-neutral-200">
          ← Back to matches
        </button>
        <div className="flex gap-2">
          <button
            type="button"
            disabled={busy}
            onClick={handleOpenFolder}
            className="rounded-md border border-neutral-700 px-3 py-1.5 text-xs text-neutral-300 hover:bg-neutral-800"
          >
            Open folder
          </button>
          <button
            type="button"
            disabled={busy}
            onClick={handleDeleteSession}
            className="rounded-md border border-red-900/60 px-3 py-1.5 text-xs text-red-300 hover:bg-red-950/40"
          >
            Delete match
          </button>
        </div>
      </div>

      <div>
        <h1 className="text-xl font-semibold text-neutral-100">
          Match — {formatMatchDate(detail.startedAtMs)}
        </h1>
        <p className="mt-1 text-sm text-neutral-500">
          {formatBytes(detail.fileSizeBytes)} · {detail.bookmarks.length} bookmark
          {detail.bookmarks.length === 1 ? "" : "s"}
        </p>
      </div>

      <section>
        <h2 className="mb-3 text-sm font-medium text-neutral-300">Full recording</h2>
        <div className="overflow-hidden rounded-xl border border-neutral-800 bg-black">
          <video src={fullMatchSrc} controls className="aspect-video w-full" preload="metadata" />
        </div>
      </section>

      <section>
        <h2 className="mb-3 text-sm font-medium text-neutral-300">Bookmarked clips</h2>
        {detail.bookmarks.length === 0 ? (
          <div className="rounded-xl border border-dashed border-neutral-800 p-8 text-center text-sm text-neutral-500">
            No bookmarks for this match. Press Ctrl+Shift+F10 during a game to save moments.
          </div>
        ) : (
          <div className="grid gap-4 lg:grid-cols-2">
            {detail.bookmarks.map((bookmark) => (
              <BookmarkClipCard
                key={bookmark.id}
                bookmark={bookmark}
                sessionPath={detail.path}
                onChanged={() => {
                  loadDetail();
                  onChanged();
                }}
              />
            ))}
          </div>
        )}
      </section>

      {error && <p className="text-sm text-red-300">{error}</p>}
    </div>
  );
}
