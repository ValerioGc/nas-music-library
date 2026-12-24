<script setup lang="ts">

import { OPTIONAL_COLUMNS, usePreferences } from '@/composables/usePreferences';
import { useI18n } from '@/i18n';

import SettingsSection from '@/components/settings/SettingsSection.vue';

const { t } = useI18n();
const { preferences } = usePreferences();

</script>

<template>
  <SettingsSection :title="t.preferences.columns">
    <div class="columns">
      <label v-for="column in OPTIONAL_COLUMNS" :key="column">
        <input
          v-model="preferences.columns"
          type="checkbox"
          :value="column"
          :data-testid="`column_${column}`"
        />
        {{ t.columns[column] }}
      </label>
    </div>
  </SettingsSection>
</template>

<style scoped lang="scss">

.columns {
  display: flex;
  flex-wrap: wrap;
  gap: 10px 20px;

  label {
    @extend %fx_row_center;
    gap: 6px;
  }

  input {
    accent-color: var(--accent);
  }
}

</style>
