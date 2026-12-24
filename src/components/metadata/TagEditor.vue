<script setup lang="ts">

import { computed, reactive, ref, useId } from 'vue';
import { useAction } from '@/composables/useAction';
import { useI18n } from '@/i18n';
import { writeCover, writeTags } from '@/services/libraryApi';
import { counted, fill } from '@/services/text';
import { groupKey, groupTracks } from '@/services/tracks';
import { useLibraryStore } from '@/stores/libraryStore';
import type { EditOutcome, TagChanges, Track } from '@/types/library';

import CommonModal from '@/components/common/CommonModal.vue';
import CoverField from '@/components/metadata/CoverField.vue';

type Field = 'title' | 'artist' | 'album' | 'year' | 'genre';

const MAX_LENGTH = 512;
const YEAR = /^[1-9]\d{3}$/;

const props = defineProps<{ tracks: Track[] }>();
const emit = defineEmits<{ close: [] }>();

const { locale, t } = useI18n();
const library = useLibraryStore();
const { busy, message, run } = useAction();

/** Value the tracks share, `null` when they differ. */
function shared(field: Field): string | null {
  const values = new Set(props.tracks.map((track) => String(track[field] ?? '')));
  return values.size === 1 ? [...values][0] : null;
}

const single = props.tracks.length === 1;
const fields: Field[] = single
  ? ['title', 'artist', 'album', 'year', 'genre']
  : ['artist', 'album', 'year', 'genre'];
const initial = Object.fromEntries(fields.map((field) => [field, shared(field)])) as Partial<
  Record<Field, string | null>
>;
const form = reactive(
  Object.fromEntries(fields.map((field) => [field, initial[field] ?? ''])) as Record<Field, string>,
);
const cover = ref<File | null | undefined>(undefined);
const wholeAlbum = ref(false);
const failures = ref<EditOutcome['failed']>([]);

const genreList = useId();
const genres = computed(() =>
  groupTracks(library.tracks, 'genres')
    .filter(({ key }) => key)
    .map(({ name }) => name),
);

const changed = computed(() => fields.filter((field) => form[field] !== (initial[field] ?? '')));
const invalid = computed(() => {
  if (single && !form.title.trim()) {
    return t.value.editor.emptyTitle;
  }
  const year = form.year.trim();
  return changed.value.includes('year') && year && !YEAR.test(year)
    ? t.value.editor.invalidYear
    : null;
});
/** Other tracks of the album, offered the same cover unless the edit moves the tracks elsewhere. */
const albumMates = computed(() => {
  const [album, ...others] = new Set(props.tracks.map((track) => groupKey(track, 'albums')));
  if (!cover.value || !album || others.length > 0 || changed.value.includes('album')) {
    return [];
  }
  const edited = new Set(props.tracks.map((track) => track.id));
  return library.tracks.filter(
    (track) => !edited.has(track.id) && !track.missing && groupKey(track, 'albums') === album,
  );
});
const unchanged = computed(() => changed.value.length === 0 && cover.value === undefined);

const failureText = computed(() => {
  if (failures.value.length === 0) {
    return null;
  }
  const errors: Record<string, string> = t.value.errors;
  const reason = errors[failures.value[0].error] ?? errors.internal;
  return `${counted(t.value.editor.failed, failures.value.length, locale.value)} ${reason}`;
});

function changes(): TagChanges {
  return Object.fromEntries(
    changed.value.map((field) => {
      const text = form[field].trim();
      return [field, field === 'year' && text ? Number(text) : text || null];
    }),
  );
}

/** Writes the tags and then the cover, leaving out the files the first step refused. */
async function write() {
  failures.value = [];
  let ids = props.tracks.map((track) => track.id);
  const mates = wholeAlbum.value ? albumMates.value.map((track) => track.id) : [];
  const keep = (outcome: EditOutcome) => {
    library.apply(outcome);
    failures.value = [...failures.value, ...outcome.failed];
    ids = outcome.updated.map((track) => track.id);
  };
  if (changed.value.length > 0) {
    keep(await writeTags(ids, changes()));
  }
  if (cover.value !== undefined && ids.length > 0) {
    keep(await writeCover([...ids, ...mates], cover.value));
  }
}

async function save() {
  if (!invalid.value && (await run(write)) && failures.value.length === 0) {
    emit('close');
  }
}

</script>

<template>
  <CommonModal :title="t.editor.title" :busy="busy" @close="emit('close')">
    <form id="tag_editor" class="editor" @submit.prevent="save">
      <p class="editor_note nas_selectable">
        {{ single ? library.location(tracks[0].path) : counted(t.selected, tracks.length, locale) }}
      </p>

      <CoverField v-model="cover" :tracks="tracks" :disabled="busy" />
      <label v-if="albumMates.length > 0" class="editor_album">
        <input v-model="wholeAlbum" type="checkbox" :disabled="busy" data-testid="whole_album" />
        {{ fill(t.editor.wholeAlbum, { count: tracks.length + albumMates.length }) }}
      </label>

      <label v-for="field in fields" :key="field" class="editor_field">
        {{ t.columns[field] }}
        <input
          v-model="form[field]"
          type="text"
          :inputmode="field === 'year' ? 'numeric' : undefined"
          :maxlength="field === 'year' ? 4 : MAX_LENGTH"
          :placeholder="initial[field] === null ? t.editor.mixed : undefined"
          :list="field === 'genre' ? genreList : undefined"
          :disabled="busy"
          :data-testid="`field_${field}`"
        />
      </label>
      <datalist :id="genreList">
        <option v-for="genre in genres" :key="genre" :value="genre"></option>
      </datalist>

      <p v-if="invalid" class="alert_error" role="alert">{{ invalid }}</p>
      <p v-if="message ?? failureText" class="alert_error" role="alert" data-testid="editor_error">
        {{ message ?? failureText }}
      </p>
    </form>

    <template #actions>
      <output class="editor_note editor_state">
        {{ busy ? t.editor.saving : t.editor.note }}
      </output>
      <button type="button" class="app_button" :disabled="busy" @click="emit('close')">
        {{ t.cancel }}
      </button>
      <button
        type="submit"
        form="tag_editor"
        class="app_button app_button--primary"
        :disabled="busy || unchanged || invalid !== null"
        data-testid="editor_save"
      >
        {{ t.save }}
      </button>
    </template>
  </CommonModal>
</template>

<style scoped lang="scss">

.editor {
  display: grid;
  gap: 16px;
}

.editor_note {
  margin: 0;
  overflow-wrap: anywhere;
  color: var(--nas-muted);
  font-size: 13px;
}

.editor_state {
  flex: 1;
  align-self: center;
}

.editor_album {
  @extend %fx_row_center;
  gap: 8px;

  input {
    accent-color: var(--accent);
  }
}

.editor_field {
  display: grid;
  gap: 6px;
  font-weight: 600;

  input {
    @extend %field_control;
    font-weight: 400;
  }
}

</style>
