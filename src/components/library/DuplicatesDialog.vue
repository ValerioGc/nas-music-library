<script setup lang="ts">

import { computed } from 'vue';
import { NasEmptyState } from '@valeriogc/nas-base-app';
import { useI18n } from '@/i18n';
import { duplicateGroups } from '@/services/duplicates';
import { formatBytes } from '@valeriogc/nas-base-app';
import { fill } from '@/services/text';
import { formatDuration } from '@/services/tracks';
import { useLibraryStore } from '@/stores/libraryStore';
import { usePlayerStore } from '@/stores/playerStore';
import type { Track } from '@/types/library';

import CommonModal from '@/components/common/CommonModal.vue';
import IconButton from '@/components/common/IconButton.vue';
import duplicatesIcon from '@/assets/icons/duplicates.svg?url';
import playIcon from '@/assets/icons/play.svg?url';
import trashIcon from '@/assets/icons/trash.svg?url';

defineProps<{ error: string | null }>();
const emit = defineEmits<{ remove: [track: Track]; close: [] }>();

const { locale, t } = useI18n();
const library = useLibraryStore();
const player = usePlayerStore();

const groups = computed(() => duplicateGroups(library.tracks));
const hasFollowed = computed(() =>
  groups.value.some((group) => group.some((track) => !library.isRemovable(track))),
);

</script>

<template>
  <CommonModal :title="t.duplicates.title" @close="emit('close')">
    <p v-if="error" class="alert_error" role="alert" data-testid="duplicates_error">{{ error }}</p>
    <NasEmptyState
      v-if="groups.length === 0"
      :title="t.duplicates.empty"
      :svg="duplicatesIcon"
      data-testid="no_duplicates"
    />
    <template v-else>
      <p class="description">
        {{ t.duplicates.description }}
        <template v-if="hasFollowed">{{ t.errors.followed }}</template>
      </p>
      <section
        v-for="group in groups"
        :key="group[0].id"
        class="group"
        data-testid="duplicate_group"
      >
        <h3>{{ [group[0].title, group[0].artist].filter(Boolean).join(' - ') }}</h3>
        <ul>
          <li v-for="track in group" :key="track.id">
            <IconButton
              :icon="playIcon"
              :label="fill(t.playTrack, { title: track.title })"
              @click="player.playFrom(group, track)"
            />
            <span class="path nas_selectable">{{ library.location(track.path) }}</span>
            <small>
              {{ formatDuration(track.durationMs) }}, {{ formatBytes(track.size, locale) }}
            </small>
            <IconButton
              v-if="library.isRemovable(track)"
              :icon="trashIcon"
              :label="fill(t.removeTrack, { title: track.title })"
              data-testid="duplicate_remove"
              @click="emit('remove', track)"
            />
          </li>
        </ul>
      </section>
    </template>
  </CommonModal>
</template>

<style scoped lang="scss">

.description {
  margin: 0 0 16px;
  color: var(--nas-muted);
}

.group {
  padding: 12px 0;
  border-top: 1px solid var(--nas-border);

  h3 {
    margin: 0 0 4px;
    font-size: 15px;
  }

  ul {
    @extend %reset_list;
  }

  li {
    @extend %fx_row_center;
    gap: 8px;
  }

  small {
    flex: none;
    color: var(--nas-muted);
  }
}

.path {
  flex: 1;
  min-width: 0;
  overflow-wrap: anywhere;
  font-size: 14px;
}

</style>
