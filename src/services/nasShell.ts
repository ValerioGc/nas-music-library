import { createNasShell } from '@valeriogc/nas-base-app';

/** Launcher bridge. The wrappers below resolve with the chosen paths, `null` when it fails. */
const shell = createNasShell();

/** Formats the backend reads, as the picker wants them. */
export const AUDIO_EXTENSIONS = ['.mp3', '.flac', '.m4a', '.ogg', '.wav'];

// Largest browser timer delay, since choosing can take as long as the user needs.
const NO_TIMEOUT = 2147483647;

export async function pickNasFolder(): Promise<string | null | undefined> {
  try {
    const { files } = await shell.pickFolder(undefined, NO_TIMEOUT);
    return files[0]?.path;
  } catch {
    return null;
  }
}

export async function pickNasTracks(): Promise<string[] | null> {
  try {
    const { files } = await shell.pickFiles({
      multiple: true,
      extensions: AUDIO_EXTENSIONS,
      timeoutMs: NO_TIMEOUT,
    });
    return files.map((file) => file.path);
  } catch {
    return null;
  }
}
