import { onBeforeUnmount, ref } from 'vue';

/** Same width as `$nas_mobile_breakpoint`, under which the shared layout moves the menu on top. */
const MOBILE = '(max-width: 760px)';

/** Tells whether the window is as narrow as a phone, where the interface has its own layout. */
export function useMobileViewport() {
  const query = window.matchMedia(MOBILE);
  const isMobile = ref(query.matches);

  const sync = () => {
    isMobile.value = query.matches;
  };

  query.addEventListener('change', sync);
  onBeforeUnmount(() => query.removeEventListener('change', sync));

  return { isMobile };
}
