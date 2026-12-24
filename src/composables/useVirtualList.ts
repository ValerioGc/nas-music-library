import { computed, onBeforeUnmount, ref, watch, type Ref } from 'vue';

/** Rows kept above and below the visible ones, so that fast scrolling shows no gap. */
const OVERSCAN = 8;

export interface VirtualRange {
  start: number;
  end: number;
}

/** Rows to render for a scroll position. */
export function visibleRange(
  count: number,
  rowHeight: number,
  height: number,
  scrollTop: number,
): VirtualRange {
  const furthest = Math.max(count * rowHeight - height, 0);
  const first = Math.floor(Math.min(Math.max(scrollTop, 0), furthest) / rowHeight);
  return {
    start: Math.max(0, first - OVERSCAN),
    end: Math.min(count, first + Math.ceil(height / rowHeight) + 1 + OVERSCAN),
  };
}

/** Renders only the rows in view of a scrolling element. */
export function useVirtualList(count: Ref<number>, rowHeight: Ref<number>) {
  const container = ref<HTMLElement | null>(null);
  const scrollTop = ref(0);
  const height = ref(0);
  const width = ref(0);

  function measure() {
    height.value = container.value?.clientHeight ?? 0;
    width.value = container.value?.clientWidth ?? 0;
  }

  const observer = new ResizeObserver(measure);
  watch(container, (element) => {
    observer.disconnect();
    if (element) {
      observer.observe(element);
      measure();
    }
  });
  onBeforeUnmount(() => observer.disconnect());

  // Scrolling moves by pixels and the range by rows. Kept as text, it changes only with the rows.
  const bounds = computed(() => {
    const { start, end } = visibleRange(
      count.value,
      rowHeight.value,
      height.value,
      scrollTop.value,
    );
    return `${start} ${end}`;
  });
  const range = computed<VirtualRange>(() => {
    const [start, end] = bounds.value.split(' ').map(Number);
    return { start, end };
  });

  return {
    container,
    width,
    range,
    offset: computed(() => range.value.start * rowHeight.value),
    total: computed(() => count.value * rowHeight.value),
    onScroll: () => {
      scrollTop.value = container.value?.scrollTop ?? 0;
    },
    scrollToTop: () => {
      if (container.value) {
        container.value.scrollTop = 0;
      }
      scrollTop.value = 0;
    },
  };
}
