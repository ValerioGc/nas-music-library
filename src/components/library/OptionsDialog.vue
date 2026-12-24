<script setup lang="ts">

import { useI18n } from '@/i18n';
import type { SortState, ViewMode } from '@/types/library';

import CommonModal from '@/components/common/CommonModal.vue';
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

const incomplete = defineModel<boolean>('incomplete', { required: true });
const view = defineModel<ViewMode>('view', { required: true });

const { t } = useI18n();

</script>

<template>
  <CommonModal class="options_modal" :title="t.options" @close="emit('close')">
    <div class="options">
      <ListingControls
        v-if="listing"
        v-model:view="view"
        sortable
        :sort="sort"
        @sort="emit('sort', $event)"
      />
      <label class="options_filter">
        <input v-model="incomplete" type="checkbox" data-testid="filter_incomplete" />
        {{ t.incomplete }}
      </label>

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
  --nas-modal-height: 420px;
}

.options {
  display: grid;
  gap: 12px;
}

.options_filter {
  @extend %fx_row_center;
  gap: 10px;
  min-height: 36px;

  input {
    accent-color: var(--accent);
  }
}

</style>
