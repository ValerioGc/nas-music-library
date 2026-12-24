import { describe, expect, it } from 'vitest';
import {
  coverOf,
  filterTracks,
  formatDuration,
  formatTotal,
  groupKey,
  groupTracks,
  passesFilter,
  TRACK_FILTERS,
  sortAlbum,
  sortTracks,
} from '@/services/tracks';
import type { Track } from '@/types/library';
import { track } from '@tests/helpers/tracks';

const ids = (tracks: { id: number }[]) => tracks.map(({ id }) => id);

describe('filterTracks', () => {
  const tracks = [
    track(1, { title: 'Prima  Luce' }),
    track(2, { artist: 'Aurora' }),
    track(3, { genre: null }),
  ];

  it('looks in the tags whatever the case and the spaces', () => {
    expect(ids(filterTracks(tracks, ' prima luce '))).toEqual([1]);
    expect(ids(filterTracks(tracks, 'AURORA'))).toEqual([2]);
    expect(ids(filterTracks(tracks, 'rock'))).toEqual([1, 2]);
  });

  it('keeps every track without a query', () => {
    expect(filterTracks(tracks, '  ')).toBe(tracks);
  });
});

describe('passesFilter', () => {
  const kept = (values: Partial<Track>) =>
    TRACK_FILTERS.filter((filter) => passesFilter(track(1, values), filter));

  it('tells what is missing', () => {
    expect(kept({})).toEqual(['all']);
    expect(kept({ year: null })).toEqual(['all', 'incomplete', 'year']);
    expect(kept({ hasCover: false })).toEqual(['all', 'incomplete', 'cover']);
    expect(kept({ missing: true })).toEqual(['all', 'file']);
  });
});

describe('sortTracks', () => {
  it('orders the numbers in a title and leaves the empty values last', () => {
    const tracks = [
      track(1, { title: 'Song 10', year: null }),
      track(2, { title: 'song 2', year: 1990 }),
      track(3, { title: 'Song 1', year: 2010 }),
      track(4, { title: 'A', year: null }),
    ];
    expect(ids(sortTracks(tracks, { column: 'title', direction: 'asc' }))).toEqual([4, 3, 2, 1]);
    expect(ids(sortTracks(tracks, { column: 'year', direction: 'asc' }))).toEqual([2, 3, 4, 1]);
    expect(ids(sortTracks(tracks, { column: 'year', direction: 'desc' }))).toEqual([3, 2, 4, 1]);
  });

  it('orders by length and by date', () => {
    const tracks = [
      track(1, { durationMs: 5, addedAt: 1 }),
      track(2, { durationMs: 1, addedAt: 9 }),
    ];
    expect(ids(sortTracks(tracks, { column: 'duration', direction: 'asc' }))).toEqual([2, 1]);
    expect(ids(sortTracks(tracks, { column: 'added', direction: 'desc' }))).toEqual([2, 1]);
  });
});

describe('sortAlbum', () => {
  it('follows the discs, then the numbers, then the files', () => {
    const tracks = [
      track(1, { path: '/b.mp3' }),
      track(2, { discNumber: 2, trackNumber: 1 }),
      track(3, { trackNumber: 2 }),
      track(4, { trackNumber: 1 }),
      track(5, { path: '/a.mp3' }),
    ];
    expect(ids(sortAlbum(tracks))).toEqual([4, 3, 5, 1, 2]);
  });
});

describe('groupTracks', () => {
  it('joins the names written differently and leaves the unknown last', () => {
    const groups = groupTracks(
      [track(1, { artist: null }), track(2, { artist: 'Zed' }), track(3, { artist: 'zed ' })],
      'artists',
    );
    expect(groups.map(({ name, tracks }) => [name, tracks.length])).toEqual([
      ['Zed', 2],
      ['', 1],
    ]);
  });

  it('tells two albums with the same name by their artist', () => {
    const groups = groupTracks(
      [
        track(1, { album: 'Live', albumArtist: 'One' }),
        track(2, { album: 'Live', albumArtist: 'Two' }),
      ],
      'albums',
    );
    expect(groups.map(({ detail }) => detail)).toEqual(['One', 'Two']);
  });

  it('names the artist of an album only when its tracks share one', () => {
    const [mixed, single] = groupTracks(
      [
        track(1, { album: 'Mixed', artist: 'One' }),
        track(2, { album: 'Mixed', artist: 'Two' }),
        track(3, { album: 'Single', artist: 'One' }),
      ],
      'albums',
    );
    expect(mixed.detail).toBeNull();
    expect(single.detail).toBe('One');
  });

  it('gives a track the key of its group', () => {
    const [group] = groupTracks([track(1)], 'genres');
    expect(groupKey(track(1), 'genres')).toBe(group.key);
    expect(groupKey(track(1, { genre: null }), 'genres')).toBe('');
  });
});

describe('coverOf', () => {
  it('prefers a track with a cover', () => {
    const bare = track(1, { hasCover: false });
    expect(coverOf([bare, track(2)])?.id).toBe(2);
    expect(coverOf([bare])).toBe(bare);
    expect(coverOf([])).toBeNull();
  });
});

describe('durations', () => {
  it('writes the hours only when there are some', () => {
    expect(formatDuration(65_900)).toBe('1:05');
    expect(formatDuration(3_725_000)).toBe('1:02:05');
    expect(formatDuration(-1)).toBe('0:00');
    expect(formatTotal([track(1), track(2)])).toBe('2 min');
    expect(formatTotal([track(1, { durationMs: 7_500_000 })])).toBe('2 h 5 min');
  });
});
