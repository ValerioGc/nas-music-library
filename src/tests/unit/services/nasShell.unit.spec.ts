import { beforeEach, describe, expect, it, vi } from 'vitest';
import { AUDIO_EXTENSIONS, pickNasFolder, pickNasTracks } from '@/services/nasShell';

const shell = vi.hoisted(() => ({ pickFolder: vi.fn(), pickFiles: vi.fn() }));

vi.mock('@valeriogc/nas-base-app', () => ({ createNasShell: () => shell }));

describe('nasShell', () => {
  beforeEach(() => vi.resetAllMocks());

  it('gives the folder, nothing when cancelled and null when it fails', async () => {
    shell.pickFolder.mockResolvedValueOnce({ files: [{ name: 'M', path: '/d/M' }] });
    expect(await pickNasFolder()).toBe('/d/M');
    shell.pickFolder.mockResolvedValueOnce({ files: [], cancelled: true });
    expect(await pickNasFolder()).toBeUndefined();
    shell.pickFolder.mockRejectedValueOnce(new Error('no shell'));
    expect(await pickNasFolder()).toBeNull();
  });

  it('asks for audio files only', async () => {
    shell.pickFiles.mockResolvedValueOnce({ files: [{ name: 'a', path: '/d/a.mp3' }] });
    expect(await pickNasTracks()).toEqual(['/d/a.mp3']);
    expect(shell.pickFiles).toHaveBeenCalledWith(
      expect.objectContaining({ multiple: true, extensions: AUDIO_EXTENSIONS }),
    );
    shell.pickFiles.mockRejectedValueOnce(new Error('no shell'));
    expect(await pickNasTracks()).toBeNull();
  });
});
