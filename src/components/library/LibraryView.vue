<script setup lang="ts">

import { computed, ref, useTemplateRef, watch } from 'vue';
import {
  NasConfirmDialog,
  NasEmptyState,
  NasLoading,
  NasPageHeader,
} from '@valeriogc/nas-base-app';
import { useAction } from '@/composables/useAction';
import { useAddMusic } from '@/composables/useAddMusic';
import { usePreferences } from '@/composables/usePreferences';
import { useI18n } from '@/i18n';
import { counted, fill } from '@/services/text';
import {
  coverOf,
  filterTracks,
  formatTotal,
  groupTracks,
  isIncomplete,
  sortAlbum,
  sortTracks,
} from '@/services/tracks';
import { useLibraryStore } from '@/stores/libraryStore';
import { usePlayerStore } from '@/stores/playerStore';
import type { SectionCode, SortColumn, SortState, Track, TrackGroup } from '@/types/library';

import IconButton from '@/components/common/IconButton.vue';
import CoverCard from '@/components/library/CoverCard.vue';
import DuplicatesDialog from '@/components/library/DuplicatesDialog.vue';
import LibraryNotice from '@/components/library/LibraryNotice.vue';
import LibraryToolbar from '@/components/library/LibraryToolbar.vue';
import SelectionBar from '@/components/library/SelectionBar.vue';
import TrackTable from '@/components/library/TrackTable.vue';
import VirtualGrid from '@/components/library/VirtualGrid.vue';
import TagEditor from '@/components/metadata/TagEditor.vue';
import backIcon from '@/assets/icons/back.svg?url';
import shuffleIcon from '@/assets/icons/shuffle.svg?url';
import tracksIcon from '@/assets/icons/tracks.svg?url';

const props = defineProps<{ section: SectionCode }>();

/** Key of the open group, `null` where all of them are listed. */
const openGroup = defineModel<string | null>('group', { required: true });

const { locale, t } = useI18n();
const library = useLibraryStore();
const player = usePlayerStore();
const { preferences } = usePreferences();
const { busy: adding, message: addError, addFolder, addFiles } = useAddMusic();
const { busy: removing, message: removeError, run: runRemoval } = useAction();

const query = ref('');
const incomplete = ref(false);
/** Order asked for in the open album, which starts as the record is. */
const albumSort = ref<SortState | null>(null);
const selected = ref(new Set<number>());
const editing = ref<Track[]>([]);
const confirmingRemoval = ref(false);
const duplicatesOpen = ref(false);
const listing = useTemplateRef<{ scrollToTop: () => void }>('listing');

const matching = computed(() =>
  filterTracks(library.tracks, query.value).filter(
    (track) => !incomplete.value || isIncomplete(track),
  ),
);
const groups = computed<TrackGroup[]>(() =>
  props.section === 'tracks' ? [] : groupTracks(matching.value, props.section),
);
const group = computed(() => groups.value.find((item) => item.key === openGroup.value) ?? null);
const showsGroups = computed(() => props.section !== 'tracks' && group.value === null);

const inAlbum = computed(() => props.section === 'albums' && group.value !== null);
const sort = computed(() => (inAlbum.value ? albumSort.value : preferences.value.sort));
const tracks = computed(() => {
  const source = group.value?.tracks ?? matching.value;
  return sort.value ? sortTracks(source, sort.value) : sortAlbum(source);
});

const chosen = computed(() => tracks.value.filter((track) => selected.value.has(track.id)));

const nameOf = (item: TrackGroup) =>
  item.name || (props.section === 'tracks' ? '' : t.value.unknown[props.section]);
const heading = computed(() =>
  group.value ? nameOf(group.value) : t.value.sections[props.section],
);
const summary = computed(() =>
  [
    group.value?.detail,
    counted(t.value.trackCount, tracks.value.length, locale.value),
    formatTotal(tracks.value),
  ]
    .filter(Boolean)
    .join(' · '),
);
const problem = computed(() => {
  const errors: Record<string, string> = t.value.errors;
  const failure = library.error && (errors[library.error] ?? errors.internal);
  return addError.value ?? removeError.value ?? failure;
});

watch([() => props.section, openGroup, () => library.libraryId], () => {
  selected.value = new Set();
  albumSort.value = null;
  // The player opens a group whatever the search says.
  if (openGroup.value !== null && !group.value) {
    query.value = '';
    incomplete.value = false;
  }
});
watch([query, incomplete, sort], () => listing.value?.scrollToTop());
// An edit or a search can leave the open group without tracks.
watch(group, (current) => {
  if (!current && !library.loading) {
    openGroup.value = null;
  }
});

function detailOf(item: TrackGroup): string {
  return item.detail ?? counted(t.value.trackCount, item.tracks.length, locale.value);
}

function open(item: TrackGroup) {
  query.value = '';
  openGroup.value = item.key;
}

function applySort(next: SortState) {
  if (inAlbum.value) {
    albumSort.value = next;
  } else {
    preferences.value.sort = next;
  }
}

function sortBy(column: SortColumn) {
  const descending = sort.value?.column === column && sort.value.direction === 'asc';
  applySort({ column, direction: descending ? 'desc' : 'asc' });
}

async function removeChosen() {
  const ids = chosen.value.map((track) => track.id);
  await runRemoval(() => library.removeTracks(ids));
  confirmingRemoval.value = false;
  selected.value = new Set();
}

function closeEditor() {
  editing.value = [];
  selected.value = new Set();
}

</script>

