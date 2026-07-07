import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";

export type GameState = "idle" | "detecting" | "recording" | "ended";

export interface MonitorStatus {
  state: GameState;
  processFound: boolean;
  pid: number | null;
}

export type EncoderKind = "nvenc" | "amf" | "qsv" | "softwareX264";

export interface RecordingSession {
  path: string;
  startedAtMs: number;
}

const INITIAL_STATUS: MonitorStatus = {
  state: "idle",
  processFound: false,
  pid: null,
};

/** Listens for process-monitor and recorder events emitted from the Rust backend. */
export function useGameEvents() {
  const [status, setStatus] = useState<MonitorStatus>(INITIAL_STATUS);
  const [lastEvent, setLastEvent] = useState<string | null>(null);
  const [encoder, setEncoder] = useState<EncoderKind | null>(null);
  const [recordingError, setRecordingError] = useState<string | null>(null);
  const [lastSavedSession, setLastSavedSession] = useState<RecordingSession | null>(null);

  useEffect(() => {
    const unlistenPromises = [
      listen<MonitorStatus>("monitor-status", (event) => {
        setStatus(event.payload);
      }),
      listen("game-started", () => {
        setLastEvent("Match started — recording");
        setRecordingError(null);
      }),
      listen("game-ended", () => {
        setLastEvent("Match ended — opening review");
      }),
      listen<EncoderKind>("encoder-detected", (event) => {
        setEncoder(event.payload);
      }),
      listen<string>("recording-error", (event) => {
        setRecordingError(event.payload);
      }),
      listen<RecordingSession>("recording-saved", (event) => {
        setLastSavedSession(event.payload);
        setLastEvent("Recording saved");
      }),
    ];

    return () => {
      unlistenPromises.forEach((promise) => {
        promise.then((unlisten) => unlisten());
      });
    };
  }, []);

  return { status, lastEvent, encoder, recordingError, lastSavedSession };
}
