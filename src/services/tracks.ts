import { normalized } from '@/services/text';
import type {
  GroupSection,
  SortColumn,
  SortState,
  Track,
  TrackFilter,
  TrackGroup,
} from '@/types/library';

const SEARCHED = ['title', 'artist', 'album', 'genre'] as const;
const DESCRIPTIVE = ['artist', 'album', 'year', 'genre'] as const;

const collator = new Intl.Collator(undefined, { sensitivity: 'base', numeric: true });

export function filterTracks(tracks: Track[], query: string): Track[] {
  const needle = normalized(query);
  return needle
    ? tracks.filter((track) =>
        SEARCHED.some((field) => normalized(track[field] ?? '').includes(needle)),
      )
    : tracks;
}

export const TRACK_FILTERS: TrackFilter[] = ['all', 'incomplete', 'cover', ...DESCRIPTIVE, 'file'];

/** Tells whether a filter keeps a track. */
export function passesFilter(track: Track, filter: TrackFilter): boolean {
  switch (filter) {
    case 'all':
      return true;
    case 'incomplete':
      return !track.hasCover || DESCRIPTIVE.some((field) => track[field] === null);
    case 'cover':
      return !track.hasCover;
    case 'file':
      return track.missing;
    default:
      return track[filter] === null;
  }
}

function valueOf(track: Track, column: SortColumn): string | number | null {
  switch (column) {
    case 'duration':
      return track.durationMs;
    case 'added':
      return track.addedAt;
    default:
      return track[column];
  }
}

function compare(left: string | number, right: string | number): number {
  return typeof left === 'number' && typeof right === 'number'
    ? left - right
    : collator.compare(String(left), String(right));
}

/** Sorts by a column. The tracks without a value come last in both directions. */
export function sortTracks(tracks: Track[], { column, direction }: SortState): Track[] {
  const sign = direction === 'asc' ? 1 : -1;
  return [...tracks].sort((left, right) => {
    const [first, second] = [valueOf(left, column), valueOf(right, column)];
    if (first === null || second === null) {
      return Number(first === null) - Number(second === null) || compare(left.title, right.title);
    }
    return compare(first, second) * sign || compare(left.title, right.title);
  });
}

/** Sorts as on the record, by disc and track number, or by file when they are not known. */
export function sortAlbum(tracks: Track[]): Track[] {
  const place = (value: number | null) => value ?? Number.MAX_SAFE_INTEGER;
  return [...tracks].sort(
    (left, right) =>
      (left.discNumber ?? 1) - (right.discNumber ?? 1) ||
      place(left.trackNumber) - place(right.trackNumber) ||
      compare(left.path, right.path),
  );
}

function groupOf(track: Track, section: GroupSection): { name: string; detail: string | null } {
  switch (section) {
    case 'albums':
      return { name: track.album ?? '', detail: track.albumArtist };
    case 'artists':
      return { name: track.artist ?? '', detail: null };
    case 'genres':
      return { name: track.genre ?? '', detail: null };
  }
}

/** Key of the group of a track. Two albums with the same name are told by their artist. */
export function groupKey(track: Track, section: GroupSection): string {
  const { name, detail } = groupOf(track, section);
  return name ? normalized(`${name}\n${detail ?? ''}`) : '';
}

/** Artist of an album, when its tracks share one. */
function sharedArtist(tracks: Track[]): string | null {
  const artist = tracks[0]?.artist ?? null;
  return tracks.every((track) => track.artist === artist) ? artist : null;
}

/** Groups the tracks, with the ones without a value at the end. */
export function groupTracks(tracks: Track[], section: GroupSection): TrackGroup[] {
  const groups = new Map<string, TrackGroup>();
  for (const track of tracks) {
    const key = groupKey(track, section);
    const group = groups.get(key);
    if (group) {
      group.tracks.push(track);
    } else {
      groups.set(key, { key, ...groupOf(track, section), tracks: [track] });
    }
  }
  if (section === 'albums') {
    groups.forEach((group) => {
      group.detail ??= group.key ? sharedArtist(group.tracks) : null;
    });
  }
  return [...groups.values()].sort(
    (left, right) =>
      Number(left.key === '') - Number(right.key === '') || compare(left.name, right.name),
  );
}

/** Track whose cover stands for a group. */
export function coverOf(tracks: Track[]): Track | null {
  return tracks.find((track) => track.hasCover) ?? tracks[0] ?? null;
}

/** Formats milliseconds as `m:ss`, or `h:mm:ss` past the hour. */
export function formatDuration(durationMs: number): string {
  const total = Math.max(0, Math.floor(durationMs / 1000));
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor(total / 60) % 60;
  const seconds = String(total % 60).padStart(2, '0');
  return hours > 0
    ? `${hours}:${String(minutes).padStart(2, '0')}:${seconds}`
    : `${minutes}:${seconds}`;
}

/** Length of several tracks, in hours and minutes. */
export function formatTotal(tracks: Track[]): string {
  const minutes = Math.round(tracks.reduce((sum, track) => sum + track.durationMs, 0) / 60_000);
  const hours = Math.floor(minutes / 60);
  return hours > 0 ? `${hours} h ${minutes % 60} min` : `${minutes} min`;
}
