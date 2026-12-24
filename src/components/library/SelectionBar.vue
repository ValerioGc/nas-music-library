<script setup lang="ts">

import { NasIcon } from '@valeriogc/nas-base-app';
import { useI18n } from '@/i18n';
import { counted } from '@/services/text';

import closeIcon from '@/assets/icons/close.svg?url';
import editIcon from '@/assets/icons/edit.svg?url';
import playIcon from '@/assets/icons/play.svg?url';
import trashIcon from '@/assets/icons/trash.svg?url';

/** `compact` shows the commands as icons, and the choice of every track the list has no room for. */
defineProps<{
  count: number;
  all: boolean;
  editable: boolean;
  removable: boolean;
  compact: boolean;
}>();
const emit = defineEmits<{ all: []; play: []; edit: []; remove: []; clear: [] }>();

const { locale, t } = useI18n();

</script>

<template>
  <div
    class="selection"
    :class="{ is_compact: compact }"
    role="toolbar"
    :aria-label="counted(t.selected, count, locale)"
  >
    <input
      v-if="compact"
      type="checkbox"
      :checked="all"
      :aria-label="t.selectAll"
      data-testid="select_all"
      @change="emit('all')"
    />
    <output>{{ counted(t.selected, count, locale) }}</output>
    <button
      type="button"
      class="app_button app_button--small"
      :disabled="count === 0"
      :aria-label="t.play"
      data-testid="selection_play"
      @click="emit('play')"
    >
      <NasIcon v-if="compact" :svg="playIcon" />
      <template v-else>{{ t.play }}</template>
    </button>
    <button
      type="button"
      class="app_button app_button--small"
      :disabled="!editable"
      :aria-label="t.edit"
      data-testid="selection_edit"
      @click="emit('edit')"
    >
      <NasIcon v-if="compact" :svg="editIcon" />
      <template v-else>{{ t.edit }}</template>
    </button>
    <button
      type="button"
      class="app_button app_button--small"
      :disabled="!removable"
      :aria-label="t.removeTracks"
      :title="removable || count === 0 ? undefined : t.errors.followed"
      data-testid="selection_remove"
      @click="emit('remove')"
    >
      <NasIcon v-if="compact" :svg="trashIcon" />
      <template v-else>{{ t.removeTracks }}</template>
    </button>
    <button
      type="button"
      class="app_button app_button--small"
      :aria-label="t.clearSelection"
      data-testid="selection_clear"
      @click="emit('clear')"
    >
      <NasIcon v-if="compact" :svg="closeIcon" />
      <template v-else>{{ t.clearSelection }}</template>
    </button>
  </div>
</template>

<style scoped lang="scss">

.selection {
  @extend %fx_row_center;
  flex-wrap: wrap;
  gap: 8px;
  padding: 8px 12px;
  border-radius: 10px;
  background: var(--accent-soft);

  output {
    margin-inline-end: auto;
    font-weight: 600;
  }

  &.is_compact {
    flex-wrap: nowrap;
    gap: 6px;
    padding: 6px 8px;

    output {
      @extend %text_ellipsis;
      font-size: 14px;
    }
  }
}

</style>
