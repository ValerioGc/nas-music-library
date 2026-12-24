<script setup lang="ts">

import { computed, onMounted, ref, watch } from 'vue';
import { NasAppLayout, NasIcon, type NasCategory } from '@valeriogc/nas-base-app';
import { useLinkedTrack } from '@/composables/useLinkedTrack';
import { useMediaSession } from '@/composables/useMediaSession';
import { useMobileViewport } from '@/composables/useMobileViewport';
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
import PlayerMini from '@/components/player/PlayerMini.vue';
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
const { isMobile } = useMobileViewport();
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
    :sidebar-attrs="{ class: 'app_bar' }"
    @update:model-value="changeSection"
  >
    <template #sidebar-header>
      <label v-if="library.libraries.length > 1" class="library_choice">
        <span v-if="!isMobile">{{ t.library }}</span>
        <select
          :aria-label="t.library"
          :value="library.libraryId"
          data-testid="library_select"
          @change="openLibrary(Number(($event.target as HTMLSelectElement).value))"
        >
          <option v-for="item in library.libraries" :key="item.id" :value="item.id">
            {{ item.name }}
          </option>
        </select>
      </label>
      <strong v-else-if="isMobile" class="library_name" data-testid="library_title">
        {{ library.library?.name }}
      </strong>
    </template>

    <template #sidebar-footer>
      <button
        type="button"
        class="category_button settings_button"
        :aria-label="t.settings"
        data-testid="open_settings"
        @click="settingsOpen = true"
      >
        <NasIcon class="category_icon" :svg="settingsIcon" />
        <span v-if="!isMobile">{{ t.settings }}</span>
      </button>
    </template>

    <div class="app_view">
      <p v-if="linkError" class="alert_error" role="alert" data-testid="link_error">
        {{ linkError }}
      </p>
      <LibraryView v-model:group="group" class="app_library" :section="section" />
      <template v-if="player.current">
        <PlayerMini v-if="isMobile" :track="player.current" />
        <PlayerBar v-else :track="player.current" />
      </template>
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

.library_name {
  @extend %text_ellipsis;
}

@media (max-width: $nas_mobile_breakpoint) {
  :deep(.app_bar) {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 2px 12px;
    padding: 6px 12px 0;
    border-bottom: 1px solid var(--nas-border);
  }

  :deep(.app_bar .category_navigation) {
    display: grid;
    grid-row: 2;
    grid-column: 1 / -1;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 0;
    padding: 0;
  }

  :deep(.category_navigation .category_button) {
    justify-content: center;
    gap: 6px;
    padding: 10px 2px;
    border-radius: 0;
    font-size: 14px;

    &.active {
      background: transparent;
      box-shadow: inset 0 -2px var(--accent);
    }
  }

  .library_name,
  .library_choice select {
    font-size: 18px;
    font-weight: 700;
  }

  .library_choice select {
    width: auto;
    max-width: 100%;
    padding-inline-start: 0;
    border-color: transparent;
    background: transparent;
  }

  .settings_button {
    justify-content: center;
    width: 40px;
    height: 40px;
    margin: 0;
    padding: 0;
  }
}

</style>
