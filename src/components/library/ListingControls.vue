<script setup lang="ts">

import { computed } from 'vue';
import { OPTIONAL_COLUMNS } from '@/composables/usePreferences';
import { useI18n } from '@/i18n';
import type { SortColumn, SortState, ViewMode } from '@/types/library';

import IconButton from '@/components/common/IconButton.vue';
import SelectField from '@/components/common/SelectField.vue';
import collapseIcon from '@/assets/icons/collapse.svg?url';
import expandIcon from '@/assets/icons/expand.svg?url';
import gridIcon from '@/assets/icons/grid.svg?url';
import listIcon from '@/assets/icons/list.svg?url';

const COLUMNS: SortColumn[] = ['title', ...OPTIONAL_COLUMNS];

/** `sortable` is false where the headings of the list already set the order. */
const props = defineProps<{ sort: SortState | null; sortable: boolean }>();
const emit = defineEmits<{ sort: [sort: SortState] }>();

const view = defineModel<ViewMode>('view', { required: true });

const { t } = useI18n();

const columns = computed(() => COLUMNS.map((value) => ({ value, label: t.value.columns[value] })));

function changeColumn(column: SortColumn | undefined) {
  if (column) {
    emit('sort', { column, direction: props.sort?.direction ?? 'asc' });
  }
}

</script>

<template>
  <div class="listing_controls">
    <template v-if="sortable">
      <SelectField
        class="listing_sort"
        :model-value="sort?.column"
        :label="t.sortBy"
        :options="columns"
        testid="sort_column"
        @update:model-value="changeColumn"
      />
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

.listing_controls {
  @extend %fx_row_center;
  gap: 8px;
}

.listing_sort {
  flex: 1;
}

.listing_view {
  display: flex;
}

</style>
