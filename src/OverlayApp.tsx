import { useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";

function formatOffset(offsetSecs: number): string {
  const totalSeconds = Math.max(0, Math.round(offsetSecs));
  const minutes = Math.floor(totalSeconds / 60);
  const seconds = totalSeconds % 60;
  return `${minutes}:${seconds.toString().padStart(2, "0")}`;
}

/** Rendered in the small always-on-top overlay window opened by the global
 * bookmark hotkey. Lets the user type a quick note, then hands focus back
 * to the game. */
export default function OverlayApp() {
  const [offsetSecs, setOffsetSecs] = useState(0);
  const [note, setNote] = useState("");
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    const unlisten = listen<number>("bookmark-pending", (event) => {
      setOffsetSecs(event.payload);
      setNote("");
      // The overlay window has just been shown/focused; wait a tick so the
      // input actually receives keyboard focus.
      requestAnimationFrame(() => inputRef.current?.focus());
    });

    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  async function submit() {
    try {
      await invoke("submit_bookmark_note", { note });
    } catch (err) {
      console.error("Failed to save bookmark note", err);
    }
  }

  async function cancel() {
    try {
      await invoke("dismiss_overlay_without_saving");
    } catch (err) {
      console.error("Failed to dismiss overlay", err);
    }
  }

  return (
    <div className="flex h-screen w-screen items-center justify-center bg-transparent p-2">
      <div className="w-full rounded-xl border border-neutral-700 bg-neutral-900/95 p-3 shadow-2xl">
        <div className="mb-2 flex items-center gap-2 text-xs font-medium text-indigo-300">
          <span className="h-2 w-2 rounded-full bg-red-500" />
          Bookmarked {formatOffset(offsetSecs)} — last 30s saved
        </div>
        <input
          ref={inputRef}
          autoFocus
          value={note}
          onChange={(event) => setNote(event.currentTarget.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              event.preventDefault();
              submit();
            } else if (event.key === "Escape") {
              event.preventDefault();
              cancel();
            }
          }}
          placeholder="What happened? (e.g. Missed smite)"
          className="w-full rounded-md border border-neutral-700 bg-neutral-950 px-3 py-2 text-sm text-neutral-100 placeholder:text-neutral-500 focus:border-indigo-500 focus:outline-none"
        />
      </div>
    </div>
  );
}
