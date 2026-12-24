<script setup lang="ts">

import { NasIcon } from '@valeriogc/nas-base-app';

interface Props {
  icon: string;
  label: string;
  /** State of a button that turns something on and off. */
  pressed?: boolean;
  primary?: boolean;
}

withDefaults(defineProps<Props>(), { pressed: undefined, primary: false });

</script>

<template>
  <button
    type="button"
    class="icon_button"
    :class="{ is_primary: primary }"
    :aria-label="label"
    :aria-pressed="pressed"
    :title="label"
  >
    <NasIcon :svg="icon" />
  </button>
</template>

<style scoped lang="scss">

.icon_button {
  --app-icon-size: 20px;
  @extend %grid_center;
  flex: none;
  width: 36px;
  height: 36px;
  padding: 0;
  border: 0;
  border-radius: 8px;
  background: transparent;
  color: var(--nas-muted);

  &:hover:not(:disabled) {
    background: var(--nas-hover);
    color: var(--nas-foreground);
  }

  &[aria-pressed='true'] {
    color: var(--accent);
  }

  &.is_primary {
    border-radius: 50%;
    background: var(--accent);
    color: var(--on-accent);
  }
}

</style>
