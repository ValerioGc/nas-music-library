<script setup lang="ts">

import { useI18n } from '@/i18n';
import type { SortState, ViewMode } from '@/types/library';

import IconButton from '@/components/common/IconButton.vue';
import ListingControls from '@/components/library/ListingControls.vue';
import duplicatesIcon from '@/assets/icons/duplicates.svg?url';

/**
 * `listing` is false where groups are shown, which have a single order and view. `compact` leaves
 * only the search, as the rest is in the options.
 */
defineProps<{ listing: boolean; sort: SortState | null; compact: boolean }>();
const emit = defineEmits<{ sort: [sort: SortState]; duplicates: [] }>();

const query = defineModel<string>('query', { required: true });
const incomplete = defineModel<boolean>('incomplete', { required: true });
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
      <button
        type="button"
        class="app_button app_button--small"
        :aria-pressed="incomplete"
        data-testid="filter_incomplete"
        @click="incomplete = !incomplete"
      >
        {{ t.incomplete }}
      </button>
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
  flex: 1 1 220px;
  width: auto;
}

</style>
