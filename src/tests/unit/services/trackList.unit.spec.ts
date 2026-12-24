import { describe, expect, it } from 'vitest';
import { it as messages } from '@/i18n/locales/it';
import { trackList } from '@/services/trackList';
import { track } from '@tests/helpers/tracks';

const location = (path: string) => path.replace('/disk', 'Disco');

describe('trackList', () => {
  it('writes a CSV that a spreadsheet reads without running it', () => {
    const tracks = [track(1, { title: '=1+1', artist: 'A "quoted", name', year: null })];
    const [heading, row, end] = trackList('csv', tracks, messages.columns, location).split('\r\n');
    expect(heading).toBe('\uFEFF"Titolo","Artista","Album","Anno","Genere","Durata","Posizione"');
    expect(row).toBe(`"'=1+1","A ""quoted"", name","Album","","Rock","1:00","Disco/Music/1.mp3"`);
    expect(end).toBe('');
  });

  it('writes a line of text for each track', () => {
    const tracks = [track(1), track(2, { artist: null })];
    expect(trackList('txt', tracks, messages.columns, location)).toBe(
      'Artist - Track 1 (1:00)\nTrack 2 (1:00)\n',
    );
  });
});
