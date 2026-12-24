<script setup lang="ts">

import { ref, watch } from 'vue';
import { NasConfirmDialog } from '@valeriogc/nas-base-app';
import { useAction } from '@/composables/useAction';
import { useI18n } from '@/i18n';
import { fill } from '@/services/text';
import { useLibraryStore } from '@/stores/libraryStore';

import SettingsSection from '@/components/settings/SettingsSection.vue';

const MAX_NAME = 60;

const { t } = useI18n();
const library = useLibraryStore();
const { busy, message, run } = useAction();

const name = ref('');
const newName = ref('');
const deleting = ref(false);

watch(
  () => library.library?.name,
  (current) => {
    name.value = current ?? '';
  },
  { immediate: true },
);

async function create() {
  if (await run(() => library.create(newName.value))) {
    newName.value = '';
  }
}

async function remove() {
  await run(library.remove);
  deleting.value = false;
}

</script>

<template>
  <SettingsSection :title="t.preferences.libraries" :error="message">
    <form class="library_form" @submit.prevent="run(() => library.rename(name))">
      <label>
        {{ t.preferences.active }}
        <input
          v-model="name"
          type="text"
          required
          :maxlength="MAX_NAME"
          :disabled="busy"
          data-testid="library_name"
        />
      </label>
      <button
        type="submit"
        class="app_button"
        :disabled="busy || !name.trim() || name.trim() === library.library?.name"
        data-testid="library_rename"
      >
        {{ t.preferences.rename }}
      </button>
      <button
        type="button"
        class="app_button"
        :disabled="busy || library.libraries.length < 2"
        data-testid="library_delete"
        @click="deleting = true"
      >
        {{ t.preferences.delete }}
      </button>
    </form>

    <form class="library_form" @submit.prevent="create">
      <label>
        {{ t.preferences.newLibrary }}
        <input
          v-model="newName"
          type="text"
          required
          :maxlength="MAX_NAME"
          :placeholder="t.preferences.name"
          :disabled="busy"
          data-testid="library_new_name"
        />
      </label>
      <button
        type="submit"
        class="app_button"
        :disabled="busy || !newName.trim()"
        data-testid="library_create"
      >
        {{ t.preferences.create }}
      </button>
    </form>

    <NasConfirmDialog
      v-if="deleting"
      :title="fill(t.preferences.deleteTitle, { name: library.library?.name ?? '' })"
      :message="t.preferences.deleteMessage"
      :cancel-label="t.cancel"
      :confirm-label="t.preferences.delete"
      :busy="busy"
      confirm-testid="library_delete_confirm"
      @cancel="deleting = false"
      @confirm="remove"
    />
  </SettingsSection>
</template>

<style scoped lang="scss">

.library_form {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  gap: 8px;

  label {
    display: grid;
    flex: 1 1 200px;
    gap: 6px;
    color: var(--nas-muted);
    font-size: 13px;
  }

  input {
    @extend %field_control;
  }
}

</style>
