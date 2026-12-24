import { stubDialog } from './helpers/dialog';

/** jsdom lays nothing out, so there is no size to observe. */
class IdleResizeObserver implements ResizeObserver {
  observe() {}

  unobserve() {}

  disconnect() {}
}

stubDialog();
window.ResizeObserver = IdleResizeObserver;
