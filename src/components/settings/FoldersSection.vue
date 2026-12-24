<script setup lang="ts">

import { computed, ref } from 'vue';
import { NasConfirmDialog } from '@valeriogc/nas-base-app';
import { useAction } from '@/composables/useAction';
import { useAddMusic } from '@/composables/useAddMusic';
import { useI18n } from '@/i18n';
import { fill } from '@/services/text';
import { useLibraryStore } from '@/stores/libraryStore';

import IconButton from '@/components/common/IconButton.vue';
import SettingsSection from '@/components/settings/SettingsSection.vue';
import trashIcon from '@/assets/icons/trash.svg?url';

const { t } = useI18n();
const library = useLibraryStore();
const { busy, message, run } = useAction();
const { busy: adding, message: addError, addFolder } = useAddMusic();

const removing = ref<string | null>(null);
const folders = computed(() => library.library?.folders ?? []);

async function remove(path: string) {
  await run(() => library.removeFolder(path));
  removing.value = null;
}

</script>

<template>
  <SettingsSection :title="t.preferences.folders" :error="message ?? addError">
    <p v-if="folders.length === 0" class="no_folders">{{ t.preferences.noFolders }}</p>
    <ul v-else class="folders">
      <li v-for="folder in folders" :key="folder" data-testid="followed_folder">
        <span class="folder_path nas_selectable">{{ library.location(folder) }}</span>
        <small v-if="library.status.offline.includes(folder)" class="tone_text_warning">
          {{ t.preferences.offline }}
        </small>
        <IconButton
          :icon="trashIcon"
          :label="fill(t.preferences.removeFolder, { name: library.location(folder) })"
          :disabled="busy"
          data-testid="folder_remove"
          @click="removing = folder"
        />
      </li>
    </ul>

    <div class="folder_actions">
      <button
        type="button"
        class="app_button"
        :disabled="adding"
        data-testid="folder_add"
        @click="addFolder"
      >
        {{ t.addFolder }}
      </button>
      <button
        type="button"
        class="app_button"
        :disabled="busy || library.status.scanning"
        data-testid="library_scan"
        @click="run(library.scan)"
      >
        {{ t.preferences.scan }}
      </button>
    </div>

    <NasConfirmDialog
      v-if="removing"
      :title="t.preferences.removeFolderTitle"
      :message="fill(t.preferences.removeFolderMessage, { name: library.location(removing) })"
      :cancel-label="t.cancel"
      :confirm-label="t.remove"
      :busy="busy"
      confirm-testid="folder_remove_confirm"
      @cancel="removing = null"
      @confirm="remove(removing)"
    />
  </SettingsSection>
</template>

<style scoped lang="scss">

.no_folders {
  margin: 0;
  color: var(--nas-muted);
}

.folders {
  @extend %reset_list;

  li {
    @extend %fx_row_center;
    gap: 12px;
    min-height: 44px;
    border-bottom: 1px solid var(--nas-border);
  }
}

.folder_path {
  flex: 1;
  min-width: 0;
  overflow-wrap: anywhere;
}

.folder_actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

</style>
