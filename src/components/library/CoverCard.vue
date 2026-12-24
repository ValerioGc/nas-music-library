<script setup lang="ts">

import type { Track } from '@/types/library';

import CoverImage from '@/components/library/CoverImage.vue';

defineProps<{
  track: Track | null;
  title: string;
  detail: string;
  /** Text read for the card, when the title alone does not tell what it does. */
  label?: string;
  active?: boolean;
}>();

const emit = defineEmits<{ open: [] }>();

</script>

<template>
  <button
    type="button"
    class="card"
    :class="{ is_active: active, is_missing: track?.missing }"
    :aria-label="label"
    :title="title"
    data-testid="cover_card"
    @click="emit('open')"
  >
    <CoverImage class="card_cover" :track="track" />
    <span class="card_title">{{ title }}</span>
    <span class="card_detail">{{ detail }}</span>
  </button>
</template>

<style scoped lang="scss">

.card {
  display: block;
  width: 100%;
  padding: 0;
  border: 0;
  border-radius: 10px;
  background: transparent;
  color: var(--nas-foreground);
  text-align: start;

  &:hover .card_title {
    color: var(--accent);
  }

  &.is_active .card_title {
    color: var(--accent);
  }

  &.is_missing {
    opacity: 0.55;
  }
}

.card_cover {
  width: 100%;
  margin-bottom: 8px;
}

.card_title,
.card_detail {
  @extend %text_ellipsis;
  display: block;
}

.card_title {
  font-weight: 600;
}

.card_detail {
  color: var(--nas-muted);
  font-size: 13px;
}

</style>
