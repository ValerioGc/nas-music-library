import { flushPromises, type VueWrapper } from '@vue/test-utils';
import { createPinia, setActivePinia } from 'pinia';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import App from '@/App.vue';
import { usePlayerStore } from '@/stores/playerStore';
import { FakeAudio, stubAudio } from '@tests/helpers/audio';
import { libraryOf, oneLibrary, refusal, status, stubBackend } from '@tests/helpers/backend';
import { track } from '@tests/helpers/tracks';
import { byId, click, exists, mountInPage, type } from '../helpers/mount';
import { setMobile } from '../helpers/viewport';

const tracks = [track(1), track(2, { album: 'Second' })];
let app: VueWrapper;

async function start(routes: Parameters<typeof stubBackend>[0] = {}) {
  const backend = stubBackend({ ...oneLibrary(tracks), ...routes });
  app = mountInPage(App);
  await flushPromises();
  return backend;
}

beforeEach(() => {
  setActivePinia(createPinia());
  stubAudio();
  window.history.replaceState(null, '', '/');
});
afterEach(() => {
  app.unmount();
  vi.unstubAllGlobals();
});

describe('App', () => {
  it('opens the saved library and switches to another one', async () => {
    await start({
      'GET libraries': [libraryOf(1), libraryOf(2)],
      'GET libraries/2/status': status(),
      'GET libraries/2/tracks': [track(7)],
      'GET documents/preferences': { libraryId: 2, volume: 0.3 },
    });
    const select = byId('library_select') as HTMLSelectElement;
    expect(select.value).toBe('2');
    expect(app.text()).toContain('Track 7');
    expect(usePlayerStore().volume).toBe(0.3);
    select.value = '1';
    select.dispatchEvent(new Event('change'));
    await flushPromises();
    expect(app.text()).toContain('Track 2');
  });

  it('shows no choice of the library when there is one', async () => {
    await start();
    expect(exists('library_select')).toBe(false);
    expect(exists('player_bar')).toBe(false);
  });

  it('opens the album of the current track from the player', async () => {
    await start();
    await usePlayerStore().playFrom(tracks, tracks[1]);
    await flushPromises();
    await type('library_search', 'Track 1');
    await click('player_expand');
    await click('player_open_albums');
    expect(exists('player_full')).toBe(false);
    expect(app.get('h1').text()).toBe('Second');
    await click('section_artists');
    expect(exists('group_back')).toBe(false);
  });

  it('plays the file named in the address', async () => {
    window.history.replaceState(null, '', '/?path=/disk/song.mp3');
    const backend = await start({
      'GET file': track(0, { path: '/disk/song.mp3', title: 'Song' }),
    });
    const request = backend.calls.find(({ route }) => route === 'GET file');
    expect(request?.url.searchParams.get('path')).toBe('/disk/song.mp3');
    expect(exists('player_full')).toBe(true);
    expect(byId('player_title').textContent).toBe('Song');
    expect(exists('player_open_albums')).toBe(false);
  });

  it('tells why a linked file cannot be played, and ignores a relative one', async () => {
    window.history.replaceState(null, '', '/?path=/disk/song.txt');
    await start({ 'GET file': refusal(415, 'unsupported') });
    expect(byId('link_error').textContent).toContain('Il formato del file non è supportato.');
    app.unmount();
    window.history.replaceState(null, '', '/?path=song.mp3');
    const backend = await start();
    expect(backend.sent('GET file')).toHaveLength(0);
  });

  it('is driven by the keyboard unless a field has the focus', async () => {
    await start();
    const player = usePlayerStore();
    const press = (key: string, target: Element = document.body, init = {}) =>
      target.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, ...init }));
    press(' ');
    expect(player.current).toBeNull();
    await player.playFrom(tracks);
    await flushPromises();
    press('ArrowRight');
    expect(player.position).toBe(5);
    press('ArrowLeft');
    expect(player.position).toBe(0);
    press('m');
    expect(player.muted).toBe(true);
    press('m', byId('library_search'));
    press('m', document.body, { ctrlKey: true });
    expect(player.muted).toBe(true);
    press(' ');
    expect(player.playing).toBe(false);
    press('n');
    await flushPromises();
    expect(player.current?.id).toBe(2);
  });

  it('opens and closes the settings', async () => {
    await start();
    await click('open_settings');
    expect(exists('library_new_name')).toBe(true);
    await click('modal_close');
    expect(exists('library_new_name')).toBe(false);
  });

  it('names the library beside the settings and shrinks the player on a phone', async () => {
    setMobile(true);
    await start();
    expect(byId('library_title').textContent).toContain('Library 1');
    expect(byId('open_settings').getAttribute('aria-label')).toBe('Impostazioni');
    await click('track_row');
    expect(exists('player_mini')).toBe(true);
    expect(exists('player_bar')).toBe(false);
    setMobile(false);
    await flushPromises();
    expect(exists('player_bar')).toBe(true);
    expect(exists('library_title')).toBe(false);
  });

  it('answers to the media keys of the device', async () => {
    const handlers = new Map<string, ((details: object) => void) | null>();
    const session = {
      metadata: null as { title: string } | null,
      playbackState: 'none',
      setActionHandler: (name: string, handler: ((details: object) => void) | null) => {
        if (name === 'seekto') {
          throw new TypeError('unknown');
        }
        handlers.set(name, handler);
      },
    };
    Object.defineProperty(navigator, 'mediaSession', { configurable: true, value: session });
    vi.stubGlobal(
      'MediaMetadata',
      class {
        constructor(values: object) {
          Object.assign(this, values);
        }
      },
    );
    await start();
    const player = usePlayerStore();
    await player.playFrom(tracks);
    await flushPromises();
    expect(session.metadata?.title).toBe('Track 1');
    expect(session.playbackState).toBe('playing');
    handlers.get('pause')?.({});
    await flushPromises();
    expect(session.playbackState).toBe('paused');
    handlers.get('play')?.({});
    handlers.get('nexttrack')?.({});
    await flushPromises();
    expect(player.current?.id).toBe(2);
    handlers.get('previoustrack')?.({});
    await flushPromises();
    expect(player.current?.id).toBe(1);
    handlers.get('stop')?.({});
    expect(FakeAudio.last.currentTime).toBe(0);
    app.unmount();
    expect(session.metadata).toBeNull();
    expect(handlers.get('play')).toBeNull();
    Reflect.deleteProperty(navigator, 'mediaSession');
    app = mountInPage(App);
  });
});
