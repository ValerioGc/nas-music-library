export interface Library {
  id: number;
  name: string;
  trackCount: number;
  folders: string[];
}

export interface Track {
  /** Zero for a file played without being in a library. */
  id: number;
  path: string;
  title: string;
  artist: string | null;
  album: string | null;
  albumArtist: string | null;
  year: number | null;
  genre: string | null;
  trackNumber: number | null;
  discNumber: number | null;
  durationMs: number;
  gainDb: number | null;
  hasCover: boolean;
  size: number;
  modified: number;
  /** Added on its own rather than found in a followed folder. */
  manual: boolean;
  missing: boolean;
  addedAt: number;
}

export interface LibraryStatus {
  scanning: boolean;
  done: number;
  total: number;
  revision: number;
  offline: string[];
}

/** Fields to change. An absent one is left as it is and `null` clears it. */
export interface TagChanges {
  title?: string;
  artist?: string | null;
  album?: string | null;
  year?: number | null;
  genre?: string | null;
}

export interface EditOutcome {
  updated: Track[];
  failed: { id: number; error: string }[];
}

export type ImportMode = 'merge' | 'replace';

export type SectionCode = 'tracks' | 'artists' | 'albums' | 'genres';
export type GroupSection = Exclude<SectionCode, 'tracks'>;

export interface TrackGroup {
  /** Empty for the tracks without a value. */
  key: string;
  name: string;
  detail: string | null;
  tracks: Track[];
}

export type SortColumn = 'title' | 'artist' | 'album' | 'year' | 'genre' | 'duration' | 'added';

export interface SortState {
  column: SortColumn;
  direction: 'asc' | 'desc';
}

/** Columns that can be hidden. The title is always shown. */
export type OptionalColumn = Exclude<SortColumn, 'title'>;

export type ViewMode = 'list' | 'grid';

export type CoverSize = 'small' | 'medium' | 'large';

/** Tracks to show, by what is missing in them. `incomplete` stands for any tag or the cover. */
export type TrackFilter =
  'all' | 'incomplete' | 'cover' | 'artist' | 'album' | 'year' | 'genre' | 'file';
