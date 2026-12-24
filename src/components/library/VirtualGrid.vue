<script setup lang="ts" generic="T">

import { computed, ref, watch } from 'vue';
import { useVirtualList } from '@/composables/useVirtualList';

const props = defineProps<{ items: T[]; keyOf: (item: T) => string | number }>();

/** Narrowest card, and the height of what is written under its cover. */
const CARD_WIDTH = 168;
const CAPTION_HEIGHT = 60;
const GAP = 16;

const rowCount = ref(0);
const rowHeight = ref(CARD_WIDTH + CAPTION_HEIGHT + GAP);
const { container, width, range, offset, total, onScroll, scrollToTop } = useVirtualList(
  rowCount,
  rowHeight,
);

const perRow = computed(() => Math.max(1, Math.floor((width.value + GAP) / (CARD_WIDTH + GAP))));

watch(
  [() => props.items.length, perRow, width],
  () => {
    const card = (width.value + GAP) / perRow.value - GAP;
    rowCount.value = Math.ceil(props.items.length / perRow.value);
    rowHeight.value = Math.max(card, CARD_WIDTH) + CAPTION_HEIGHT + GAP;
  },
  { immediate: true },
);

const shown = computed(() =>
  props.items.slice(range.value.start * perRow.value, range.value.end * perRow.value),
);

defineExpose({ scrollToTop });

</script>

<template>
  <div ref="container" class="grid_scroll" @scroll.passive="onScroll">
    <div :style="{ height: `${total}px` }">
      <ul
        class="grid"
        :style="{
          transform: `translateY(${offset}px)`,
          gridTemplateColumns: `repeat(${perRow}, minmax(0, 1fr))`,
          gridAutoRows: `${rowHeight - GAP}px`,
          gap: `${GAP}px`,
        }"
      >
        <li v-for="item in shown" :key="keyOf(item)">
          <slot :item="item"></slot>
        </li>
      </ul>
    </div>
  </div>
</template>

<style scoped lang="scss">

.grid_scroll {
  height: 100%;
  overflow: auto;
}

.grid {
  @extend %reset_list;
  display: grid;

  li {
    min-width: 0;
  }
}

</style>
