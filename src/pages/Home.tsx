import MatchCard from "../components/MatchCard";
import { useSessions } from "../hooks/useSessions";

interface HomeProps {
  highlightedPath: string | null;
  refreshToken: number;
  onSelectSession: (path: string) => void;
}

export default function Home({ highlightedPath, refreshToken, onSelectSession }: HomeProps) {
  const { sessions, loading, error } = useSessions(refreshToken);
  const recent = sessions.slice(0, 9);

  return (
    <div>
      <h1 className="mb-1 text-xl font-semibold text-neutral-100">Recent Matches</h1>
      <p className="mb-6 text-sm text-neutral-500">
        Your latest recorded matches and bookmarked clips appear here after each game.
      </p>

      {loading && <p className="text-sm text-neutral-500">Loading matches…</p>}
      {error && <p className="mb-4 text-sm text-red-300">{error}</p>}

      {!loading && recent.length === 0 ? (
        <div className="flex flex-col items-center justify-center rounded-lg border border-dashed border-neutral-800 py-16 text-center">
          <p className="text-sm text-neutral-500">
            No recordings yet. Start a League of Legends match and this app will record it
            automatically.
          </p>
        </div>
      ) : (
        <div className="grid grid-cols-[repeat(auto-fill,minmax(220px,1fr))] gap-4">
          {recent.map((session) => (
            <MatchCard
              key={session.path}
              session={session}
              highlighted={session.path === highlightedPath}
              onSelect={onSelectSession}
            />
          ))}
        </div>
      )}
    </div>
  );
}
