import { formatDuration } from '@/services/tracks';
import type { Track } from '@/types/library';

export type TrackListFormat = 'csv' | 'txt';

export interface TrackListLabels {
  title: string;
  artist: string;
  album: string;
  year: string;
  genre: string;
  duration: string;
  path: string;
}

/** Marks a UTF-8 text, or a spreadsheet would read the accented letters wrong. */
const BYTE_ORDER_MARK = '\uFEFF';

/** Quotes a cell, and keeps a spreadsheet from running one that looks like a formula. */
function cell(value: string | number | null): string {
  const text = String(value ?? '');
  const safe = /^[=+\-@\t\r]/.test(text) ? `'${text}` : text;
  return `"${safe.replaceAll('"', '""')}"`;
}

function csv(tracks: Track[], labels: TrackListLabels, location: (path: string) => string) {
  const rows = tracks.map((track) => [
    track.title,
    track.artist,
    track.album,
    track.year,
    track.genre,
    formatDuration(track.durationMs),
    location(track.path),
  ]);
  const { title, artist, album, year, genre, duration, path } = labels;
  const lines = [[title, artist, album, year, genre, duration, path], ...rows];
  return BYTE_ORDER_MARK + lines.map((line) => line.map(cell).join(',')).join('\r\n') + '\r\n';
}

function txt(tracks: Track[]) {
  const lines = tracks.map(
    (track) =>
      `${[track.artist, track.title].filter(Boolean).join(' - ')} (${formatDuration(track.durationMs)})`,
  );
  return lines.join('\n') + '\n';
}

export function trackList(
  format: TrackListFormat,
  tracks: Track[],
  labels: TrackListLabels,
  location: (path: string) => string,
): string {
  return format === 'csv' ? csv(tracks, labels, location) : txt(tracks);
}
