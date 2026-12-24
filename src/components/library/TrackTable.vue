<script setup lang="ts">

import { computed, ref, toRef } from 'vue';
import { storeToRefs } from 'pinia';
import { useVirtualList } from '@/composables/useVirtualList';
import { useI18n } from '@/i18n';
import { fill } from '@/services/text';
import { formatDuration } from '@/services/tracks';
import { usePlayerStore } from '@/stores/playerStore';
import type { OptionalColumn, SortColumn, SortState, Track } from '@/types/library';

import IconButton from '@/components/common/IconButton.vue';
import CoverImage from '@/components/library/CoverImage.vue';
import editIcon from '@/assets/icons/edit.svg?url';
import pauseIcon from '@/assets/icons/pause.svg?url';
import playIcon from '@/assets/icons/play.svg?url';

const ROW_HEIGHT = 56;

const COLUMN_WIDTHS: Record<SortColumn, string> = {
  title: 'minmax(0, 2fr)',
  artist: 'minmax(0, 1.3fr)',
  album: 'minmax(0, 1.3fr)',
  year: '64px',
  genre: 'minmax(0, 1fr)',
  duration: '80px',
  added: '110px',
};

const props = defineProps<{
  tracks: Track[];
  columns: OptionalColumn[];
  /** `null` when the tracks follow the order of the record. */
  sort: SortState | null;
  selected: Set<number>;
  /** Shows two lines for a track in place of the columns, and plays it with a tap. */
  compact: boolean;
  /** Whether a tap selects, in the compact list. */
  selecting: boolean;
}>();

const emit = defineEmits<{
  play: [track: Track];
  edit: [track: Track];
  sort: [column: SortColumn];
  select: [ids: Set<number>];
}>();

const { locale, t } = useI18n();
const player = usePlayerStore();
const { current, playing } = storeToRefs(player);

const count = computed(() => props.tracks.length);
const { container, range, offset, total, onScroll, scrollToTop } = useVirtualList(
  count,
  toRef(ROW_HEIGHT),
);

const shown = computed(() => props.tracks.slice(range.value.start, range.value.end));
const shownColumns = computed(() =>
  props.compact ? props.columns.filter((column) => column === 'duration') : props.columns,
);
const headings = computed<SortColumn[]>(() => ['title', ...shownColumns.value]);
const showsBoxes = computed(() => !props.compact || props.selecting);
const showsEdit = computed(() => !props.compact || !props.selecting);
const template = computed(() => {
  if (!props.compact) {
    const widths = headings.value.map((column) => COLUMN_WIDTHS[column]);
    return ['32px', '44px', ...widths, '40px'].join(' ');
  }
  return [
    ...(showsBoxes.value ? ['24px'] : []),
    '44px',
    'minmax(0, 1fr)',
    ...shownColumns.value.map(() => 'auto'),
    ...(showsEdit.value ? ['36px'] : []),
  ].join(' ');
});

const allSelected = computed(
  () => count.value > 0 && props.tracks.every((track) => props.selected.has(track.id)),
);
/** Last track selected, from which a selection with Shift goes on. */
const anchor = ref<number | null>(null);

function sortState(column: SortColumn) {
  if (props.sort?.column !== column) {
    return undefined;
  }
  return props.sort.direction === 'asc' ? 'ascending' : 'descending';
}

function text(track: Track, column: OptionalColumn): string {
  switch (column) {
    case 'duration':
      return formatDuration(track.durationMs);
    case 'added':
      return new Date(track.addedAt).toLocaleDateString(locale.value);
    default:
      return String(track[column] ?? '');
  }
}

const isCurrent = (track: Track) => current.value?.id === track.id;

function toggle(track: Track, extend: boolean) {
  const ids = new Set(props.selected);
  const place = props.tracks.indexOf(track);
  const from = extend ? props.tracks.findIndex((item) => item.id === anchor.value) : -1;
  const select = !ids.has(track.id);
  const range =
    from < 0 ? [track] : props.tracks.slice(Math.min(from, place), Math.max(from, place) + 1);
  range.forEach((item) => (select ? ids.add(item.id) : ids.delete(item.id)));
  anchor.value = track.id;
  emit('select', ids);
}

function toggleAll() {
  emit('select', new Set(allSelected.value ? [] : props.tracks.map((track) => track.id)));
}

function playOrPause(track: Track) {
  if (isCurrent(track)) {
    void player.toggle();
  } else {
    emit('play', track);
  }
}

/** A touch screen has no double click, so a tap on the row does what is expected of it. */
function tap(track: Track) {
  if (!props.compact) {
    return;
  }
  if (props.selecting) {
    toggle(track, false);
  } else {
    playOrPause(track);
  }
}

/** Starts a selection with a long press. */
function hold(event: Event, track: Track) {
  if (props.compact && !props.selecting) {
    event.preventDefault();
    toggle(track, false);
  }
}

defineExpose({ scrollToTop });

</script>

