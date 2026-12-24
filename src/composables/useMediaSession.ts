import { onBeforeUnmount, watch } from 'vue';
import { coverUrl } from '@/services/libraryApi';
import { usePlayerStore } from '@/stores/playerStore';

/** Shows the track in the media controls of the device, and answers to its media keys. */
export function useMediaSession() {
  if (!('mediaSession' in navigator)) {
    return;
  }
  const session = navigator.mediaSession;
  const player = usePlayerStore();

  const handlers: [MediaSessionAction, MediaSessionActionHandler][] = [
    ['play', () => void player.resume()],
    ['pause', () => player.pause()],
    ['stop', () => player.stop()],
    ['previoustrack', () => void player.previous()],
    ['nexttrack', () => void player.next()],
    ['seekto', ({ seekTime }) => player.seek(seekTime ?? 0)],
  ];

  function setHandlers(active: boolean) {
    for (const [action, handler] of handlers) {
      try {
        session.setActionHandler(action, active ? handler : null);
      } catch {
        // A browser refuses the actions it does not know.
      }
    }
  }

  watch(
    () => player.current,
    (track) => {
      const cover = track && coverUrl(track);
      session.metadata = track
        ? new MediaMetadata({
            title: track.title,
            artist: track.artist ?? '',
            album: track.album ?? '',
            artwork: cover ? [{ src: new URL(cover, location.href).href }] : [],
          })
        : null;
      setHandlers(track !== null);
    },
    { immediate: true },
  );
  watch(
    () => player.playing,
    (playing) => {
      session.playbackState = playing ? 'playing' : 'paused';
    },
  );
  onBeforeUnmount(() => {
    session.metadata = null;
    setHandlers(false);
  });
}
