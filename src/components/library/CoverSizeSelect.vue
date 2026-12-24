<script setup lang="ts">

import { computed } from 'vue';
import { COVER_SIZES, usePreferences } from '@/composables/usePreferences';
import { useI18n } from '@/i18n';

import SelectField from '@/components/common/SelectField.vue';

const { t } = useI18n();
const { preferences } = usePreferences();
const options = computed(() =>
  COVER_SIZES.map((value) => ({ value, label: t.value.coverSizes[value] })),
);

</script>

<template>
  <SelectField
    v-model="preferences.coverSize"
    :label="t.covers"
    :options="options"
    testid="cover_size"
  />
</template>
