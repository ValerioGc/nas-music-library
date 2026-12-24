<script setup lang="ts">

import { computed, ref, watch } from 'vue';
import { NasIcon } from '@valeriogc/nas-base-app';
import { coverUrl } from '@/services/libraryApi';
import type { Track } from '@/types/library';

import tracksIcon from '@/assets/icons/tracks.svg?url';

const props = defineProps<{ track: Track | null; small?: boolean }>();

const failed = ref(false);
const url = computed(() =>
  props.track && !props.track.missing ? coverUrl(props.track, props.small) : null,
);

watch(url, () => {
  failed.value = false;
});

</script>

<template>
  <span class="cover">
    <img v-if="url && !failed" :src="url" alt="" loading="lazy" @error="failed = true" />
    <NasIcon v-else class="cover_icon" :svg="tracksIcon" />
  </span>
</template>

<style scoped lang="scss">

.cover {
  @extend %grid_center;
  flex: none;
  overflow: hidden;
  aspect-ratio: 1;
  border-radius: 8px;
  background: var(--nas-sunken);
  color: var(--nas-muted);

  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .cover_icon {
    width: 40%;
    height: 40%;
  }
}

</style>
