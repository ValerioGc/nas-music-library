<script setup lang="ts">

import { useI18n } from '@/i18n';

import CommonModal from '@/components/common/CommonModal.vue';
import ColumnsSection from '@/components/settings/ColumnsSection.vue';
import FoldersSection from '@/components/settings/FoldersSection.vue';
import LibrariesSection from '@/components/settings/LibrariesSection.vue';
import TransferSection from '@/components/settings/TransferSection.vue';

const emit = defineEmits<{ close: [] }>();

const { t } = useI18n();

</script>

<template>
  <CommonModal :title="t.settings" @close="emit('close')">
    <LibrariesSection />
    <FoldersSection />
    <ColumnsSection />
    <TransferSection />
  </CommonModal>
</template>
