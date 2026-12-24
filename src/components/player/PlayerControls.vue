<script setup lang="ts">

import { useI18n } from '@/i18n';
import { usePlayerStore } from '@/stores/playerStore';

import IconButton from '@/components/common/IconButton.vue';
import nextIcon from '@/assets/icons/next.svg?url';
import pauseIcon from '@/assets/icons/pause.svg?url';
import playIcon from '@/assets/icons/play.svg?url';
import previousIcon from '@/assets/icons/previous.svg?url';
import repeatIcon from '@/assets/icons/repeat-one.svg?url';
import shuffleIcon from '@/assets/icons/shuffle.svg?url';

const { t } = useI18n();
const player = usePlayerStore();

</script>

<template>
  <div class="controls">
    <IconButton
      :icon="shuffleIcon"
      :label="t.player.shuffle"
      :pressed="player.shuffling"
      data-testid="player_shuffle"
      @click="player.toggleShuffle()"
    />
    <IconButton
      :icon="previousIcon"
      :label="t.player.previous"
      data-testid="player_previous"
      @click="player.previous()"
    />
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
    <IconButton
      :icon="repeatIcon"
      :label="t.player.repeat"
      :pressed="player.repeating"
      data-testid="player_repeat"
      @click="player.toggleRepeat()"
    />
  </div>
</template>

<style scoped lang="scss">

.controls {
  @extend %fx_center;
  gap: 6px;
}

</style>
