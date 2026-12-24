<script setup lang="ts">

import { useI18n } from '@/i18n';
import { counted } from '@/services/text';

defineProps<{ count: number; editable: boolean; removable: boolean }>();
const emit = defineEmits<{ play: []; edit: []; remove: []; clear: [] }>();

const { locale, t } = useI18n();

</script>

<template>
  <div class="selection" role="toolbar" :aria-label="counted(t.selected, count, locale)">
    <output>{{ counted(t.selected, count, locale) }}</output>
    <button
      type="button"
      class="app_button app_button--small"
      data-testid="selection_play"
      @click="emit('play')"
    >
      {{ t.play }}
    </button>
    <button
      type="button"
      class="app_button app_button--small"
      :disabled="!editable"
      data-testid="selection_edit"
      @click="emit('edit')"
    >
      {{ t.edit }}
    </button>
    <button
      type="button"
      class="app_button app_button--small"
      :disabled="!removable"
      :title="removable ? undefined : t.errors.followed"
      data-testid="selection_remove"
      @click="emit('remove')"
    >
      {{ t.removeTracks }}
    </button>
    <button
      type="button"
      class="app_button app_button--small"
      data-testid="selection_clear"
      @click="emit('clear')"
    >
      {{ t.clearSelection }}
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
}

</style>
