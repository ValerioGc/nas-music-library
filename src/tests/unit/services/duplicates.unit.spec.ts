import { describe, expect, it } from 'vitest';
import { duplicateGroups } from '@/services/duplicates';
import { track } from '@tests/helpers/tracks';

const ids = (groups: { id: number }[][]) => groups.map((group) => group.map(({ id }) => id));

describe('duplicateGroups', () => {
  it('finds a copy by title and artist or by the name of the file', () => {
    const groups = duplicateGroups([
      track(1, { title: 'Song', path: '/a/one.mp3' }),
      track(2, { title: ' SONG', path: '/b/two.flac' }),
      track(3, { title: 'Other', path: '/c/Two.wav' }),
      track(4, { title: 'Alone', path: '/c/four.wav' }),
    ]);
    expect(ids(groups)).toEqual([[1, 2, 3]]);
  });

  it('does not join the same title of different or unknown artists', () => {
    const groups = duplicateGroups([
      track(1, { title: 'Intro', artist: 'One' }),
      track(2, { title: 'Intro', artist: 'Two' }),
      track(3, { title: 'Intro', artist: null }),
      track(4, { title: 'Intro', artist: null }),
    ]);
    expect(groups).toEqual([]);
  });

  it('lists the groups by title', () => {
    const groups = duplicateGroups([
      track(1, { title: 'Zeta', path: '/a/z.mp3' }),
      track(2, { title: 'Alfa', path: '/a/.a' }),
      track(3, { title: 'Zeta', path: '/b/z.mp3' }),
      track(4, { title: 'Alfa', path: '/b/.a' }),
    ]);
    expect(ids(groups)).toEqual([
      [2, 4],
      [1, 3],
    ]);
  });
});
