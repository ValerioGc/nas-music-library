<script setup lang="ts">

import { useI18n } from '@/i18n';
import type { SortState, TrackFilter, ViewMode } from '@/types/library';

import IconButton from '@/components/common/IconButton.vue';
import CoverSizeSelect from '@/components/library/CoverSizeSelect.vue';
import FilterSelect from '@/components/library/FilterSelect.vue';
import ListingControls from '@/components/library/ListingControls.vue';
import duplicatesIcon from '@/assets/icons/duplicates.svg?url';

/**
 * `listing` is false where groups are shown, which have a single order and always show covers. `compact` leaves
 * only the search, as the rest is in the options.
 */
defineProps<{ listing: boolean; sort: SortState | null; compact: boolean }>();
const emit = defineEmits<{ sort: [sort: SortState]; duplicates: [] }>();

const query = defineModel<string>('query', { required: true });
const filter = defineModel<TrackFilter>('filter', { required: true });
const view = defineModel<ViewMode>('view', { required: true });

const { t } = useI18n();

</script>

<template>
  <div class="toolbar">
    <input
      v-model="query"
      type="search"
      class="toolbar_search"
      :aria-label="t.search"
      :placeholder="t.search"
      data-testid="library_search"
    />

    <template v-if="!compact">
      <FilterSelect v-model="filter" class="toolbar_filter" />
      <CoverSizeSelect v-if="!listing || view === 'grid'" />
      <ListingControls
        v-if="listing"
        v-model:view="view"
        :sort="sort"
        :sortable="view === 'grid'"
        @sort="emit('sort', $event)"
      />
      <IconButton
        :icon="duplicatesIcon"
        :label="t.duplicates.title"
        data-testid="open_duplicates"
        @click="emit('duplicates')"
      />
    </template>
  </div>
</template>

<style scoped lang="scss">

.toolbar {
  @extend %fx_row_center;
  flex-wrap: wrap;
  gap: 8px;
}

.toolbar_search {
  @extend %field_control;
  flex: 1 1 150px;
  width: auto;
}

// The choices already tell what they are, so the room goes to the search.
.toolbar_filter {
  width: 160px;

  :deep(span) {
    display: none;
  }
}

</style>
