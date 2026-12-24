<script setup lang="ts">

import { OPTIONAL_COLUMNS } from '@/composables/usePreferences';
import { useI18n } from '@/i18n';
import type { SortColumn, SortState, ViewMode } from '@/types/library';

import IconButton from '@/components/common/IconButton.vue';
import collapseIcon from '@/assets/icons/collapse.svg?url';
import duplicatesIcon from '@/assets/icons/duplicates.svg?url';
import expandIcon from '@/assets/icons/expand.svg?url';
import gridIcon from '@/assets/icons/grid.svg?url';
import listIcon from '@/assets/icons/list.svg?url';

const COLUMNS: SortColumn[] = ['title', ...OPTIONAL_COLUMNS];

/** `listing` is false where groups are shown, which have a single order and view. */
defineProps<{ listing: boolean; sort: SortState | null }>();
const emit = defineEmits<{ sort: [sort: SortState]; duplicates: [] }>();

const query = defineModel<string>('query', { required: true });
const incomplete = defineModel<boolean>('incomplete', { required: true });
const view = defineModel<ViewMode>('view', { required: true });

const { t } = useI18n();

function changeColumn(event: Event, direction: SortState['direction']) {
  emit('sort', { column: (event.target as HTMLSelectElement).value as SortColumn, direction });
}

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

    <button
      type="button"
      class="app_button app_button--small"
      :aria-pressed="incomplete"
      data-testid="filter_incomplete"
      @click="incomplete = !incomplete"
    >
      {{ t.incomplete }}
    </button>

    <template v-if="listing">
      <label v-if="view === 'grid'" class="toolbar_sort">
        <span class="toolbar_label">{{ t.sortBy }}</span>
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
        v-if="view === 'grid' && sort"
        :icon="sort.direction === 'asc' ? expandIcon : collapseIcon"
        :label="t.sortDirection[sort.direction]"
        data-testid="sort_direction"
        @click="emit('sort', { ...sort, direction: sort.direction === 'asc' ? 'desc' : 'asc' })"
      />

      <div class="toolbar_view" role="group" :aria-label="t.view.label">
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
    </template>

    <IconButton
      :icon="duplicatesIcon"
      :label="t.duplicates.title"
      data-testid="open_duplicates"
      @click="emit('duplicates')"
    />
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

.toolbar_sort {
  @extend %fx_row_center;
  gap: 8px;

  select {
    @extend %field_control;
    width: auto;
  }
}

.toolbar_label {
  color: var(--nas-muted);
  font-size: 13px;
}

.toolbar_view {
  display: flex;
}

</style>
