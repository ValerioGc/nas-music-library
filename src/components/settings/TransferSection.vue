<script setup lang="ts">

import { ref } from 'vue';
import { useAction } from '@/composables/useAction';
import { useI18n } from '@/i18n';
import { downloadText } from '@/services/download';
import { exportLibrary } from '@/services/libraryApi';
import { fill } from '@/services/text';
import { trackList, type TrackListFormat } from '@/services/trackList';
import { sortTracks } from '@/services/tracks';
import { useLibraryStore } from '@/stores/libraryStore';
import type { ImportMode } from '@/types/library';

import SettingsSection from '@/components/settings/SettingsSection.vue';

const TYPES: Record<TrackListFormat, string> = { csv: 'text/csv', txt: 'text/plain' };

const { t } = useI18n();
const library = useLibraryStore();
const { busy, message, run } = useAction();

const input = ref<HTMLInputElement | null>(null);
const importing = ref<{ name: string; content: string } | null>(null);

const baseName = () => library.library?.name ?? t.value.library;

const exportAll = () =>
  run(async () => {
    if (library.libraryId !== null) {
      const content = JSON.stringify(await exportLibrary(library.libraryId), null, 2);
      downloadText(`${baseName()}.json`, content, 'application/json');
    }
  });

function exportList(format: TrackListFormat) {
  const tracks = sortTracks(library.tracks, { column: 'title', direction: 'asc' });
  const content = trackList(format, tracks, t.value.columns, library.location);
  downloadText(`${baseName()}.${format}`, content, TYPES[format]);
}

async function choose(event: Event) {
  const field = event.target as HTMLInputElement;
  const file = field.files?.[0];
  if (file) {
    importing.value = { name: file.name, content: await file.text() };
  }
  field.value = '';
}

async function importWith(mode: ImportMode) {
  const content = importing.value?.content ?? '';
  importing.value = null;
  await run(() => library.importFrom(content, mode));
}

</script>

<template>
  <SettingsSection :title="t.preferences.transfer" :error="message">
    <div class="transfer">
      <button
        type="button"
        class="app_button"
        :disabled="busy"
        data-testid="export_library"
        @click="exportAll"
      >
        {{ t.preferences.export }}
      </button>
      <button
        type="button"
        class="app_button"
        :disabled="library.tracks.length === 0"
        data-testid="export_csv"
        @click="exportList('csv')"
      >
        {{ t.preferences.exportCsv }}
      </button>
      <button
        type="button"
        class="app_button"
        :disabled="library.tracks.length === 0"
        data-testid="export_txt"
        @click="exportList('txt')"
      >
        {{ t.preferences.exportTxt }}
      </button>
      <button type="button" class="app_button" :disabled="busy" @click="input?.click()">
        {{ t.preferences.import }}
      </button>
      <input
        ref="input"
        type="file"
        hidden
        :aria-label="t.preferences.import"
        accept=".json,application/json"
        data-testid="import_input"
        @change="choose"
      />
    </div>

    <div v-if="importing" class="transfer_confirm" role="group" data-testid="import_confirm">
      <strong>{{ fill(t.preferences.importTitle, { name: importing.name }) }}</strong>
      <p>{{ t.preferences.importMessage }}</p>
      <div class="transfer">
        <button type="button" class="app_button" @click="importing = null">{{ t.cancel }}</button>
        <button
          type="button"
          class="app_button"
          data-testid="import_replace"
          @click="importWith('replace')"
        >
          {{ t.preferences.replace }}
        </button>
        <button
          type="button"
          class="app_button app_button--primary"
          data-testid="import_merge"
          @click="importWith('merge')"
        >
          {{ t.preferences.merge }}
        </button>
      </div>
    </div>
  </SettingsSection>
</template>

<style scoped lang="scss">

.transfer {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.transfer_confirm {
  padding: 16px;
  border: 1px solid var(--nas-border);
  border-radius: 10px;
  background: var(--nas-sunken);

  p {
    margin: 6px 0 12px;
    color: var(--nas-muted);
    font-size: 14px;
  }
}

</style>