<template>
  <div
    ref="container"
    class="table"
    :class="{ is_compact: compact }"
    role="table"
    :aria-label="t.sections.tracks"
    :aria-rowcount="compact ? count : count + 1"
    data-testid="track_table"
    @scroll.passive="onScroll"
  >
    <div
      v-if="!compact"
      class="row row_heading"
      role="row"
      :style="{ '--track_columns': template }"
    >
      <span role="columnheader">
        <input
          type="checkbox"
          :checked="allSelected"
          :aria-label="t.selectAll"
          data-testid="select_all"
          @change="toggleAll"
        />
      </span>
      <span role="columnheader" :aria-label="t.editor.cover"></span>
      <span
        v-for="column in headings"
        :key="column"
        role="columnheader"
        :aria-sort="sortState(column)"
      >
        <button
          type="button"
          class="heading_button"
          :data-testid="`sort_${column}`"
          @click="emit('sort', column)"
        >
          {{ t.columns[column] }}
        </button>
      </span>
      <span role="columnheader" :aria-label="t.edit"></span>
    </div>

    <div class="rows" role="rowgroup" :style="{ height: `${total}px` }">
      <div :style="{ transform: `translateY(${offset}px)` }">
        <div
          v-for="(track, index) in shown"
          :key="track.id"
          class="row"
          role="row"
          :class="{
            is_active: isCurrent(track),
            is_selected: selected.has(track.id),
            is_missing: track.missing,
          }"
          :aria-rowindex="range.start + index + (compact ? 1 : 2)"
          :style="{ '--track_columns': template, height: `${ROW_HEIGHT}px` }"
          data-testid="track_row"
          @click="tap(track)"
          @dblclick="!compact && emit('play', track)"
          @contextmenu="hold($event, track)"
        >
          <span v-if="showsBoxes" role="cell">
            <input
              type="checkbox"
              :checked="selected.has(track.id)"
              :aria-label="fill(t.select, { title: track.title })"
              data-testid="track_select"
              @click.stop="toggle(track, $event.shiftKey)"
            />
          </span>
          <span class="cell_cover" role="cell">
            <CoverImage :track="track" small />
            <IconButton
              class="cell_play"
              :icon="isCurrent(track) && playing ? pauseIcon : playIcon"
              :label="
                fill(isCurrent(track) && playing ? t.pauseTrack : t.playTrack, {
                  title: track.title,
                })
              "
              data-testid="track_play"
              @click.stop="selecting ? toggle(track, false) : playOrPause(track)"
              @dblclick.stop
            />
          </span>
          <span class="cell_title" role="cell" :title="track.title">
            <strong>{{ track.title }}</strong>
            <small v-if="track.missing">{{ t.missing }}</small>
            <small v-else-if="compact">{{ track.artist ?? t.unknown.artists }}</small>
          </span>
          <span
            v-for="column in shownColumns"
            :key="column"
            role="cell"
            class="cell"
            :title="text(track, column)"
          >
            {{ text(track, column) }}
          </span>
          <span v-if="showsEdit" role="cell">
            <IconButton
              :icon="editIcon"
              :label="fill(t.editTrack, { title: track.title })"
              :disabled="track.missing"
              data-testid="track_edit"
              @click.stop="emit('edit', track)"
              @dblclick.stop
            />
          </span>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped lang="scss">

.table {
  height: 100%;
  overflow: auto;
}

.row {
  display: grid;
  grid-template-columns: var(--track_columns);
  align-items: center;
  gap: 12px;
  padding: 0 12px;
  border-bottom: 1px solid var(--nas-border);

  &:hover {
    background: var(--nas-hover);
  }

  &.is_selected {
    background: var(--accent-soft);
  }

  &.is_missing {
    color: var(--nas-muted);
  }

  &.is_active strong {
    color: var(--accent);
  }
}

.row_heading {
  position: sticky;
  z-index: 1;
  top: 0;
  height: 40px;
  background: var(--nas-background);

  &:hover {
    background: var(--nas-background);
  }
}

.heading_button {
  @extend %text_ellipsis;
  max-width: 100%;
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--nas-muted);
  font-size: 13px;
  font-weight: 600;
}

[aria-sort] .heading_button {
  color: var(--accent);

  &::after {
    content: ' ↑';
  }
}

[aria-sort='descending'] .heading_button::after {
  content: ' ↓';
}

.cell {
  @extend %text_ellipsis;
  color: var(--nas-muted);
  font-size: 14px;
}

.cell_cover {
  position: relative;
  width: 40px;
  height: 40px;

  .cell_play {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    background: var(--nas-surface);
    color: var(--nas-foreground);
    opacity: 0;
  }

  .cell_play:focus-visible {
    opacity: 0.9;
  }
}

.row:hover .cell_play,
.is_active .cell_play {
  opacity: 0.9;
}

.cell_title {
  min-width: 0;

  strong,
  small {
    @extend %text_ellipsis;
    display: block;
  }

  strong {
    font-weight: 600;
  }

  small {
    color: var(--nas-muted);
  }
}

.is_compact {
  .row {
    padding: 0 4px;
    border: 0;
    border-radius: 8px;
    user-select: none;
  }

  // The whole row plays, so the cover stays in sight unless it is the current track.
  .row:not(.is_active) .cell_play:not(:focus-visible) {
    opacity: 0;
  }
}

@media (hover: none) {
  .table:not(.is_compact) .cell_play {
    opacity: 0.8;
  }
}

</style>
