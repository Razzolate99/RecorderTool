export interface SessionSummary {
  path: string;
  startedAtMs: number;
  fileSizeBytes: number;
  bookmarkCount: number;
}

export interface BookmarkWithClip {
  id: number;
  sessionPath: string;
  offsetSecs: number;
  note: string;
  createdAtMs: number;
  clipPath: string | null;
  clipReady: boolean;
}

export interface SessionDetail {
  path: string;
  startedAtMs: number;
  fileSizeBytes: number;
  bookmarks: BookmarkWithClip[];
}

export interface StorageStats {
  recordingsBytes: number;
  clipsBytes: number;
  freeBytes: number;
  totalBytes: number;
  recordingsDir: string;
}

export interface Bookmark {
  id: number;
  sessionPath: string;
  offsetSecs: number;
  note: string;
  createdAtMs: number;
}
