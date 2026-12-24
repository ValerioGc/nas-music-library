import { flushPromises, type VueWrapper } from '@vue/test-utils';
import { afterEach, describe, expect, it, vi } from 'vitest';
import PlayerBar from '@/components/player/PlayerBar.vue';
import PlayerFull from '@/components/player/PlayerFull.vue';
import PlayerMini from '@/components/player/PlayerMini.vue';
import { usePlayerStore } from '@/stores/playerStore';
import { FakeAudio } from '@tests/helpers/audio';
import { track } from '@tests/helpers/tracks';
import { byId, click, exists, mountInPage, openLibrary } from '../../helpers/mount';

const tracks = [track(1), track(2, { artist: null }), track(3)];
let view: VueWrapper;

async function play(component: Parameters<typeof mountInPage>[0]) {
  await openLibrary(tracks);
  const player = usePlayerStore();
  await player.playFrom(tracks);
  view = mountInPage(component, { track: tracks[0] });
  return player;
}

function slide(testid: string, value: string, name: 'input' | 'change') {
  const slider = byId(testid) as HTMLInputElement;
  slider.value = value;
  slider.dispatchEvent(new Event(name));
}

afterEach(() => {
  view.unmount();
  vi.unstubAllGlobals();
});

describe('PlayerBar', () => {
  it('drives the playback', async () => {
    const player = await play(PlayerBar);
    await click('player_toggle');
    expect(player.playing).toBe(false);
    await click('player_next');
    expect(player.current?.id).toBe(2);
    await click('player_previous');
    expect(player.current?.id).toBe(1);
    await click('player_repeat');
    await click('player_shuffle');
    expect([player.repeating, player.shuffling]).toEqual([true, true]);
    expect(byId('player_shuffle').getAttribute('aria-pressed')).toBe('true');
    await click('player_expand');
    expect(player.expanded).toBe(true);
    await click('player_close');
    expect(player.current).toBeNull();
  });

  it('moves in the track only when the slider is released', async () => {
    const player = await play(PlayerBar);
    slide('player_position', '30', 'input');
    await flushPromises();
    expect(view.text()).toContain('0:30');
    expect(player.position).toBe(0);
    slide('player_position', '30', 'change');
    expect(player.position).toBe(30);
  });

  it('changes the volume', async () => {
    const player = await play(PlayerBar);
    slide('player_volume', '0.25', 'input');
    expect(player.volume).toBe(0.25);
    await click('player_mute');
    expect((byId('player_volume') as HTMLInputElement).value).toBe('0');
    expect(byId('player_mute').getAttribute('aria-label')).toBe('Riattiva audio');
  });

  it('tells why a track does not play', async () => {
    await play(PlayerBar);
    FakeAudio.last.fail(4);
    await flushPromises();
    expect(view.get('[role="alert"]').text()).toContain('non è supportato dal browser');
  });
});

describe('PlayerMini', () => {
  it('plays, goes on and opens the full view', async () => {
    const player = await play(PlayerMini);
    FakeAudio.last.at(15, 60);
    await flushPromises();
    expect(view.get('.player_line').attributes('style')).toContain('scaleX(0.25)');
    await click('player_toggle');
    expect(player.playing).toBe(false);
    await click('player_next');
    expect(player.current?.id).toBe(2);
    await click('player_expand');
    expect(player.expanded).toBe(true);
    player.close();
    await flushPromises();
    expect(view.get('.player_line').attributes('style')).toContain('scaleX(0)');
  });
});

describe('PlayerFull', () => {
  it('closes the player', async () => {
    const player = await play(PlayerFull);
    await click('player_full_close');
    expect(player.current).toBeNull();
  });

  it('shows the queue and jumps in it', async () => {
    const player = await play(PlayerFull);
    const items = document.querySelectorAll<HTMLElement>('[data-testid="queue_item"]');
    expect(items).toHaveLength(2);
    expect(items[0].textContent).toContain('Artista sconosciuto');
    items[1].click();
    await flushPromises();
    expect(player.current?.id).toBe(3);
    expect(exists('queue_item')).toBe(false);
  });

  it('opens a group, stops and closes', async () => {
    const player = await play(PlayerFull);
    await click('player_open_genres');
    expect(view.emitted('open')).toEqual([['genres']]);
    await click('player_stop');
    expect(player.playing).toBe(false);
    FakeAudio.last.fail(2);
    await flushPromises();
    expect(byId('player_full').textContent).toContain('Riproduzione non riuscita.');
    player.expanded = true;
    await click('player_collapse');
    expect(player.expanded).toBe(false);
  });
});
