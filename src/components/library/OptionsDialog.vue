<script setup lang="ts">

import { useI18n } from '@/i18n';
import type { SortState, TrackFilter, ViewMode } from '@/types/library';

import CommonModal from '@/components/common/CommonModal.vue';
import CoverSizeSelect from '@/components/library/CoverSizeSelect.vue';
import FilterSelect from '@/components/library/FilterSelect.vue';
import ListingControls from '@/components/library/ListingControls.vue';

/** What the toolbar and the header hold on a wide window. */
defineProps<{ listing: boolean; sort: SortState | null; adding: boolean }>();

const emit = defineEmits<{
  sort: [sort: SortState];
  select: [];
  duplicates: [];
  folder: [];
  files: [];
  close: [];
}>();

const filter = defineModel<TrackFilter>('filter', { required: true });
const view = defineModel<ViewMode>('view', { required: true });

const { t } = useI18n();

</script>

<template>
  <CommonModal
    class="options_modal"
    :class="{ is_listing: listing }"
    :title="t.options"
    @close="emit('close')"
  >
    <div class="options">
      <ListingControls
        v-if="listing"
        v-model:view="view"
        sortable
        :sort="sort"
        @sort="emit('sort', $event)"
      />
      <CoverSizeSelect v-if="!listing || view === 'grid'" />
      <FilterSelect v-model="filter" />

      <button
        v-if="listing && view === 'list'"
        type="button"
        class="app_button"
        data-testid="select_tracks"
        @click="emit('select')"
      >
        {{ t.selectTracks }}
      </button>
      <button
        type="button"
        class="app_button"
        data-testid="open_duplicates"
        @click="emit('duplicates')"
      >
        {{ t.duplicates.title }}
      </button>
      <button
        type="button"
        class="app_button"
        :disabled="adding"
        data-testid="add_folder"
        @click="emit('folder')"
      >
        {{ t.addFolder }}
      </button>
      <button
        type="button"
        class="app_button"
        :disabled="adding"
        data-testid="add_files"
        @click="emit('files')"
      >
        {{ t.addFiles }}
      </button>
    </div>
  </CommonModal>
</template>

<style scoped lang="scss">

.options_modal {
  --nas-modal-height: 360px;

  // Tracks can also be sorted and selected.
  &.is_listing {
    --nas-modal-height: 414px;
  }
}

.options {
  display: grid;
  gap: 12px;

  :deep(.select_field span) {
    min-width: 72px;
  }
}

</style>
