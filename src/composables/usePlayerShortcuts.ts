import { onBeforeUnmount, onMounted } from 'vue';
import { usePlayerStore } from '@/stores/playerStore';

const SEEK_SECONDS = 5;

/** Elements that use the keyboard for themselves. */
const INTERACTIVE = 'input, select, textarea, button, a, [contenteditable]';

/** Drives the player from the keyboard, except while a field or a button has the focus. */
export function usePlayerShortcuts() {
  const player = usePlayerStore();

  const actions: Record<string, () => unknown> = {
    ' ': player.toggle,
    arrowleft: () => player.seek(player.position - SEEK_SECONDS),
    arrowright: () => player.seek(player.position + SEEK_SECONDS),
    n: player.next,
    p: player.previous,
    m: player.toggleMute,
  };

  function onKeydown(event: KeyboardEvent) {
    const target = event.target instanceof Element ? event.target : null;
    const action = actions[event.key.toLowerCase()];
    if (
      !action ||
      !player.current ||
      event.ctrlKey ||
      event.metaKey ||
      event.altKey ||
      target?.closest(INTERACTIVE)
    ) {
      return;
    }
    event.preventDefault();
    action();
  }

  onMounted(() => document.addEventListener('keydown', onKeydown));
  onBeforeUnmount(() => document.removeEventListener('keydown', onKeydown));
}
