<script setup lang="ts">

import { computed, ref } from 'vue';
import { storeToRefs } from 'pinia';
import { useI18n } from '@/i18n';
import { formatDuration } from '@/services/tracks';
import { usePlayerStore } from '@/stores/playerStore';

const { t } = useI18n();
const player = usePlayerStore();
const { position, duration } = storeToRefs(player);

/** Position under the pointer while the slider is moved, which plays only when it is released. */
const moving = ref<number | null>(null);
const shown = computed(() => moving.value ?? position.value);

const format = (seconds: number) => formatDuration(seconds * 1000);
const valueOf = (event: Event) => Number((event.target as HTMLInputElement).value);

function release(event: Event) {
  moving.value = null;
  player.seek(valueOf(event));
}

</script>

<template>
  <div class="progress">
    <span>{{ format(shown) }}</span>
    <input
      type="range"
      min="0"
      step="1"
      :max="duration"
      :value="shown"
      :aria-label="t.player.position"
      :aria-valuetext="format(shown)"
      data-testid="player_position"
      @input="moving = valueOf($event)"
      @change="release"
    />
    <span>{{ format(duration) }}</span>
  </div>
</template>

<style scoped lang="scss">

.progress {
  @extend %fx_row_center;
  gap: 10px;
  color: var(--nas-muted);
  font-size: 13px;
  font-variant-numeric: tabular-nums;

  input {
    flex: 1;
    min-width: 0;
    accent-color: var(--accent);
  }
}

</style>
