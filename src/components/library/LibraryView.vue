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
import { useMobileViewport } from '@/composables/useMobileViewport';
import { usePreferences } from '@/composables/usePreferences';
import { useI18n } from '@/i18n';
import { counted, fill } from '@/services/text';
import {
  coverOf,
  filterTracks,
  formatTotal,
  groupTracks,
  passesFilter,
  sortAlbum,
  sortTracks,
} from '@/services/tracks';
import { useLibraryStore } from '@/stores/libraryStore';
import { usePlayerStore } from '@/stores/playerStore';
import type {
  SectionCode,
  SortColumn,
  SortState,
  Track,
  TrackFilter,
  TrackGroup,
} from '@/types/library';

import IconButton from '@/components/common/IconButton.vue';
import CoverCard from '@/components/library/CoverCard.vue';
import DuplicatesDialog from '@/components/library/DuplicatesDialog.vue';
import LibraryNotice from '@/components/library/LibraryNotice.vue';
import LibraryToolbar from '@/components/library/LibraryToolbar.vue';
import MobileHeader from '@/components/library/MobileHeader.vue';
import OptionsDialog from '@/components/library/OptionsDialog.vue';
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
const { isMobile } = useMobileViewport();
const { busy: adding, message: addError, addFolder, addFiles } = useAddMusic();
const { busy: removing, message: removeError, run: runRemoval } = useAction();

const query = ref('');
const filter = ref<TrackFilter>('all');
/** Order asked for in the open album, which starts as the record is. */
const albumSort = ref<SortState | null>(null);
const selected = ref(new Set<number>());
const editing = ref<Track[]>([]);
/** Tracks to remove, once it is confirmed. */
const leaving = ref<Track[]>([]);
const duplicatesOpen = ref(false);
const optionsOpen = ref(false);
/** Selection asked for in the options, before any track is chosen. */
const choosing = ref(false);
const listing = useTemplateRef<{ scrollToTop: () => void }>('listing');

const matching = computed(() =>
  filterTracks(library.tracks, query.value).filter((track) => passesFilter(track, filter.value)),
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
const allChosen = computed(
  () => tracks.value.length > 0 && chosen.value.length === tracks.value.length,
);
const selecting = computed(() => choosing.value || chosen.value.length > 0);
/** A file just added is out of reach until the scan reads it. */
const unreachable = computed(() =>
  library.status.scanning
    ? []
    : library.tracks.filter((track) => track.missing && library.isRemovable(track)),
);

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
/** The tab already names the section on a phone, so the heading counts what it holds. */
const mobileHeading = computed(() => {
  if (group.value) {
    return { title: heading.value, subtitle: summary.value };
  }
  const total = counted(t.value.trackCount, tracks.value.length, locale.value);
  const narrowed = filter.value === 'all' ? [] : [t.value.filters[filter.value]];
  if (props.section === 'tracks') {
    return { title: total, subtitle: [...narrowed, formatTotal(tracks.value)].join(' · ') };
  }
  return {
    title: counted(t.value.groupCount[props.section], groups.value.length, locale.value),
    subtitle: [...narrowed, total].join(' · '),
  };
});
const removalMessage = computed(() => {
  if (leaving.value.length > 0 && leaving.value.every((track) => track.missing)) {
    return t.value.removeDialog.unreachable;
  }
  return leaving.value.length === 1
    ? fill(t.value.removeDialog.single, { file: library.location(leaving.value[0].path) })
    : t.value.removeDialog.message;
});
const problem = computed(() => {
  const errors: Record<string, string> = t.value.errors;
  const failure = library.error && (errors[library.error] ?? errors.internal);
  return addError.value ?? removeError.value ?? failure;
});

function endSelection() {
  selected.value = new Set();
  choosing.value = false;
}

watch([() => props.section, openGroup, () => library.libraryId], () => {
  endSelection();
  albumSort.value = null;
  // The player opens a group whatever the search says.
  if (openGroup.value !== null && !group.value) {
    query.value = '';
    filter.value = 'all';
  }
});
watch([query, filter, sort, () => preferences.value.coverSize], () => listing.value?.scrollToTop());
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

async function removeLeaving() {
  const ids = leaving.value.map((track) => track.id);
  await runRemoval(() => library.removeTracks(ids));
  leaving.value = [];
  endSelection();
}

function closeEditor() {
  editing.value = [];
  endSelection();
}

function chooseAll() {
  selected.value = new Set(allChosen.value ? [] : tracks.value.map((track) => track.id));
  choosing.value = true;
}

/** Closes the options and goes on with the command chosen there. */
function fromOptions(command: () => unknown) {
  optionsOpen.value = false;
  command();
}

</script>

<template>
  <div class="library">
    <template v-if="isMobile">
      <MobileHeader
        v-if="library.tracks.length > 0 && !selecting"
        :title="mobileHeading.title"
        :subtitle="mobileHeading.subtitle"
        :inside="group !== null"
        :playable="tracks.length > 0"
        @back="openGroup = null"
        @play="player.playFrom(tracks)"
        @shuffle="player.playShuffled(tracks)"
        @options="optionsOpen = true"
      />
    </template>
    <NasPageHeader
      v-else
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
      v-if="library.tracks.length > 0 && !(isMobile && group)"
      v-model:query="query"
      v-model:filter="filter"
      v-model:view="preferences.view"
      class="library_toolbar"
      :compact="isMobile"
      :listing="!showsGroups"
      :sort="sort"
      @sort="applySort"
      @duplicates="duplicatesOpen = true"
    />
    <LibraryNotice
      :status="library.status"
      :error="problem"
      :unreachable="unreachable.length"
      @remove="leaving = unreachable"
    />
    <SelectionBar
      v-if="selecting"
      :count="chosen.length"
      :all="allChosen"
      :editable="chosen.length > 0 && chosen.every((track) => !track.missing)"
      :removable="chosen.length > 0 && chosen.every(library.isRemovable)"
      :compact="isMobile"
      @all="chooseAll"
      @play="player.playFrom(chosen)"
      @edit="editing = chosen"
      @remove="leaving = chosen"
      @clear="endSelection"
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
        :size="preferences.coverSize"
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
        :compact="isMobile"
        :selecting="selecting"
        @play="player.playFrom(tracks, $event)"
        @edit="editing = [$event]"
        @sort="sortBy"
        @select="selected = $event"
      />

      <VirtualGrid
        v-else
        ref="listing"
        v-slot="{ item }"
        :size="preferences.coverSize"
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
    <OptionsDialog
      v-if="optionsOpen"
      v-model:filter="filter"
      v-model:view="preferences.view"
      :listing="!showsGroups"
      :sort="sort"
      :adding="adding"
      @sort="applySort"
      @select="fromOptions(() => (choosing = true))"
      @duplicates="fromOptions(() => (duplicatesOpen = true))"
      @folder="fromOptions(addFolder)"
      @files="fromOptions(addFiles)"
      @close="optionsOpen = false"
    />
    <DuplicatesDialog
      v-if="duplicatesOpen"
      :error="removeError"
      @remove="leaving = [$event]"
      @close="duplicatesOpen = false"
    />
    <NasConfirmDialog
      v-if="leaving.length > 0"
      :title="counted(t.removeDialog.title, leaving.length, locale)"
      :message="removalMessage"
      :cancel-label="t.cancel"
      :confirm-label="t.remove"
      :busy="removing"
      confirm-testid="confirm_removal"
      @cancel="leaving = []"
      @confirm="removeLeaving"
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
    gap: 8px;
    padding: 10px 12px 0;
  }

  .library_toolbar {
    order: -1;
  }
}

</style>
