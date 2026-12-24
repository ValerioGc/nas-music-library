import { describe, expect, it } from 'vitest';
import { parsePreferences } from '@/composables/usePreferences';

describe('parsePreferences', () => {
  const defaults = parsePreferences(null);

  it('keeps what is valid', () => {
    const saved = {
      libraryId: 3,
      view: 'grid',
      coverSize: 'large',
      sort: { column: 'year', direction: 'desc' },
      columns: ['genre', 'artist'],
      volume: 0,
    };
    expect(parsePreferences(saved)).toEqual({ ...saved, columns: ['artist', 'genre'] });
  });

  it('replaces what is not', () => {
    const broken = {
      libraryId: 'x',
      view: 'wall',
      coverSize: 'huge',
      sort: { column: 'path', direction: 'up' },
      columns: 'all',
      volume: 7,
    };
    expect(parsePreferences(broken)).toEqual(defaults);
    expect(defaults).toMatchObject({
      libraryId: null,
      view: 'list',
      coverSize: 'medium',
      volume: 0.8,
    });
  });
});
