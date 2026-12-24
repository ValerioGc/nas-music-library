<script setup lang="ts">

defineProps<{ title: string; error?: string | null }>();

</script>

<template>
  <section class="settings_section">
    <h3>{{ title }}</h3>
    <slot></slot>
    <p v-if="error" class="alert_error" role="alert">{{ error }}</p>
  </section>
</template>

<style scoped lang="scss">

.settings_section {
  display: grid;
  gap: 12px;
  padding-bottom: 20px;

  + .settings_section {
    padding-top: 20px;
    border-top: 1px solid var(--nas-border);
  }

  h3 {
    margin: 0;
    font-size: 15px;
  }
}

</style>
