import { createPinia, setActivePinia } from 'pinia';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { usePlayerStore } from '@/stores/playerStore';
import { FakeAudio, stubAudio } from '@tests/helpers/audio';
import { track } from '@tests/helpers/tracks';

const tracks = [track(1), track(2), track(3)];

beforeEach(() => {
  stubAudio();
  setActivePinia(createPinia());
});
afterEach(() => vi.unstubAllGlobals());

describe('the queue', () => {
  it('plays a track and goes on with the ones after it', async () => {
    const player = usePlayerStore();
    await player.playFrom(tracks, tracks[1]);
    expect(player.current?.id).toBe(2);
    expect(player.playing).toBe(true);
    expect(player.duration).toBe(60);
    expect(FakeAudio.last.src).toBe('api/tracks/2/audio?v=1');

    FakeAudio.last.dispatchEvent(new Event('ended'));
    await vi.waitFor(() => expect(player.current?.id).toBe(3));
    expect(player.hasNext).toBe(false);
    await player.next();
    expect(player.current?.id).toBe(3);
    expect(player.playing).toBe(false);
  });

  it('starts from the first track, and ignores one that is not in the list', async () => {
    const player = usePlayerStore();
    await player.playFrom([], undefined);
    await player.playFrom(tracks, track(9));
    await player.playShuffled([]);
    expect(player.current).toBeNull();
    await player.playFrom(tracks);
    expect(player.current?.id).toBe(1);
  });

  it('starts again before it goes back', async () => {
    const player = usePlayerStore();
    await player.playFrom(tracks, tracks[1]);
    FakeAudio.last.at(10, 60);
    await player.previous();
    expect([player.current?.id, player.position]).toEqual([2, 0]);
    await player.previous();
    expect(player.current?.id).toBe(1);
    await player.previous();
    expect(player.current?.id).toBe(1);
  });

  it('shuffles without losing a track and goes back to the order', async () => {
    const player = usePlayerStore();
    await player.playFrom(tracks, tracks[1]);
    player.toggleShuffle();
    expect(player.current?.id).toBe(2);
    expect(player.queue.map(({ id }) => id).sort()).toEqual([1, 2, 3]);
    expect(player.upcoming).toHaveLength(2);
    player.toggleShuffle();
    expect(player.queue).toEqual(tracks);
    expect(player.upcoming).toEqual([tracks[2]]);
    await player.playShuffled(tracks);
    expect(player.shuffling).toBe(true);
    expect(player.queue).toHaveLength(3);
  });

  it('jumps to a track of the queue', async () => {
    const player = usePlayerStore();
    await player.playFrom(tracks);
    await player.jumpTo(tracks[2]);
    await player.jumpTo(track(9));
    expect(player.current?.id).toBe(3);
  });
});

describe('playback', () => {
  it('pauses and goes on without opening the file again', async () => {
    const player = usePlayerStore();
    await player.toggle();
    await player.playFrom(tracks);
    const { load } = FakeAudio.last;
    await player.toggle();
    expect(player.playing).toBe(false);
    await player.toggle();
    expect(player.playing).toBe(true);
    expect(load).toHaveBeenCalledOnce();
  });

  it('repeats a track until it is told otherwise', async () => {
    const player = usePlayerStore();
    await player.playFrom(tracks);
    player.toggleRepeat();
    FakeAudio.last.at(50, 60);
    expect(FakeAudio.opened).toHaveLength(1);
    FakeAudio.last.dispatchEvent(new Event('ended'));
    await vi.waitFor(() => expect(FakeAudio.last.play).toHaveBeenCalledTimes(2));
    expect(player.current?.id).toBe(1);
    await player.next();
    expect(player.current?.id).toBe(2);
  });

  it('opens the next file shortly before the end', async () => {
    const player = usePlayerStore();
    await player.playFrom(tracks);
    FakeAudio.last.at(10, 60);
    expect(FakeAudio.opened).toHaveLength(1);
    FakeAudio.last.at(50, 60);
    expect(FakeAudio.last.src).toBe('api/tracks/2/audio?v=1');
  });

  it('keeps the position within the track', async () => {
    const player = usePlayerStore();
    await player.playFrom(tracks);
    player.seek(500);
    expect(FakeAudio.last.currentTime).toBe(60);
    player.seek(-4);
    expect(player.position).toBe(0);
    player.seek(20);
    player.stop();
    expect([player.position, player.playing]).toEqual([0, false]);
  });

  it('remembers the volume while muted', async () => {
    const player = usePlayerStore();
    await player.playFrom(tracks);
    player.setVolume(0.6);
    player.toggleMute();
    expect(FakeAudio.last.volume).toBe(0);
    expect(player.volume).toBe(0.6);
    player.toggleMute();
    expect(FakeAudio.last.volume).toBeCloseTo(0.6);
    player.toggleMute();
    player.setVolume(4);
    expect([player.volume, player.muted]).toEqual([1, false]);
  });
});

describe('failures', () => {
  it('does not play a file that cannot be reached', async () => {
    const player = usePlayerStore();
    await player.playFrom([track(1, { missing: true })]);
    expect(player.error).toBe('missing');
    expect(player.playing).toBe(false);
  });

  it('tells a format the browser does not play, and tries again when asked', async () => {
    const player = usePlayerStore();
    await player.playFrom(tracks);
    FakeAudio.last.fail(4);
    expect(player.error).toBe('unsupported');
    await player.toggle();
    expect(player.error).toBeNull();
    expect(FakeAudio.last.load).toHaveBeenCalledTimes(2);
  });

  it('waits for a gesture when the browser asks for one', async () => {
    const player = usePlayerStore();
    await player.playFrom(tracks);
    player.pause();
    FakeAudio.last.play.mockRejectedValueOnce(new DOMException('wait', 'NotAllowedError'));
    await player.resume();
    expect([player.error, player.playing]).toEqual([null, false]);
    FakeAudio.last.play.mockRejectedValueOnce(new Error('broken'));
    await player.resume();
    expect(player.error).toBe('generic');
  });

  it('ignores the outcome of a request already replaced', async () => {
    const player = usePlayerStore();
    await player.playFrom(tracks);
    let refuse: (reason: Error) => void = () => undefined;
    FakeAudio.last.play.mockReturnValueOnce(
      new Promise((_, reject) => {
        refuse = reject;
      }),
    );
    const waiting = player.resume();
    player.pause();
    refuse(new Error('interrupted'));
    await waiting;
    expect(player.error).toBeNull();
  });
});

describe('refresh', () => {
  it('opens again a file rewritten while it plays, from where it was', async () => {
    const player = usePlayerStore();
    player.refresh(tracks);
    await player.playFrom(tracks);
    FakeAudio.last.at(12, 60);
    player.refresh([track(1, { title: 'New', modified: 2 }), tracks[1]]);
    expect(player.current?.title).toBe('New');
    expect(FakeAudio.last.src).toBe('api/tracks/1/audio?v=2');
    expect(FakeAudio.last.currentTime).toBe(12);
    const { load } = FakeAudio.last;
    load.mockClear();
    player.refresh([track(2, { title: 'Second' })]);
    expect(load).not.toHaveBeenCalled();
    expect(player.upcoming[0].title).toBe('Second');
  });

  it('empties everything when it is closed', async () => {
    const player = usePlayerStore();
    await player.playFrom(tracks);
    player.close();
    expect(player.current).toBeNull();
    expect(FakeAudio.last.src).toBe('');
  });
});
