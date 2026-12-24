import { defineStore } from 'pinia';
import { computed, onScopeDispose, ref, shallowRef } from 'vue';
import * as api from '@/services/libraryApi';
import { fetchVolumeNames, readableFolder } from '@/services/volumes';
import type { EditOutcome, ImportMode, Library, LibraryStatus, Track } from '@/types/library';
import type { VolumeName } from '@/types/nas';

/** Interval between two reads of the status, during a scan and otherwise. */
const SCANNING_MS = 1000;
const IDLE_MS = 5000;

const NO_STATUS: LibraryStatus = { scanning: false, done: 0, total: 0, revision: 0, offline: [] };

/** Libraries and tracks of the open one, kept up to date with the backend. */
export const useLibraryStore = defineStore('library', () => {
  const libraries = ref<Library[]>([]);
  const libraryId = ref<number | null>(null);
  const tracks = shallowRef<Track[]>([]);
  const status = ref<LibraryStatus>(NO_STATUS);
  const loading = ref(true);
  /** Code of the last failure, which the catalogue translates. */
  const error = ref<string | null>(null);
  const volumes = ref<VolumeName[]>([]);

  const library = computed(
    () => libraries.value.find((item) => item.id === libraryId.value) ?? null,
  );

  let timer: ReturnType<typeof setTimeout> | undefined;
  /** Changes with the open library, so that a late answer about another one is dropped. */
  let opened = 0;
  let shownRevision: number | null = null;
  /** Files the scan had read when the tracks were last asked for. */
  let shownDone = 0;

  /**
   * Tells whether the tracks have to be read again. During a scan they are asked for only once they
   * have grown by half, since each read carries the whole library.
   */
  function isBehind({ scanning, done, revision }: LibraryStatus): boolean {
    // A count that starts again belongs to a new scan.
    shownDone = Math.min(shownDone, done);
    return (
      revision !== shownRevision &&
      (!scanning || shownRevision === null || done - shownDone >= tracks.value.length / 2)
    );
  }

  async function refresh(edited = false) {
    const id = libraryId.value;
    const asked = opened;
    clearTimeout(timer);
    if (id === null) {
      return;
    }
    try {
      const current = document.hidden && !loading.value ? null : await api.fetchStatus(id);
      if (current && (edited ? current.revision !== shownRevision : isBehind(current))) {
        const read = await api.fetchTracks(id);
        if (asked === opened) {
          tracks.value = read;
          shownRevision = current.revision;
          shownDone = current.done;
        }
      }
      if (asked !== opened) {
        return;
      }
      status.value = current ?? status.value;
      error.value = current ? null : error.value;
    } catch (reason) {
      if (asked !== opened) {
        return;
      }
      error.value = api.errorCode(reason);
    }
    loading.value = false;
    clearTimeout(timer);
    timer = setTimeout(() => void refresh(), status.value.scanning ? SCANNING_MS : IDLE_MS);
  }

  async function open(id: number) {
    opened += 1;
    libraryId.value = id;
    shownRevision = null;
    tracks.value = [];
    status.value = NO_STATUS;
    loading.value = true;
    await refresh();
  }

  /** Reads the libraries and opens the preferred one, or the first. */
  async function start(preferred: number | null) {
    loading.value = true;
    error.value = null;
    try {
      [libraries.value, volumes.value] = await Promise.all([
        api.fetchLibraries(),
        fetchVolumeNames(),
      ]);
    } catch (reason) {
      error.value = api.errorCode(reason);
      loading.value = false;
      return;
    }
    const first = libraries.value.find((item) => item.id === preferred) ?? libraries.value[0];
    if (first) {
      await open(first.id);
    }
  }

  /** Runs a change of the open library and shows its effects. */
  async function change<T>(run: (id: number) => Promise<T>): Promise<T | undefined> {
    if (libraryId.value === null) {
      return undefined;
    }
    const answer = await run(libraryId.value);
    libraries.value = await api.fetchLibraries();
    await refresh(true);
    return answer;
  }

  async function create(name: string) {
    const created = await api.createLibrary(name);
    libraries.value = await api.fetchLibraries();
    await open(created.id);
  }

  const rename = (name: string) => change((id) => api.renameLibrary(id, name));

  async function remove() {
    if (libraryId.value !== null) {
      await api.deleteLibrary(libraryId.value);
      await start(null);
    }
  }

  const addFolder = (path: string) => change((id) => api.addFolder(id, path));
  const removeFolder = (path: string) => change((id) => api.removeFolder(id, path));
  const addFiles = (paths: string[]) => change((id) => api.addFiles(id, paths));
  const removeTracks = (ids: number[]) => change((id) => api.removeTracks(id, ids));
  const scan = () => change(api.scanLibrary);
  const importFrom = (content: string, mode: ImportMode) =>
    change((id) => api.importLibrary(id, content, mode));

  /** Shows the outcome of an edit without waiting for the next read. */
  function apply({ updated }: EditOutcome) {
    const edited = new Map(updated.map((track) => [track.id, track]));
    tracks.value = tracks.value.map((track) => edited.get(track.id) ?? track);
  }

  /** Path as a person reads it, with the name of the disk. */
  function location(path: string): string {
    const readable = readableFolder(path, volumes.value);
    return [readable.disk, readable.path].filter(Boolean).join('/');
  }

  /** Only a file added on its own can be removed, as a followed folder would add it back. */
  function isRemovable({ manual, path }: Track): boolean {
    const followed = library.value?.folders.some(
      (folder) => folder === '/' || path === folder || path.startsWith(`${folder}/`),
    );
    return manual && !followed;
  }

  onScopeDispose(() => {
    opened += 1;
    clearTimeout(timer);
  });

  return {
    libraries,
    libraryId,
    library,
    tracks,
    status,
    loading,
    error,
    start,
    open,
    create,
    rename,
    remove,
    addFolder,
    removeFolder,
    addFiles,
    removeTracks,
    scan,
    importFrom,
    apply,
    location,
    isRemovable,
  };
});
