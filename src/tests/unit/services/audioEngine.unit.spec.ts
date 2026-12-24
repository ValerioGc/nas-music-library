import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { createAudioEngine, gainFactor } from '@/services/audioEngine';
import { FakeAudio, stubAudio } from '@tests/helpers/audio';

function open() {
  const handlers = {
    onProgress: vi.fn(),
    onDuration: vi.fn(),
    onPlayingChange: vi.fn(),
    onEnded: vi.fn(),
    onError: vi.fn(),
  };
  return { handlers, engine: createAudioEngine(handlers) };
}

beforeEach(stubAudio);
afterEach(() => vi.unstubAllGlobals());

describe('gainFactor', () => {
  it('turns down and never up', () => {
    expect(gainFactor(null)).toBe(1);
    expect(gainFactor(-20)).toBeCloseTo(0.1);
    expect(gainFactor(6)).toBe(1);
  });
});

describe('createAudioEngine', () => {
  it('reports what happens to the element', () => {
    const { engine, handlers } = open();
    const [audio] = FakeAudio.opened;
    engine.load('a');
    expect(audio.src).toBe('a');
    audio.at(3, 10);
    expect(handlers.onDuration).toHaveBeenLastCalledWith(10);
    expect(handlers.onProgress).toHaveBeenLastCalledWith(3);
    audio.at(0, Infinity);
    expect(handlers.onDuration).toHaveBeenLastCalledWith(0);
    audio.dispatchEvent(new Event('ended'));
    expect(handlers.onEnded).toHaveBeenCalledOnce();
    audio.fail(4);
    audio.fail(2);
    expect(handlers.onError.mock.calls).toEqual([['unsupported'], ['generic']]);
  });

  it('joins the volume and the correction of the file', () => {
    const { engine } = open();
    engine.setVolume(0.5);
    engine.setGain(-20);
    expect(FakeAudio.last.volume).toBeCloseTo(0.05);
  });

  it('goes on with the file already open', async () => {
    const { engine, handlers } = open();
    engine.setVolume(0.4);
    engine.load('a');
    engine.preload('b');
    engine.preload('b');
    expect(FakeAudio.opened).toHaveLength(2);
    const [first, second] = FakeAudio.opened;
    engine.load('b');
    expect(first.src).toBe('');
    expect(second.volume).toBeCloseTo(0.4);
    await engine.play();
    expect(second.play).toHaveBeenCalledOnce();
    handlers.onPlayingChange.mockClear();
    first.dispatchEvent(new Event('play'));
    expect(handlers.onPlayingChange).not.toHaveBeenCalled();
  });

  it('drops a file opened for nothing', () => {
    const { engine } = open();
    engine.preload('b');
    engine.load('c');
    expect(FakeAudio.opened[1].src).toBe('');
    engine.seek(4);
    engine.pause();
    expect(FakeAudio.opened[0].currentTime).toBe(4);
    engine.release();
    expect(FakeAudio.opened[0].src).toBe('');
  });
});
