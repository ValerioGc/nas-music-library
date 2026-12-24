<script setup lang="ts">

import { OPTIONAL_COLUMNS } from '@/composables/usePreferences';
import { useI18n } from '@/i18n';
import type { SortColumn, SortState, ViewMode } from '@/types/library';

import IconButton from '@/components/common/IconButton.vue';
import collapseIcon from '@/assets/icons/collapse.svg?url';
import expandIcon from '@/assets/icons/expand.svg?url';
import gridIcon from '@/assets/icons/grid.svg?url';
import listIcon from '@/assets/icons/list.svg?url';

const COLUMNS: SortColumn[] = ['title', ...OPTIONAL_COLUMNS];

/** `sortable` is false where the headings of the list already set the order. */
defineProps<{ sort: SortState | null; sortable: boolean }>();
const emit = defineEmits<{ sort: [sort: SortState] }>();

const view = defineModel<ViewMode>('view', { required: true });

const { t } = useI18n();

function changeColumn(event: Event, direction: SortState['direction']) {
  emit('sort', { column: (event.target as HTMLSelectElement).value as SortColumn, direction });
}

</script>

<template>
  <div class="listing_controls">
    <template v-if="sortable">
      <label class="listing_sort">
        <span class="listing_label">{{ t.sortBy }}</span>
        <select
          :value="sort?.column"
          data-testid="sort_column"
          @change="changeColumn($event, sort?.direction ?? 'asc')"
        >
          <option v-for="column in COLUMNS" :key="column" :value="column">
            {{ t.columns[column] }}
          </option>
        </select>
      </label>
      <IconButton
        v-if="sort"
        :icon="sort.direction === 'asc' ? expandIcon : collapseIcon"
        :label="t.sortDirection[sort.direction]"
        data-testid="sort_direction"
        @click="emit('sort', { ...sort, direction: sort.direction === 'asc' ? 'desc' : 'asc' })"
      />
    </template>

    <div class="listing_view" role="group" :aria-label="t.view.label">
      <IconButton
        :icon="listIcon"
        :label="t.view.list"
        :pressed="view === 'list'"
        data-testid="view_list"
        @click="view = 'list'"
      />
      <IconButton
        :icon="gridIcon"
        :label="t.view.grid"
        :pressed="view === 'grid'"
        data-testid="view_grid"
        @click="view = 'grid'"
      />
    </div>
  </div>
</template>

<style scoped lang="scss">

.listing_controls,
.listing_sort {
  @extend %fx_row_center;
  gap: 8px;
}

.listing_sort {
  flex: 1;

  select {
    @extend %field_control;
    flex: 1;
    width: auto;
    min-width: 0;
  }
}

.listing_label {
  color: var(--nas-muted);
  font-size: 13px;
  white-space: nowrap;
}

.listing_view {
  display: flex;
}

</style>
