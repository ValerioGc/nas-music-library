<script setup lang="ts">

import { computed } from 'vue';
import { useI18n } from '@/i18n';
import { counted, fill } from '@/services/text';
import type { LibraryStatus } from '@/types/library';

const props = defineProps<{
  status: LibraryStatus;
  error: string | null;
  /** Files added on their own that cannot be reached. */
  unreachable: number;
}>();
const emit = defineEmits<{ remove: [] }>();

const { locale, t } = useI18n();

const progress = computed(() => {
  const { done, total } = props.status;
  return total > 0 ? fill(t.value.scan.progress, { done, total }) : t.value.scan.running;
});

</script>

<template>
  <p v-if="error" class="alert_error" role="alert" data-testid="library_error">{{ error }}</p>
  <div v-if="status.scanning" class="notice" data-testid="scan_progress">
    <output>{{ progress }}</output>
    <progress
      :value="status.total > 0 ? status.done : undefined"
      :max="status.total || 1"
      :aria-label="t.scan.running"
    ></progress>
  </div>
  <p v-if="status.offline.length > 0" class="notice" data-testid="offline_folders">
    {{ counted(t.scan.offline, status.offline.length, locale) }}
  </p>
  <div v-if="unreachable > 0" class="notice" data-testid="unreachable_files">
    <span>{{ counted(t.scan.unreachable, unreachable, locale) }}</span>
    <button
      type="button"
      class="app_button app_button--small"
      data-testid="remove_unreachable"
      @click="emit('remove')"
    >
      {{ t.removeTracks }}
    </button>
  </div>
</template>

<style scoped lang="scss">

.notice {
  @extend %fx_between;
  gap: 16px;
  margin: 0;
  color: var(--nas-muted);
  font-size: 13px;

  .app_button {
    flex: none;
  }

  progress {
    width: 180px;
    accent-color: var(--accent);
  }
}

</style>
