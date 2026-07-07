import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { SessionSummary } from "../types/api";

export function useSessions(refreshToken = 0) {
  const [sessions, setSessions] = useState<SessionSummary[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      setError(null);
      const result = await invoke<SessionSummary[]>("list_sessions");
      setSessions(result);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh, refreshToken]);

  useEffect(() => {
    const unlistenPromises = [
      listen("recording-saved", () => refresh()),
      listen("bookmark-saved", () => refresh()),
      listen<string>("clips-ready", () => refresh()),
    ];

    return () => {
      unlistenPromises.forEach((promise) => {
        promise.then((unlisten) => unlisten());
      });
    };
  }, [refresh]);

  return { sessions, loading, error, refresh };
}
