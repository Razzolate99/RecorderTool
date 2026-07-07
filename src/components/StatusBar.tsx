import type { MonitorStatus } from "../hooks/useGameEvents";

const STATE_LABEL: Record<MonitorStatus["state"], string> = {
  idle: "Idle — watching for League of Legends",
  detecting: "League of Legends detected — confirming",
  recording: "Recording",
  ended: "Match ended",
};

const STATE_DOT_COLOR: Record<MonitorStatus["state"], string> = {
  idle: "bg-neutral-500",
  detecting: "bg-amber-400",
  recording: "bg-red-500",
  ended: "bg-blue-400",
};

interface StatusBarProps {
  status: MonitorStatus;
  lastEvent: string | null;
  recordingError: string | null;
}

export default function StatusBar({ status, lastEvent, recordingError }: StatusBarProps) {
  return (
    <header className="flex items-center justify-between border-b border-neutral-800 bg-neutral-900/60 px-6 py-3">
      <div className="flex items-center gap-2">
        <span
          className={`h-2.5 w-2.5 rounded-full ${STATE_DOT_COLOR[status.state]} ${
            status.state === "recording" ? "animate-pulse" : ""
          }`}
        />
        <span className="text-sm font-medium text-neutral-200">
          {STATE_LABEL[status.state]}
        </span>
        {status.pid != null && (
          <span className="text-xs text-neutral-500">PID {status.pid}</span>
        )}
      </div>
      {recordingError ? (
        <span className="text-xs font-medium text-red-400">{recordingError}</span>
      ) : (
        lastEvent && <span className="text-xs text-neutral-400">{lastEvent}</span>
      )}
    </header>
  );
}
