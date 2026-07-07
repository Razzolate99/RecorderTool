# LoL Recorder

A native Windows desktop application for automatically recording League of Legends gameplay, bookmarking key moments in real time, and reviewing clipped highlights after each match.

Built with **Tauri 2** (Rust) and **React** for low overhead, deep OS integration, and a responsive review UI — without the memory cost of Electron.

---

## Highlights

- **Zero-click recording** — detects `League of Legends.exe`, starts/stops capture automatically
- **Hardware-accelerated encoding** — probes NVENC, AMD AMF, and Intel QSV at startup; falls back to software `libx264`
- **Global hotkey bookmarks** — `Ctrl+Shift+F10` saves the last 30 seconds and opens a lightweight note overlay
- **Post-game review** — match gallery, full VOD playback, per-bookmark clip extraction, export, and cleanup
- **Runs quietly in the tray** — minimal footprint while waiting for the next game

---

## How It Works

```mermaid
flowchart LR
  subgraph background [Background]
    Monitor[Process Monitor]
    Recorder[FFmpeg Recorder]
    Hotkeys[Global Hotkeys]
    DB[(SQLite)]
  end

  subgraph postgame [Post-Game]
    Clips[Clip Extractor]
    UI[Review UI]
  end

  LoL[League of Legends.exe] --> Monitor
  Monitor -->|game started| Recorder
  Monitor -->|game ended| Recorder
  Recorder -->|match .mkv| Disk[(LoL Recorder/)]
  Hotkeys -->|bookmark + note| DB
  Monitor -->|auto-open window| UI
  Recorder --> Clips
  DB --> Clips
  Clips -->|30s clips| Disk
  Disk --> UI
  DB --> UI
```

1. The app watches for the League client process with a debounced state machine (avoids false positives from launcher flashes).
2. When a match is confirmed, FFmpeg captures the game window via `gdigrab` at 1080p / 60 FPS.
3. During gameplay, press **Ctrl+Shift+F10** to bookmark a moment. A frameless overlay appears for a quick note, then focus returns to the game.
4. When the match ends, recording stops gracefully, the review window opens, and FFmpeg extracts 30-second clips for each bookmark.
5. Browse matches, watch clips, export to Downloads, or delete old recordings from the storage panel.

---

## Tech Stack

| Layer | Technologies |
|-------|----------------|
| **Shell** | Tauri 2, Rust |
| **Frontend** | React 19, TypeScript, Tailwind CSS 4, Vite |
| **Recording** | FFmpeg (bundled sidecar), `gdigrab` window capture |
| **Encoding** | NVENC · AMF · QSV · libx264 (auto-probed) |
| **Persistence** | SQLite (`rusqlite`, bundled) |
| **OS APIs** | Win32 (`EnumWindows`, `SetForegroundWindow`), `sysinfo`, global shortcuts |
| **Async** | Tokio |

---

## Features

### Automatic game lifecycle
- Polls OS processes for `League of Legends.exe`
- Debounced detection (2 consecutive polls) before recording starts
- Graceful FFmpeg shutdown via stdin `q` + `.mkv` container for crash resilience

### Performant recording
- Targets the game window by PID/title — not the full desktop
- Scales/pads output to 1920×1080 regardless of in-game resolution
- Refuses to start if fewer than 2 GB free on the target drive

### In-game bookmarking
- Global hotkey works while the game has focus
- Always-on-top transparent overlay for note entry (`Enter` to save, `Escape` to cancel)
- Bookmarks stored with timestamp offset into the recording session

### Post-game review
- Recent matches grid + full video library
- Inline `<video>` playback via Tauri asset protocol
- Per-bookmark 30-second clip extraction (`-c copy` with re-encode fallback)
- Export clips to Downloads, delete matches/bookmarks, orphan clip cleanup
- Live storage usage panel (recordings + clips vs. disk free space)

---

## Getting Started

### Prerequisites

- **Windows 10/11**
- [Node.js](https://nodejs.org/) 18+
- [Rust](https://rustup.rs/)
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) — *Desktop development with C++* workload
- [WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) (usually pre-installed)

### Setup

```powershell
git clone https://github.com/YOUR_USERNAME/RecorderTool.git
cd RecorderTool

npm install

# FFmpeg (~140 MB) is not committed — download the bundled sidecar once
.\scripts\fetch-ffmpeg.ps1
```

### Development

```powershell
npm run tauri dev
```

The app starts in the system tray. Use the tray icon → **Show** to open the main window.

### Production build

```powershell
npm run tauri build
```

Output: `src-tauri/target/release/bundle/`

---

## Usage

| Action | How |
|--------|-----|
| Start recording | Launch a League of Legends match — recording begins automatically |
| Bookmark a moment | `Ctrl+Shift+F10` → type a note → `Enter` |
| Cancel a bookmark note | `Escape` in the overlay |
| Review after a game | Window opens automatically when the match ends |
| Open UI manually | Tray icon → **Show** |
| Quit | Tray icon → **Quit** |

**Recordings location:** `%USERPROFILE%\Videos\LoL Recorder\`  
**Clips location:** `%USERPROFILE%\Videos\LoL Recorder\clips\`

---

## Project Structure

```
RecorderTool/
├── src/                          # React frontend
│   ├── components/               # UI (MatchCard, MatchDetail, StoragePanel, …)
│   ├── hooks/                    # Tauri event listeners + session/storage hooks
│   ├── pages/                    # Home, Videos, Settings
│   └── types/                    # Shared TypeScript API types
├── src-tauri/src/
│   ├── api/                      # Tauri commands (list, export, delete, …)
│   ├── db/                       # SQLite bookmark persistence
│   ├── hotkeys/                  # Global shortcut registration
│   ├── overlay/                  # Frameless note-taking window
│   ├── process/                  # LoL.exe monitor + state machine
│   └── recorder/                 # FFmpeg capture, encoding, clips, sessions
├── scripts/fetch-ffmpeg.ps1      # Downloads FFmpeg sidecar binary
└── src-tauri/binaries/           # FFmpeg sidecar (gitignored, ~140 MB)
```

---

## Architecture Notes

**Why Tauri over Electron?**  
Native Rust backend with a lightweight WebView shell — lower RAM usage, direct access to Win32 APIs, and the ability to spawn FFmpeg as a managed sidecar process without shipping a full Chromium runtime.

**Event-driven frontend**  
The Rust backend emits Tauri events (`game-started`, `recording-saved`, `bookmark-saved`, `clips-ready`, …) that the React UI subscribes to. Commands (`invoke`) handle on-demand operations like listing sessions or exporting clips.

**Encoder probing**  
At startup, the app runs short FFmpeg test encodes against each hardware encoder candidate and caches the winner so the first real recording doesn't pay the detection cost.

**Focus handoff**  
The game window HWND is cached when recording starts. After the bookmark overlay closes, `SetForegroundWindow` returns input focus to the game.

---

## Testing

```powershell
cd src-tauri
cargo test
```

Unit tests cover the process-monitor state machine and bookmark clip time-range logic.

---

## Roadmap

- [ ] Customizable hotkey and recording quality settings
- [ ] Match thumbnails / timeline scrubber
- [ ] Cloud sync or shareable clip links
- [ ] macOS support (process detection + capture backend)

---

## License

This project is provided as-is for personal and portfolio use. League of Legends is a trademark of Riot Games, Inc. This application is not affiliated with or endorsed by Riot Games.
