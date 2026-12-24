import { describe, expect, it } from 'vitest';
import { visibleRange } from '@/composables/useVirtualList';

describe('visibleRange', () => {
  it('covers the rows in view and some around them', () => {
    expect(visibleRange(1000, 50, 500, 0)).toEqual({ start: 0, end: 19 });
    expect(visibleRange(1000, 50, 500, 5000)).toEqual({ start: 92, end: 119 });
  });

  it('stays within the list when it gets shorter', () => {
    expect(visibleRange(10, 50, 500, 9000)).toEqual({ start: 0, end: 10 });
    expect(visibleRange(0, 50, 500, 100)).toEqual({ start: 0, end: 0 });
  });
});
