import { vi } from 'vitest';

/** Audio element that plays nothing, and tells what was asked of it. */
export class FakeAudio extends EventTarget {
  static opened: FakeAudio[] = [];

  /** Element of the current track. */
  static get last(): FakeAudio {
    return FakeAudio.opened[FakeAudio.opened.length - 1];
  }

  preload = '';
  src = '';
  volume = 1;
  currentTime = 0;
  duration = Number.NaN;
  error: { code: number } | null = null;
  load = vi.fn();
  play = vi.fn(async () => {
    this.dispatchEvent(new Event('play'));
  });
  pause = vi.fn(() => {
    this.dispatchEvent(new Event('pause'));
  });

  constructor() {
    super();
    FakeAudio.opened.push(this);
  }

  removeAttribute(name: string) {
    if (name === 'src') {
      this.src = '';
    }
  }

  at(seconds: number, duration = this.duration) {
    this.duration = duration;
    this.dispatchEvent(new Event('durationchange'));
    this.currentTime = seconds;
    this.dispatchEvent(new Event('timeupdate'));
  }

  fail(code: number) {
    this.error = { code };
    this.dispatchEvent(new Event('error'));
  }
}

export function stubAudio() {
  FakeAudio.opened = [];
  vi.stubGlobal('Audio', FakeAudio);
}
