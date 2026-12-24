import type { Track } from '@/types/library';

/** A track with every tag, changed as a test needs. */
export function track(id: number, values: Partial<Track> = {}): Track {
  return {
    id,
    path: `/disk/Music/${id}.mp3`,
    title: `Track ${id}`,
    artist: 'Artist',
    album: 'Album',
    albumArtist: null,
    year: 2000,
    genre: 'Rock',
    trackNumber: null,
    discNumber: null,
    durationMs: 60_000,
    gainDb: null,
    hasCover: true,
    size: 1024,
    modified: 1,
    manual: false,
    missing: false,
    addedAt: 0,
    ...values,
  };
}
