<script setup lang="ts">

import { NasModal } from '@valeriogc/nas-base-app';
import { useI18n } from '@/i18n';

import IconButton from '@/components/common/IconButton.vue';
import closeIcon from '@/assets/icons/close.svg?url';

withDefaults(defineProps<{ title: string; busy?: boolean }>(), { busy: false });
const emit = defineEmits<{ close: [] }>();

const { t } = useI18n();

</script>

<template>
  <NasModal :label="title" :dismissible="!busy" data-testid="modal" @close="emit('close')">
    <section class="modal">
      <header class="modal_heading">
        <h2>{{ title }}</h2>
        <IconButton
          :icon="closeIcon"
          :label="t.close"
          :disabled="busy"
          data-testid="modal_close"
          @click="emit('close')"
        />
      </header>

      <div class="modal_body">
        <slot></slot>
      </div>

      <footer v-if="$slots.actions" class="modal_actions">
        <slot name="actions"></slot>
      </footer>
    </section>
  </NasModal>
</template>

<style scoped lang="scss">

.modal {
  width: min(100%, 620px);
  border: 1px solid var(--nas-border);
  border-radius: 12px;
  background: var(--nas-surface);
  color: var(--nas-foreground);
}

.modal_heading {
  @extend %fx_between;
  gap: 12px;
  padding: 14px 24px;
  border-bottom: 1px solid var(--nas-border);

  h2 {
    margin: 0;
    font-size: 17px;
  }
}

.modal_body {
  padding: 20px 24px;
}

.modal_actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  padding: 14px 24px;
  border-top: 1px solid var(--nas-border);
}

</style>
