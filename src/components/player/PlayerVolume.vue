<script setup lang="ts">

import { useI18n } from '@/i18n';
import { usePlayerStore } from '@/stores/playerStore';

import IconButton from '@/components/common/IconButton.vue';
import muteIcon from '@/assets/icons/mute.svg?url';
import volumeIcon from '@/assets/icons/volume.svg?url';

const { t } = useI18n();
const player = usePlayerStore();

</script>

<template>
  <div class="volume">
    <IconButton
      :icon="player.muted ? muteIcon : volumeIcon"
      :label="player.muted ? t.player.unmute : t.player.mute"
      data-testid="player_mute"
      @click="player.toggleMute()"
    />
    <input
      type="range"
      min="0"
      max="1"
      step="0.01"
      :value="player.muted ? 0 : player.volume"
      :aria-label="t.player.volume"
      data-testid="player_volume"
      @input="player.setVolume(Number(($event.target as HTMLInputElement).value))"
    />
  </div>
</template>

<style scoped lang="scss">

.volume {
  @extend %fx_row_center;
  gap: 4px;

  input {
    width: 100px;
    accent-color: var(--accent);
  }
}

</style>
