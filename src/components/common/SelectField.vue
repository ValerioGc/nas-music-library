<script setup lang="ts" generic="T extends string">

defineProps<{ label: string; options: { value: T; label: string }[]; testid: string }>();

const model = defineModel<T | undefined>({ required: true });

</script>

<template>
  <label class="select_field">
    <span>{{ label }}</span>
    <select v-model="model" :aria-label="label" :data-testid="testid">
      <option v-for="option in options" :key="option.value" :value="option.value">
        {{ option.label }}
      </option>
    </select>
  </label>
</template>

<style scoped lang="scss">

.select_field {
  @extend %fx_row_center;
  gap: 8px;

  span {
    color: var(--nas-muted);
    font-size: 13px;
    white-space: nowrap;
  }

  select {
    @extend %field_control;
    flex: 1;
    width: auto;
    min-width: 0;
  }
}

</style>
