import MatchCard from "../components/MatchCard";
import { useSessions } from "../hooks/useSessions";

interface VideosProps {
  refreshToken: number;
  onSelectSession: (path: string) => void;
}

export default function Videos({ refreshToken, onSelectSession }: VideosProps) {
  const { sessions, loading, error } = useSessions(refreshToken);

  return (
    <div>
      <h1 className="mb-1 text-xl font-semibold text-neutral-100">Videos</h1>
      <p className="mb-6 text-sm text-neutral-500">
        Full match library — {sessions.length} recording{sessions.length === 1 ? "" : "s"}
      </p>

      {loading && <p className="text-sm text-neutral-500">Loading library…</p>}
      {error && <p className="mb-4 text-sm text-red-300">{error}</p>}

      {!loading && sessions.length === 0 ? (
        <div className="rounded-lg border border-dashed border-neutral-800 py-16 text-center text-sm text-neutral-500">
          Recorded matches will appear here.
        </div>
      ) : (
        <div className="grid grid-cols-[repeat(auto-fill,minmax(220px,1fr))] gap-4">
          {sessions.map((session) => (
            <MatchCard key={session.path} session={session} onSelect={onSelectSession} />
          ))}
        </div>
      )}
    </div>
  );
}
