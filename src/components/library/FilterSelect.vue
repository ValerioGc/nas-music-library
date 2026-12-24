<script setup lang="ts">

import { computed } from 'vue';
import { useI18n } from '@/i18n';
import { TRACK_FILTERS } from '@/services/tracks';
import type { TrackFilter } from '@/types/library';

import SelectField from '@/components/common/SelectField.vue';

const filter = defineModel<TrackFilter>({ required: true });

const { t } = useI18n();
const options = computed(() =>
  TRACK_FILTERS.map((value) => ({ value, label: t.value.filters[value] })),
);

</script>

<template>
  <SelectField v-model="filter" :label="t.show" :options="options" testid="track_filter" />
</template>
