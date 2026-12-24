import { beforeEach } from 'vitest';
import { stubDialog } from './helpers/dialog';
import { setMobile } from './helpers/viewport';

/** jsdom lays nothing out, so there is no size to observe. */
class IdleResizeObserver implements ResizeObserver {
  observe() {}

  unobserve() {}

  disconnect() {}
}

stubDialog();
window.ResizeObserver = IdleResizeObserver;
beforeEach(() => setMobile(false));
