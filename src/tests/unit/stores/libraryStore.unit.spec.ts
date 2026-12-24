import { createPinia, setActivePinia } from 'pinia';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { useLibraryStore } from '@/stores/libraryStore';
import { libraryOf, oneLibrary, refusal, status, stubBackend } from '@tests/helpers/backend';
import { track } from '@tests/helpers/tracks';

beforeEach(() => {
  vi.useFakeTimers();
  setActivePinia(createPinia());
});
afterEach(() => {
  useLibraryStore().$dispose();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

describe('opening', () => {
  it('opens the preferred library, or the first one', async () => {
    const backend = stubBackend({
      ...oneLibrary([track(1)]),
      'GET libraries': [libraryOf(1), libraryOf(2)],
      'GET libraries/2/status': status(),
      'GET libraries/2/tracks': [],
    });
    const library = useLibraryStore();
    await library.start(2);
    expect(library.library?.id).toBe(2);
    await library.start(9);
    expect(library.library?.id).toBe(1);
    expect(library.tracks).toHaveLength(1);
    expect(library.location('/disk/Music/1.mp3')).toBe('Disco/Music/1.mp3');
    expect(backend.calls.length).toBeGreaterThan(0);
  });

  it('tells why the libraries cannot be read', async () => {
    stubBackend({ 'GET libraries': refusal(500, 'internal') });
    const library = useLibraryStore();
    await library.start(null);
    expect([library.error, library.loading, library.libraryId]).toEqual(['internal', false, null]);
  });
});

describe('following the backend', () => {
  it('reads the tracks again only when they change', async () => {
    const backend = stubBackend(oneLibrary([track(1)]));
    const library = useLibraryStore();
    await library.start(null);
    const reads = () => backend.sent('GET libraries/1/tracks').length;
    await vi.advanceTimersByTimeAsync(5000);
    expect(reads()).toBe(1);

    backend.routes['GET libraries/1/status'] = status({
      revision: 2,
      scanning: true,
      done: 1,
    });
    backend.routes['GET libraries/1/tracks'] = [track(1), track(2)];
    await vi.advanceTimersByTimeAsync(5000);
    expect(library.tracks).toHaveLength(2);
    expect(library.status.scanning).toBe(true);
    const asked = backend.calls.length;
    await vi.advanceTimersByTimeAsync(1000);
    expect(backend.calls.length).toBe(asked + 1);
  });

  it('asks for the tracks more and more rarely while a scan adds them', async () => {
    const backend = stubBackend(oneLibrary([]));
    const library = useLibraryStore();
    await library.start(null);
    const reads = () => backend.sent('GET libraries/1/tracks').length;
    let done = 0;
    let scanning = true;
    backend.routes['GET libraries/1/status'] = () => status({ revision: done, scanning, done });
    backend.routes['GET libraries/1/tracks'] = () =>
      Array.from({ length: done }, (_, index) => track(index + 1));
    await vi.advanceTimersByTimeAsync(5000);
    for (done = 10; done < 200; done += 10) {
      await vi.advanceTimersByTimeAsync(1000);
    }
    expect(library.tracks.length).toBeGreaterThan(100);
    expect(reads()).toBeLessThan(12);

    scanning = false;
    await vi.advanceTimersByTimeAsync(1000);
    expect(library.tracks).toHaveLength(200);
  });

  it('shows a change made during a scan at once', async () => {
    const backend = stubBackend({
      ...oneLibrary([track(1), track(2)]),
      'DELETE libraries/1/tracks': null,
    });
    const library = useLibraryStore();
    await library.start(null);
    backend.routes['GET libraries/1/status'] = status({ revision: 2, scanning: true });
    backend.routes['GET libraries/1/tracks'] = [track(1)];
    await library.removeTracks([2]);
    expect(library.tracks).toHaveLength(1);
  });

  it('shows a failure until the backend answers again', async () => {
    const backend = stubBackend(oneLibrary([track(1)]));
    const library = useLibraryStore();
    await library.start(null);
    backend.routes['GET libraries/1/status'] = refusal(500);
    await vi.advanceTimersByTimeAsync(5000);
    expect(library.error).toBe('internal');
    expect(library.tracks).toHaveLength(1);
    backend.routes['GET libraries/1/status'] = status();
    await vi.advanceTimersByTimeAsync(5000);
    expect(library.error).toBeNull();
  });

  it('asks nothing while the page is hidden', async () => {
    const backend = stubBackend(oneLibrary([]));
    const library = useLibraryStore();
    await library.start(null);
    const hidden = vi.spyOn(document, 'hidden', 'get').mockReturnValue(true);
    const asked = backend.calls.length;
    await vi.advanceTimersByTimeAsync(10_000);
    expect(backend.calls.length).toBe(asked);
    hidden.mockRestore();
  });

  it('drops a late answer about another library', async () => {
    const backend = stubBackend({
      ...oneLibrary([track(1)]),
      'GET libraries': [libraryOf(1), libraryOf(2)],
      'GET libraries/2/status': status(),
      'GET libraries/2/tracks': [track(5)],
    });
    const library = useLibraryStore();
    const first = library.start(1);
    await vi.waitFor(() => expect(library.libraryId).toBe(1));
    await Promise.all([first, library.open(2)]);
    expect(library.tracks.map(({ id }) => id)).toEqual([5]);
    expect(backend.calls.length).toBeGreaterThan(3);
  });
});

describe('changes', () => {
  it('sends each change and reads the library again', async () => {
    const backend = stubBackend({
      ...oneLibrary([track(1)]),
      'PUT libraries/1': libraryOf(1),
      'POST libraries/1/folders': libraryOf(1),
      'DELETE libraries/1/folders': libraryOf(1),
      'POST libraries/1/files': null,
      'DELETE libraries/1/tracks': null,
      'POST libraries/1/scan': null,
      'POST libraries/1/import': libraryOf(1),
    });
    const library = useLibraryStore();
    await library.scan();
    expect(backend.calls).toHaveLength(0);
    await library.start(null);
    await library.rename('New');
    await library.addFolder('/disk/A');
    await library.removeFolder('/disk/A');
    await library.addFiles(['/disk/a.mp3']);
    await library.removeTracks([1]);
    await library.scan();
    await library.importFrom('{"app":"x"}', 'merge');
    const changes = backend.calls.filter(({ route }) => !route.startsWith('GET'));
    expect(changes.map(({ route, body }) => [route, body])).toEqual([
      ['PUT libraries/1', { name: 'New' }],
      ['POST libraries/1/folders', { path: '/disk/A' }],
      ['DELETE libraries/1/folders', {}],
      ['POST libraries/1/files', { paths: ['/disk/a.mp3'] }],
      ['DELETE libraries/1/tracks', { ids: [1] }],
      ['POST libraries/1/scan', {}],
      ['POST libraries/1/import', { app: 'x' }],
    ]);
  });

  it('opens a library it creates and another one after it is deleted', async () => {
    const backend = stubBackend({
      ...oneLibrary([]),
      'POST libraries': libraryOf(2),
      'GET libraries/2/status': status(),
      'GET libraries/2/tracks': [],
      'DELETE libraries/2': null,
    });
    const library = useLibraryStore();
    await library.remove();
    await library.start(null);
    backend.routes['GET libraries'] = [libraryOf(1), libraryOf(2)];
    await library.create('Jazz');
    expect(library.libraryId).toBe(2);
    backend.routes['GET libraries'] = [libraryOf(1)];
    await library.remove();
    expect(library.libraryId).toBe(1);
  });

  it('shows an edit at once', async () => {
    stubBackend(oneLibrary([track(1), track(2)]));
    const library = useLibraryStore();
    await library.start(null);
    library.apply({ updated: [track(2, { title: 'New' })], failed: [] });
    expect(library.tracks.map(({ title }) => title)).toEqual(['Track 1', 'New']);
  });
});
