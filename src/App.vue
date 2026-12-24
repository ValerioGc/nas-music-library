<script setup lang="ts">

import { computed, onMounted, ref, watch } from 'vue';
import { NasAppLayout, NasIcon, type NasCategory } from '@valeriogc/nas-base-app';
import { useLinkedTrack } from '@/composables/useLinkedTrack';
import { useMediaSession } from '@/composables/useMediaSession';
import { useNasLauncherContext } from '@/composables/useNasLauncherContext';
import { usePlayerShortcuts } from '@/composables/usePlayerShortcuts';
import { usePreferences } from '@/composables/usePreferences';
import { groupKey } from '@/services/tracks';
import { useLibraryStore } from '@/stores/libraryStore';
import { usePlayerStore } from '@/stores/playerStore';
import type { GroupSection, SectionCode } from '@/types/library';

import LibraryView from '@/components/library/LibraryView.vue';
import PlayerBar from '@/components/player/PlayerBar.vue';
import PlayerFull from '@/components/player/PlayerFull.vue';
import SettingsDialog from '@/components/settings/SettingsDialog.vue';
import albumIcon from '@/assets/icons/album.svg?url';
import artistIcon from '@/assets/icons/artist.svg?url';
import genreIcon from '@/assets/icons/genre.svg?url';
import settingsIcon from '@/assets/icons/settings.svg?url';
import tracksIcon from '@/assets/icons/tracks.svg?url';

const ICONS: Record<SectionCode, string> = {
  tracks: tracksIcon,
  artists: artistIcon,
  albums: albumIcon,
  genres: genreIcon,
};

const { t } = useNasLauncherContext();
const library = useLibraryStore();
const player = usePlayerStore();
const { preferences, loadPreferences } = usePreferences();
const { failure: linkFailure, openLinkedTrack } = useLinkedTrack();

usePlayerShortcuts();
useMediaSession();

const section = ref<SectionCode>('tracks');
const group = ref<string | null>(null);
const settingsOpen = ref(false);

const categories = computed<NasCategory<SectionCode>[]>(() =>
  (Object.keys(ICONS) as SectionCode[]).map((value) => ({
    value,
    label: t.value.sections[value],
    icon: ICONS[value],
    testid: `section_${value}`,
  })),
);
const linkError = computed(() => {
  const errors: Record<string, string> = t.value.errors;
  return linkFailure.value && (errors[linkFailure.value] ?? errors.internal);
});

function changeSection(next: SectionCode) {
  section.value = next;
  group.value = null;
}

/** Shows the artist, the album or the genre of the current track. */
function openGroup(next: GroupSection) {
  if (player.current) {
    section.value = next;
    group.value = groupKey(player.current, next);
    player.expanded = false;
  }
}

async function openLibrary(id: number) {
  group.value = null;
  preferences.value.libraryId = id;
  await library.open(id);
}

watch(() => library.tracks, player.refresh);
watch(
  () => player.volume,
  (volume) => {
    preferences.value.volume = volume;
  },
);

onMounted(async () => {
  void openLinkedTrack();
  await loadPreferences();
  player.setVolume(preferences.value.volume);
  await library.start(preferences.value.libraryId);
});

</script>

<template>
  <NasAppLayout
    contained
    :model-value="section"
    :categories="categories"
    :navigation-label="t.navigation"
    @update:model-value="changeSection"
  >
    <template v-if="library.libraries.length > 1" #sidebar-header>
      <label class="library_choice">
        {{ t.library }}
        <select
          :value="library.libraryId"
          data-testid="library_select"
          @change="openLibrary(Number(($event.target as HTMLSelectElement).value))"
        >
          <option v-for="item in library.libraries" :key="item.id" :value="item.id">
            {{ item.name }}
          </option>
        </select>
      </label>
    </template>

    <template #sidebar-footer>
      <button
        type="button"
        class="category_button settings_button"
        data-testid="open_settings"
        @click="settingsOpen = true"
      >
        <NasIcon class="category_icon" :svg="settingsIcon" />
        {{ t.settings }}
      </button>
    </template>

    <div class="app_view">
      <p v-if="linkError" class="alert_error" role="alert" data-testid="link_error">
        {{ linkError }}
      </p>
      <LibraryView v-model:group="group" class="app_library" :section="section" />
      <PlayerBar v-if="player.current" :track="player.current" />
    </div>
  </NasAppLayout>

  <PlayerFull v-if="player.current && player.expanded" :track="player.current" @open="openGroup" />
  <SettingsDialog v-if="settingsOpen" @close="settingsOpen = false" />
</template>

<style scoped lang="scss">

.app_view {
  @extend %fx_column;
  height: 100%;
  min-height: 0;
}

.app_library {
  flex: 1;
}

.library_choice {
  display: grid;
  gap: 6px;
  color: var(--nas-muted);
  font-size: 13px;

  select {
    @extend %field_control;
  }
}

.settings_button {
  margin-top: auto;
}

</style>
