<script setup lang="ts">

import { computed, onBeforeUnmount, ref, watch } from 'vue';
import { useI18n } from '@/i18n';
import type { Track } from '@/types/library';

import CoverImage from '@/components/library/CoverImage.vue';

const MAX_BYTES = 5 * 1024 * 1024;
const ACCEPTED = ['image/png', 'image/jpeg'];

const props = defineProps<{ tracks: Track[]; disabled: boolean }>();

/** Picture to write, `null` to remove the cover and `undefined` to leave it as it is. */
const cover = defineModel<File | null | undefined>({ required: true });

const { t } = useI18n();
const input = ref<HTMLInputElement | null>(null);
const refused = ref(false);
const preview = ref<string | null>(null);

/** Cover shown before any change. Several tracks show one only when they come from one album. */
const shown = computed(() => {
  const [first] = props.tracks;
  const sameAlbum = props.tracks.every((track) => track.album === first.album);
  return cover.value === undefined && sameAlbum ? first : null;
});
const removable = computed(
  () => cover.value !== null && (cover.value || props.tracks.some((track) => track.hasCover)),
);

function release() {
  if (preview.value) {
    URL.revokeObjectURL(preview.value);
    preview.value = null;
  }
}

watch(cover, (picture) => {
  release();
  preview.value = picture ? URL.createObjectURL(picture) : null;
});
onBeforeUnmount(release);

function choose(event: Event) {
  const field = event.target as HTMLInputElement;
  const file = field.files?.[0];
  field.value = '';
  if (!file) {
    return;
  }
  refused.value = !ACCEPTED.includes(file.type) || file.size > MAX_BYTES;
  if (!refused.value) {
    cover.value = file;
  }
}

</script>

<template>
  <div class="cover_field">
    <img v-if="preview" class="cover_preview" :src="preview" alt="" data-testid="cover_preview" />
    <CoverImage v-else class="cover_preview" :track="shown" />

    <div class="cover_actions">
      <span>{{ t.editor.cover }}</span>
      <input
        ref="input"
        type="file"
        hidden
        :aria-label="t.editor.chooseCover"
        :accept="ACCEPTED.join(',')"
        data-testid="cover_input"
        @change="choose"
      />
      <button
        type="button"
        class="app_button app_button--small"
        :disabled="disabled"
        @click="input?.click()"
      >
        {{ t.editor.chooseCover }}
      </button>
      <button
        v-if="removable"
        type="button"
        class="app_button app_button--small"
        :disabled="disabled"
        data-testid="cover_remove"
        @click="cover = null"
      >
        {{ t.editor.removeCover }}
      </button>
      <small v-if="refused" class="tone_text_error" role="alert">{{
        t.errors.invalid_cover
      }}</small>
      <small v-else>{{ t.editor.coverHint }}</small>
    </div>
  </div>
</template>

<style scoped lang="scss">

.cover_field {
  @extend %fx_row_center;
  gap: 16px;
}

.cover_preview {
  width: 120px;
  height: 120px;
  border-radius: 8px;
  object-fit: cover;
}

.cover_actions {
  display: grid;
  justify-items: start;
  gap: 8px;

  span {
    font-weight: 600;
  }

  small {
    color: var(--nas-muted);
  }
}

</style>
