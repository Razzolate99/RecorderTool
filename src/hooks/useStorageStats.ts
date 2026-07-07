import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { StorageStats } from "../types/api";

const EMPTY_STATS: StorageStats = {
  recordingsBytes: 0,
  clipsBytes: 0,
  freeBytes: 0,
  totalBytes: 0,
  recordingsDir: "",
};

export function useStorageStats() {
  const [stats, setStats] = useState<StorageStats>(EMPTY_STATS);
  const [loading, setLoading] = useState(true);

  const refresh = useCallback(async () => {
    try {
      const result = await invoke<StorageStats>("get_storage_stats");
      setStats(result);
    } catch (err) {
      console.error("Failed to load storage stats", err);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    refresh();

    const unlistenPromises = [
      listen("recording-saved", () => refresh()),
      listen("clips-ready", () => refresh()),
    ];

    return () => {
      unlistenPromises.forEach((promise) => {
        promise.then((unlisten) => unlisten());
      });
    };
  }, [refresh]);

  return { stats, loading, refresh };
}
