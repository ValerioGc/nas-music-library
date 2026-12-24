/** How playback failed, as far as the audio element can tell. */
export type AudioFailure = 'unsupported' | 'generic';

export interface AudioEngineHandlers {
  onProgress: (position: number) => void;
  onDuration: (duration: number) => void;
  onPlayingChange: (playing: boolean) => void;
  onEnded: () => void;
  onError: (failure: AudioFailure) => void;
}

export interface AudioEngine {
  load: (url: string) => void;
  /** Opens a file ahead of time, so that playing it next starts at once. */
  preload: (url: string) => void;
  cancelPreload: () => void;
  /** Correction asked by the file, in decibels. `null` plays it as it is. */
  setGain: (decibels: number | null) => void;
  setVolume: (volume: number) => void;
  play: () => Promise<void>;
  pause: () => void;
  seek: (seconds: number) => void;
  release: () => void;
}

/** Amplitude of a correction in decibels. An element cannot play louder than its source. */
export function gainFactor(decibels: number | null): number {
  return decibels === null ? 1 : Math.min(1, 10 ** (decibels / 20));
}

function failureOf(error: MediaError | null): AudioFailure {
  // The constants of MediaError for a broken file and for a format the browser does not play.
  return error?.code === 3 || error?.code === 4 ? 'unsupported' : 'generic';
}

function openAudio(url?: string): HTMLAudioElement {
  const audio = new Audio();
  audio.preload = 'auto';
  if (url) {
    audio.src = url;
    audio.load();
  }
  return audio;
}

function closeAudio(audio: HTMLAudioElement) {
  audio.pause();
  audio.removeAttribute('src');
  audio.load();
}

const lengthOf = (audio: HTMLAudioElement) =>
  Number.isFinite(audio.duration) ? audio.duration : 0;

/** Wraps the audio element, so that the store never touches the DOM. */
export function createAudioEngine(handlers: AudioEngineHandlers): AudioEngine {
  let current = openAudio();
  let next: { url: string; audio: HTMLAudioElement } | null = null;
  let volume = 1;
  let gain: number | null = null;

  const listeners: [string, () => void][] = [
    ['timeupdate', () => handlers.onProgress(current.currentTime)],
    ['durationchange', () => handlers.onDuration(lengthOf(current))],
    ['play', () => handlers.onPlayingChange(true)],
    ['pause', () => handlers.onPlayingChange(false)],
    ['ended', () => handlers.onEnded()],
    ['error', () => handlers.onError(failureOf(current.error))],
  ];

  function listen() {
    listeners.forEach(([event, listener]) => current.addEventListener(event, listener));
  }

  function close() {
    listeners.forEach(([event, listener]) => current.removeEventListener(event, listener));
    closeAudio(current);
  }

  function applyVolume() {
    current.volume = volume * gainFactor(gain);
  }

  function cancelPreload() {
    if (next) {
      closeAudio(next.audio);
      next = null;
    }
  }

  listen();

  return {
    load(url) {
      if (next?.url === url) {
        close();
        current = next.audio;
        next = null;
        listen();
        applyVolume();
        handlers.onDuration(lengthOf(current));
        return;
      }
      cancelPreload();
      current.src = url;
      current.load();
    },
    preload(url) {
      if (next?.url !== url) {
        cancelPreload();
        next = { url, audio: openAudio(url) };
      }
    },
    cancelPreload,
    setGain(decibels) {
      gain = decibels;
      applyVolume();
    },
    setVolume(value) {
      volume = value;
      applyVolume();
    },
    play: () => current.play(),
    pause: () => current.pause(),
    seek(seconds) {
      current.currentTime = seconds;
    },
    release() {
      cancelPreload();
      close();
    },
  };
}
