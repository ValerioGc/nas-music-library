<script setup lang="ts">

import { useI18n } from '@/i18n';

import IconButton from '@/components/common/IconButton.vue';
import backIcon from '@/assets/icons/back.svg?url';
import optionsIcon from '@/assets/icons/options.svg?url';
import playIcon from '@/assets/icons/play.svg?url';
import shuffleIcon from '@/assets/icons/shuffle.svg?url';

/** `inside` tells that a group is open, from which the button leads back. */
defineProps<{ title: string; subtitle: string; inside: boolean; playable: boolean }>();
const emit = defineEmits<{ back: []; play: []; shuffle: []; options: [] }>();

const { t } = useI18n();

</script>

<template>
  <header class="mobile_header">
    <IconButton
      v-if="inside"
      class="mobile_back"
      :icon="backIcon"
      :label="t.back"
      data-testid="group_back"
      @click="emit('back')"
    />
    <div class="mobile_heading">
      <h1>{{ title }}</h1>
      <p>{{ subtitle }}</p>
    </div>
    <IconButton
      :icon="optionsIcon"
      :label="t.options"
      data-testid="open_options"
      @click="emit('options')"
    />
    <template v-if="playable">
      <IconButton
        :icon="shuffleIcon"
        :label="t.shuffle"
        data-testid="shuffle_all"
        @click="emit('shuffle')"
      />
      <IconButton
        primary
        :icon="playIcon"
        :label="t.play"
        data-testid="play_all"
        @click="emit('play')"
      />
    </template>
  </header>
</template>

<style scoped lang="scss">

.mobile_header {
  @extend %fx_row_center;
  gap: 6px;
}

.mobile_back {
  margin-inline-start: -8px;
}

.mobile_heading {
  flex: 1;
  min-width: 0;

  h1,
  p {
    @extend %text_ellipsis;
    margin: 0;
  }

  h1 {
    font-size: 17px;
  }

  p {
    color: var(--nas-muted);
    font-size: 13px;
  }
}

</style>
