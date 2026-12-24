import { afterEach, describe, expect, it, vi } from 'vitest';
import { fetchVolumeNames, readableFolder } from '@/services/volumes';
import { refusal, stubBackend } from '@tests/helpers/backend';

afterEach(() => vi.unstubAllGlobals());

describe('volumes', () => {
  it('keeps the disks it recognizes and none when they cannot be read', async () => {
    stubBackend({ 'GET volumes': [{ id: 'a', name: 'Disco' }, { id: 1 }, null] });
    expect(await fetchVolumeNames()).toEqual([{ id: 'a', name: 'Disco' }]);
    stubBackend({ 'GET volumes': refusal(500) });
    expect(await fetchVolumeNames()).toEqual([]);
    stubBackend({ 'GET volumes': {} });
    expect(await fetchVolumeNames()).toEqual([]);
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new Error('network')));
    expect(await fetchVolumeNames()).toEqual([]);
  });

  it('names the disk of a path', () => {
    const names = [{ id: 'a', name: 'Disco' }];
    expect(readableFolder('/a/Music/Rock', names)).toEqual({ disk: 'Disco', path: 'Music/Rock' });
    expect(readableFolder('/b/Music', names)).toEqual({ disk: null, path: 'b/Music' });
    expect(readableFolder('/', names)).toEqual({ disk: null, path: '' });
  });
});
