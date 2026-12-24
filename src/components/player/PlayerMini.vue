<script setup lang="ts">

import { computed } from 'vue';
import { useI18n } from '@/i18n';
import { usePlayerStore } from '@/stores/playerStore';
import type { Track } from '@/types/library';

import IconButton from '@/components/common/IconButton.vue';
import PlayerTrack from '@/components/player/PlayerTrack.vue';
import nextIcon from '@/assets/icons/next.svg?url';
import pauseIcon from '@/assets/icons/pause.svg?url';
import playIcon from '@/assets/icons/play.svg?url';

defineProps<{ track: Track }>();

const { t } = useI18n();
const player = usePlayerStore();

const played = computed(() =>
  player.duration > 0 ? Math.min(player.position / player.duration, 1) : 0,
);

</script>

<template>
  <section class="player_mini" :aria-label="t.player.label" data-testid="player_mini">
    <span class="player_line" :style="{ transform: `scaleX(${played})` }"></span>
    <button
      type="button"
      class="player_open"
      :aria-label="t.player.expand"
      data-testid="player_expand"
      @click="player.expanded = true"
    >
      <PlayerTrack :track="track" />
    </button>
    <IconButton
      primary
      :icon="player.playing ? pauseIcon : playIcon"
      :label="player.playing ? t.player.pause : t.player.play"
      data-testid="player_toggle"
      @click="player.toggle()"
    />
    <IconButton
      :icon="nextIcon"
      :label="t.player.next"
      :disabled="!player.hasNext"
      data-testid="player_next"
      @click="player.next()"
    />
  </section>
</template>

<style scoped lang="scss">

.player_mini {
  @extend %fx_row_center;
  position: relative;
  gap: 8px;
  padding: 8px 12px;
  border-top: 1px solid var(--nas-border);
  background: var(--nas-surface);
}

.player_line {
  position: absolute;
  top: -1px;
  inset-inline: 0;
  height: 2px;
  background: var(--accent);
  transform-origin: left;
}

.player_open {
  flex: 1;
  min-width: 0;
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--nas-foreground);
  text-align: start;
}

</style>