<template>
  <div class="library">
    <NasPageHeader
      class="library_header"
      :title="heading"
      :overview="library.library?.name"
      :subtitle="library.tracks.length > 0 ? summary : undefined"
    >
      <template #actions>
        <button
          v-if="group"
          type="button"
          class="app_button"
          data-testid="group_back"
          @click="openGroup = null"
        >
          <img class="app_icon" :src="backIcon" alt="" />
          {{ t.back }}
        </button>
        <template v-if="tracks.length > 0">
          <button
            type="button"
            class="app_button app_button--primary"
            data-testid="play_all"
            @click="player.playFrom(tracks)"
          >
            {{ t.play }}
          </button>
          <IconButton
            :icon="shuffleIcon"
            :label="t.shuffle"
            data-testid="shuffle_all"
            @click="player.playShuffled(tracks)"
          />
        </template>
        <template v-if="!group && library.tracks.length > 0">
          <button
            type="button"
            class="app_button"
            :disabled="adding"
            data-testid="add_folder"
            @click="addFolder"
          >
            {{ t.addFolder }}
          </button>
          <button
            type="button"
            class="app_button"
            :disabled="adding"
            data-testid="add_files"
            @click="addFiles"
          >
            {{ t.addFiles }}
          </button>
        </template>
      </template>
    </NasPageHeader>

    <LibraryToolbar
      v-if="library.tracks.length > 0"
      v-model:query="query"
      v-model:incomplete="incomplete"
      v-model:view="preferences.view"
      :listing="!showsGroups"
      :sort="sort"
      @sort="applySort"
      @duplicates="duplicatesOpen = true"
    />
    <LibraryNotice :status="library.status" :error="problem" />
    <SelectionBar
      v-if="chosen.length > 0"
      :count="chosen.length"
      :editable="chosen.every((track) => !track.missing)"
      :removable="chosen.every((track) => track.manual)"
      @play="player.playFrom(chosen)"
      @edit="editing = chosen"
      @remove="confirmingRemoval = true"
      @clear="selected = new Set()"
    />

    <div class="library_content">
      <NasLoading v-if="library.loading" :label="t.loading" />

      <NasEmptyState
        v-else-if="library.libraryId === null"
        :title="t.loadError"
        :svg="tracksIcon"
        data-testid="library_unavailable"
      >
        <template #actions>
          <button
            type="button"
            class="app_button app_button--primary"
            data-testid="library_retry"
            @click="library.start(preferences.libraryId)"
          >
            {{ t.retry }}
          </button>
        </template>
      </NasEmptyState>

      <NasEmptyState
        v-else-if="library.tracks.length === 0"
        :title="t.empty.title"
        :description="t.empty.description"
        :svg="tracksIcon"
        data-testid="library_empty"
      >
        <template #actions>
          <button
            type="button"
            class="app_button app_button--primary"
            :disabled="adding"
            data-testid="add_folder"
            @click="addFolder"
          >
            {{ t.addFolder }}
          </button>
          <button
            type="button"
            class="app_button"
            :disabled="adding"
            data-testid="add_files"
            @click="addFiles"
          >
            {{ t.addFiles }}
          </button>
        </template>
      </NasEmptyState>

      <NasEmptyState
        v-else-if="matching.length === 0"
        :title="t.empty.results"
        :description="t.empty.resultsDescription"
        :svg="tracksIcon"
        data-testid="no_results"
      />

      <VirtualGrid
        v-else-if="showsGroups"
        ref="listing"
        v-slot="{ item }"
        :key="section"
        :items="groups"
        :key-of="(item) => item.key"
      >
        <CoverCard
          :track="coverOf(item.tracks)"
          :title="nameOf(item)"
          :detail="detailOf(item)"
          @open="open(item)"
        />
      </VirtualGrid>

      <TrackTable
        v-else-if="preferences.view === 'list'"
        ref="listing"
        :tracks="tracks"
        :columns="preferences.columns"
        :sort="sort"
        :selected="selected"
        @play="player.playFrom(tracks, $event)"
        @edit="editing = [$event]"
        @sort="sortBy"
        @select="selected = $event"
      />

      <VirtualGrid
        v-else
        ref="listing"
        v-slot="{ item }"
        :items="tracks"
        :key-of="(item) => item.id"
      >
        <CoverCard
          :track="item"
          :title="item.title"
          :detail="item.artist ?? t.unknown.artists"
          :label="fill(t.playTrack, { title: item.title })"
          :active="player.current?.id === item.id"
          @open="player.playFrom(tracks, item)"
        />
      </VirtualGrid>
    </div>

    <TagEditor v-if="editing.length > 0" :tracks="editing" @close="closeEditor" />
    <DuplicatesDialog v-if="duplicatesOpen" @close="duplicatesOpen = false" />
    <NasConfirmDialog
      v-if="confirmingRemoval"
      :title="t.removeDialog.title"
      :message="t.removeDialog.message"
      :cancel-label="t.cancel"
      :confirm-label="t.remove"
      :busy="removing"
      confirm-testid="confirm_removal"
      @cancel="confirmingRemoval = false"
      @confirm="removeChosen"
    />
  </div>
</template>

<style scoped lang="scss">

.library {
  @extend %fx_column;
  gap: 14px;
  height: 100%;
  min-height: 0;
  padding: 24px 28px 0;
}

.library_header {
  margin: 0;
}

.library_content {
  flex: 1;
  min-height: 0;
}

@media (max-width: $nas_mobile_breakpoint) {
  .library {
    padding: 16px 16px 0;
  }

  .library_header {
    flex-direction: column;

    :deep(.header_actions) {
      flex-flow: row wrap;
    }
  }
}

</style>
