import { defineStore } from 'pinia';
import { computed, onScopeDispose, ref, shallowRef } from 'vue';
import { createAudioEngine, type AudioEngine, type AudioFailure } from '@/services/audioEngine';
import { audioUrl } from '@/services/libraryApi';
import type { Track } from '@/types/library';

export type PlayerError = AudioFailure | 'missing';

/** Time before the end at which the next track is opened. */
const PRELOAD_SECONDS = 15;

/** Position after which "previous" starts the track again. */
const RESTART_SECONDS = 3;

const DEFAULT_VOLUME = 0.8;

function clamp(value: number, max: number): number {
  return Math.min(Math.max(value, 0), max);
}

function randomBelow(bound: number): number {
  const [draw] = crypto.getRandomValues(new Uint32Array(1));
  return draw % bound;
}

/** Puts the tracks in a random order after the first one. */
function shuffled(tracks: Track[], first: number): Track[] {
  const rest = tracks.filter((_, index) => index !== first);
  for (let index = rest.length - 1; index > 0; index -= 1) {
    const other = randomBelow(index + 1);
    [rest[index], rest[other]] = [rest[other], rest[index]];
  }
  return [tracks[first], ...rest];
}

/** Playing queue and state of the player. The audio element stays behind the engine. */
export const usePlayerStore = defineStore('player', () => {
  /** Queue as it was asked for, the order to go back to when shuffling ends. */
  const ordered = shallowRef<Track[]>([]);
  const queue = shallowRef<Track[]>([]);
  const index = ref(-1);
  const expanded = ref(false);
  const playing = ref(false);
  const shuffling = ref(false);
  const repeating = ref(false);
  const position = ref(0);
  const duration = ref(0);
  const volume = ref(DEFAULT_VOLUME);
  const muted = ref(false);
  const error = ref<PlayerError | null>(null);

  const current = computed<Track | null>(() => queue.value[index.value] ?? null);
  const upcoming = computed(() => queue.value.slice(index.value + 1));
  const hasNext = computed(() => index.value < queue.value.length - 1);

  let engine: AudioEngine | null = null;
  // Only the latest request to play may report its outcome.
  let request = 0;
  /** The current file is open in the engine, so playback can go on from where it is. */
  let loaded = false;

  function fail(failure: PlayerError) {
    request += 1;
    loaded = false;
    engine?.cancelPreload();
    playing.value = false;
    error.value = failure;
  }

  function preloadNext() {
    const next = repeating.value ? undefined : upcoming.value[0];
    if (next && !next.missing && playing.value) {
      engine?.preload(audioUrl(next));
    }
  }

  function openEngine(): AudioEngine {
    if (!engine) {
      engine = createAudioEngine({
        onProgress: (value) => {
          position.value = value;
          if (duration.value - value <= PRELOAD_SECONDS) {
            preloadNext();
          }
        },
        onDuration: (value) => {
          duration.value = value || duration.value;
        },
        onPlayingChange: (value) => {
          playing.value = value;
        },
        onEnded: () => void (repeating.value ? start() : next()),
        onError: fail,
      });
      applyVolume();
    }
    return engine;
  }

  async function resume() {
    if (!current.value) {
      return;
    }
    if (!loaded) {
      await start(position.value);
      return;
    }
    error.value = null;
    request += 1;
    const asked = request;
    try {
      await openEngine().play();
    } catch (reason) {
      if (asked !== request) {
        return;
      }
      // The browser waits for a gesture before it plays, which is not a failure of the track.
      if (reason instanceof DOMException && reason.name === 'NotAllowedError') {
        playing.value = false;
      } else {
        fail('generic');
      }
    }
  }

  /** Opens the current track, and plays it unless told otherwise. */
  async function start(at = 0, play = true) {
    const track = current.value;
    if (!track) {
      return;
    }
    request += 1;
    error.value = null;
    position.value = at;
    duration.value = track.durationMs / 1000;
    if (track.missing) {
      engine?.pause();
      fail('missing');
      return;
    }
    const audio = openEngine();
    audio.setGain(track.gainDb);
    audio.load(audioUrl(track));
    loaded = true;
    if (at > 0) {
      audio.seek(at);
    }
    if (play) {
      await resume();
    }
  }

  /** Plays a track, with the list it comes from as the queue. */
  async function playFrom(tracks: Track[], track: Track | undefined = tracks[0]) {
    const first = tracks.findIndex((item) => item === track);
    if (first < 0) {
      return;
    }
    ordered.value = tracks;
    queue.value = shuffling.value ? shuffled(tracks, first) : tracks;
    index.value = shuffling.value ? 0 : first;
    await start();
  }

  async function playShuffled(tracks: Track[]) {
    if (tracks.length === 0) {
      return;
    }
    shuffling.value = true;
    await playFrom(tracks, tracks[randomBelow(tracks.length)]);
  }

  function pause() {
    request += 1;
    engine?.pause();
    playing.value = false;
  }

  async function toggle() {
    if (playing.value) {
      pause();
    } else {
      await resume();
    }
  }

  function seek(seconds: number) {
    position.value = clamp(seconds, duration.value);
    if (loaded) {
      engine?.seek(position.value);
    }
  }

  /** Stops at the beginning of the track, which stays in the player. */
  function stop() {
    pause();
    seek(0);
  }

  async function next() {
    if (!hasNext.value) {
      stop();
      return;
    }
    index.value += 1;
    await start();
  }

  async function previous() {
    if (position.value > RESTART_SECONDS || index.value <= 0) {
      seek(0);
      return;
    }
    index.value -= 1;
    await start();
  }

  /** Plays a track of the queue. */
  async function jumpTo(track: Track) {
    const target = queue.value.indexOf(track);
    if (target >= 0) {
      index.value = target;
      await start();
    }
  }

  function applyVolume() {
    engine?.setVolume(muted.value ? 0 : volume.value);
  }

  function setVolume(value: number) {
    volume.value = clamp(value, 1);
    muted.value = false;
    applyVolume();
  }

  function toggleMute() {
    muted.value = !muted.value;
    applyVolume();
  }

  function toggleShuffle() {
    engine?.cancelPreload();
    shuffling.value = !shuffling.value;
    const track = current.value;
    if (!track) {
      return;
    }
    const place = ordered.value.indexOf(track);
    queue.value = shuffling.value ? shuffled(ordered.value, place) : ordered.value;
    index.value = shuffling.value ? 0 : place;
  }

  function toggleRepeat() {
    engine?.cancelPreload();
    repeating.value = !repeating.value;
  }

  /** Takes the tracks as they are now. A file rewritten while it plays is opened again. */
  function refresh(tracks: Track[]) {
    const before = current.value;
    if (!before) {
      return;
    }
    const fresh = new Map(tracks.map((track) => [track.id, track]));
    const updated = (track: Track) => fresh.get(track.id) ?? track;
    ordered.value = ordered.value.map(updated);
    queue.value = queue.value.map(updated);
    if (current.value && audioUrl(current.value) !== audioUrl(before) && loaded) {
      void start(position.value, playing.value);
    }
  }

  function close() {
    request += 1;
    loaded = false;
    engine?.release();
    engine = null;
    ordered.value = [];
    queue.value = [];
    index.value = -1;
    expanded.value = false;
    playing.value = false;
    position.value = 0;
    duration.value = 0;
    error.value = null;
  }

  onScopeDispose(close);

  return {
    queue,
    expanded,
    playing,
    shuffling,
    repeating,
    position,
    duration,
    volume,
    muted,
    error,
    current,
    upcoming,
    hasNext,
    playFrom,
    playShuffled,
    resume,
    pause,
    toggle,
    stop,
    next,
    previous,
    jumpTo,
    seek,
    setVolume,
    toggleMute,
    toggleShuffle,
    toggleRepeat,
    refresh,
    close,
  };
});
