import { ref } from 'vue';
import { errorCode, fetchFile } from '@/services/libraryApi';
import { usePlayerStore } from '@/stores/playerStore';

const MAX_PATH = 2048;

/** Plays the file named in the address, which is how File Manager opens one. */
export function useLinkedTrack() {
  const player = usePlayerStore();
  const failure = ref<string | null>(null);

  async function openLinkedTrack() {
    const path = new URLSearchParams(window.location.search).get('path');
    if (!path?.startsWith('/') || path.length > MAX_PATH) {
      return;
    }
    try {
      const track = await fetchFile(path);
      player.expanded = true;
      await player.playFrom([track]);
    } catch (error) {
      failure.value = errorCode(error);
    }
  }

  return { failure, openLinkedTrack };
}
