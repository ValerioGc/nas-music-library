<script setup lang="ts">

import { useI18n } from '@/i18n';
import { usePlayerStore } from '@/stores/playerStore';
import type { Track } from '@/types/library';

import IconButton from '@/components/common/IconButton.vue';
import PlayerControls from '@/components/player/PlayerControls.vue';
import PlayerProgress from '@/components/player/PlayerProgress.vue';
import PlayerTrack from '@/components/player/PlayerTrack.vue';
import PlayerVolume from '@/components/player/PlayerVolume.vue';
import closeIcon from '@/assets/icons/close.svg?url';
import expandIcon from '@/assets/icons/expand.svg?url';

defineProps<{ track: Track }>();

const { t } = useI18n();
const player = usePlayerStore();

</script>

<template>
  <section class="player_bar" :aria-label="t.player.label" data-testid="player_bar">
    <PlayerTrack :track="track" />

    <div class="player_playback">
      <PlayerControls />
      <PlayerProgress />
    </div>

    <div class="player_side">
      <PlayerVolume />
      <IconButton
        :icon="expandIcon"
        :label="t.player.expand"
        data-testid="player_expand"
        @click="player.expanded = true"
      />
      <IconButton
        :icon="closeIcon"
        :label="t.player.close"
        data-testid="player_close"
        @click="player.close()"
      />
    </div>
  </section>
</template>

<style scoped lang="scss">

.player_bar {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(280px, 1.4fr) minmax(0, 1fr);
  align-items: center;
  gap: 20px;
  padding: 10px 20px;
  border-top: 1px solid var(--nas-border);
  background: var(--nas-surface);
}

.player_side {
  @extend %fx_row_center;
  justify-content: flex-end;
}

</style>
