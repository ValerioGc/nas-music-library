import { useAction } from '@/composables/useAction';
import { ApiError } from '@/services/libraryApi';
import { pickNasFolder, pickNasTracks } from '@/services/nasShell';
import { useLibraryStore } from '@/stores/libraryStore';

/** Adds to the open library what is chosen in the picker of the launcher. */
export function useAddMusic() {
  const library = useLibraryStore();
  const { busy, message, run } = useAction();

  const addFolder = () =>
    run(async () => {
      const path = await pickNasFolder();
      if (path === null) {
        throw new ApiError('picker');
      }
      if (path) {
        await library.addFolder(path);
      }
    });

  const addFiles = () =>
    run(async () => {
      const paths = await pickNasTracks();
      if (paths === null) {
        throw new ApiError('picker');
      }
      if (paths.length > 0) {
        await library.addFiles(paths);
      }
    });

  return { busy, message, addFolder, addFiles };
}
