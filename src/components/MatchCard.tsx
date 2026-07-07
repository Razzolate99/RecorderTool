import type { SessionSummary } from "../types/api";
import { formatBytes, formatMatchDate } from "../utils/format";

interface MatchCardProps {
  session: SessionSummary;
  highlighted?: boolean;
  onSelect: (path: string) => void;
}

export default function MatchCard({ session, highlighted, onSelect }: MatchCardProps) {
  return (
    <button
      type="button"
      onClick={() => onSelect(session.path)}
      className={`group flex flex-col overflow-hidden rounded-xl border text-left transition-colors ${
        highlighted
          ? "border-indigo-500/60 bg-indigo-500/10"
          : "border-neutral-800 bg-neutral-900 hover:border-neutral-700 hover:bg-neutral-800/80"
      }`}
    >
      <div className="relative flex aspect-video items-center justify-center bg-neutral-950">
        <div className="flex h-12 w-12 items-center justify-center rounded-full bg-neutral-800 text-neutral-400 transition-colors group-hover:bg-indigo-500/20 group-hover:text-indigo-300">
          <svg viewBox="0 0 24 24" className="h-6 w-6 fill-current" aria-hidden="true">
            <path d="M8 5v14l11-7z" />
          </svg>
        </div>
        {session.bookmarkCount > 0 && (
          <span className="absolute right-2 top-2 rounded-full bg-indigo-500 px-2 py-0.5 text-xs font-medium text-white">
            {session.bookmarkCount} clip{session.bookmarkCount === 1 ? "" : "s"}
          </span>
        )}
      </div>
      <div className="flex flex-col gap-1 p-3">
        <p className="text-sm font-medium text-neutral-100">
          {formatMatchDate(session.startedAtMs)}
        </p>
        <p className="text-xs text-neutral-500">{formatBytes(session.fileSizeBytes)}</p>
      </div>
    </button>
  );
}
