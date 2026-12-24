import { afterEach, describe, expect, it, vi } from 'vitest';
import * as api from '@/services/libraryApi';
import { refusal, stubBackend } from '@tests/helpers/backend';
import { track } from '@tests/helpers/tracks';

afterEach(() => vi.unstubAllGlobals());

describe('libraryApi', () => {
  it('sends JSON and reads the answer', async () => {
    const backend = stubBackend({ 'POST libraries': { id: 2 }, 'DELETE libraries/1/folders': {} });
    await expect(api.createLibrary('Jazz')).resolves.toEqual({ id: 2 });
    expect(backend.sent('POST libraries')).toEqual([{ name: 'Jazz' }]);
    await api.removeFolder(1, '/disk/A & B');
    expect(backend.calls[1].url.searchParams.get('path')).toBe('/disk/A & B');
  });

  it('gives the code of a refusal', async () => {
    stubBackend({ 'POST libraries': refusal(409, 'name_taken'), 'GET libraries': refusal(500) });
    const refused = await api.createLibrary('Jazz').catch(api.errorCode);
    expect(refused).toBe('name_taken');
    expect(await api.fetchLibraries().catch(api.errorCode)).toBe('internal');
    expect(api.errorCode(new Error('other'))).toBe('internal');
  });

  it('tells a backend that does not answer', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('network')));
    expect(await api.fetchLibraries().catch(api.errorCode)).toBe('connection');
  });

  it('writes and removes a cover', async () => {
    const backend = stubBackend({ 'PUT tracks/cover': {}, 'DELETE tracks/cover': {} });
    const picture = new Blob(['picture']);
    await api.writeCover([1, 2], picture);
    await api.writeCover([1], null);
    expect(backend.calls[0].url.search).toBe('?ids=1,2');
    expect(backend.calls[0].body).toBe(picture);
    expect(backend.calls[1].route).toBe('DELETE tracks/cover');
  });

  it('changes the address of a file with the file', () => {
    expect(api.audioUrl(track(3, { modified: 7 }))).toBe('api/tracks/3/audio?v=7');
    expect(api.coverUrl(track(3))).toBe('api/tracks/3/cover?v=1');
    expect(api.coverUrl(track(3), true)).toBe('api/tracks/3/cover?v=1&size=small');
    expect(api.coverUrl(track(3, { hasCover: false }))).toBeNull();
    expect(api.audioUrl(track(0, { path: '/disk/a b.mp3' }))).toBe(
      'api/file/audio?path=%2Fdisk%2Fa+b.mp3&v=1',
    );
  });
});
