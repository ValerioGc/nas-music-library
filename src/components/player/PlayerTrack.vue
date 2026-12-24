<script setup lang="ts">

import { useI18n } from '@/i18n';
import { usePlayerStore } from '@/stores/playerStore';
import type { Track } from '@/types/library';

import CoverImage from '@/components/library/CoverImage.vue';

defineProps<{ track: Track }>();

const { t } = useI18n();
const player = usePlayerStore();

</script>

<template>
  <span class="player_track">
    <CoverImage class="player_cover" :track="track" small />
    <span class="player_text">
      <strong data-testid="player_title">{{ track.title }}</strong>
      <small v-if="player.error" class="tone_text_error" role="alert">
        {{ t.player.errors[player.error] }}
      </small>
      <small v-else>{{ track.artist ?? t.unknown.artists }}</small>
    </span>
  </span>
</template>

<style scoped lang="scss">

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

@media (max-width: $nas_mobile_breakpoint) {
  .player_cover {
    width: 40px;
  }
}

</style>
