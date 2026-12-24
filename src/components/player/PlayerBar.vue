<script setup lang="ts">

import { useI18n } from '@/i18n';
import { usePlayerStore } from '@/stores/playerStore';
import type { Track } from '@/types/library';

import IconButton from '@/components/common/IconButton.vue';
import CoverImage from '@/components/library/CoverImage.vue';
import PlayerControls from '@/components/player/PlayerControls.vue';
import PlayerProgress from '@/components/player/PlayerProgress.vue';
import PlayerVolume from '@/components/player/PlayerVolume.vue';
import closeIcon from '@/assets/icons/close.svg?url';
import expandIcon from '@/assets/icons/expand.svg?url';

defineProps<{ track: Track }>();

const { t } = useI18n();
const player = usePlayerStore();

</script>

<template>
  <section class="player_bar" :aria-label="t.player.label" data-testid="player_bar">
    <div class="player_track">
      <CoverImage class="player_cover" :track="track" />
      <div class="player_text">
        <strong data-testid="player_title">{{ track.title }}</strong>
        <small v-if="player.error" class="tone_text_error" role="alert">
          {{ t.player.errors[player.error] }}
        </small>
        <small v-else>{{ track.artist ?? t.unknown.artists }}</small>
      </div>
    </div>

    <div class="player_playback">
      <PlayerControls />
      <PlayerProgress />
    </div>

    <div class="player_side">
      <PlayerVolume class="player_volume" />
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

.player_track {
  @extend %fx_row_center;
  gap: 12px;
  min-width: 0;
}

.player_cover {
  width: 52px;
}

.player_text {
  min-width: 0;

  strong,
  small {
    @extend %text_ellipsis;
    display: block;
  }

  small:not([role]) {
    color: var(--nas-muted);
  }
}

.player_side {
  @extend %fx_row_center;
  justify-content: flex-end;
}

@media (max-width: $nas_mobile_breakpoint) {
  .player_bar {
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 8px;
    padding: 8px 12px;
  }

  .player_playback {
    grid-row: 2;
    grid-column: 1 / -1;
  }

  .player_volume {
    display: none;
  }
}

</style>
