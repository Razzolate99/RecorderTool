import { useEffect, useState } from "react";
import Sidebar from "./components/Sidebar";
import StatusBar from "./components/StatusBar";
import StoragePanel from "./components/StoragePanel";
import MatchDetail from "./components/MatchDetail";
import Home from "./pages/Home";
import Videos from "./pages/Videos";
import Settings from "./pages/Settings";
import { useGameEvents } from "./hooks/useGameEvents";

export type Page = "home" | "videos" | "settings";

function App() {
  const [page, setPage] = useState<Page>("home");
  const [selectedSessionPath, setSelectedSessionPath] = useState<string | null>(null);
  const [highlightedPath, setHighlightedPath] = useState<string | null>(null);
  const [libraryVersion, setLibraryVersion] = useState(0);
  const { status, lastEvent, encoder, recordingError, lastSavedSession } = useGameEvents();

  useEffect(() => {
    if (!lastSavedSession) return;
    setPage("home");
    setHighlightedPath(lastSavedSession.path);
    setSelectedSessionPath(lastSavedSession.path);
    setLibraryVersion((v) => v + 1);
  }, [lastSavedSession]);

  function handleLibraryChanged() {
    setLibraryVersion((v) => v + 1);
  }

  function handleSelectSession(path: string) {
    setSelectedSessionPath(path);
    setHighlightedPath(null);
  }

  function handleBackFromDetail() {
    setSelectedSessionPath(null);
  }

  return (
    <div className="flex h-screen w-screen bg-neutral-950 text-neutral-100">
      <Sidebar activePage={page} onNavigate={setPage} />
      <div className="flex flex-1 flex-col overflow-hidden">
        <StatusBar status={status} lastEvent={lastEvent} recordingError={recordingError} />
        <div className="flex flex-1 overflow-hidden">
          <main className="flex-1 overflow-y-auto p-6">
            {selectedSessionPath ? (
              <MatchDetail
                sessionPath={selectedSessionPath}
                onBack={handleBackFromDetail}
                onChanged={handleLibraryChanged}
              />
            ) : (
              <>
                {page === "home" && (
                  <Home
                    highlightedPath={highlightedPath}
                    refreshToken={libraryVersion}
                    onSelectSession={handleSelectSession}
                  />
                )}
                {page === "videos" && (
                  <Videos refreshToken={libraryVersion} onSelectSession={handleSelectSession} />
                )}
                {page === "settings" && <Settings encoder={encoder} />}
              </>
            )}
          </main>
          <StoragePanel />
        </div>
      </div>
    </div>
  );
}

export default App;
