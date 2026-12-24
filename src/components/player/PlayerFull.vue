<script setup lang="ts">

import { computed } from 'vue';
import { NasModal } from '@valeriogc/nas-base-app';
import { useI18n } from '@/i18n';
import { formatDuration } from '@/services/tracks';
import { usePlayerStore } from '@/stores/playerStore';
import type { GroupSection, Track } from '@/types/library';

import IconButton from '@/components/common/IconButton.vue';
import CoverImage from '@/components/library/CoverImage.vue';
import PlayerControls from '@/components/player/PlayerControls.vue';
import PlayerProgress from '@/components/player/PlayerProgress.vue';
import PlayerVolume from '@/components/player/PlayerVolume.vue';
import closeIcon from '@/assets/icons/close.svg?url';
import collapseIcon from '@/assets/icons/collapse.svg?url';
import stopIcon from '@/assets/icons/stop.svg?url';

/** Tracks of the queue shown after the current one. */
const SHOWN = 50;

const props = defineProps<{ track: Track }>();
const emit = defineEmits<{ open: [section: GroupSection] }>();

const { t } = useI18n();
const player = usePlayerStore();

const upcoming = computed(() => player.upcoming.slice(0, SHOWN));
const inLibrary = computed(() => props.track.id !== 0);
const details = computed(() => {
  const { artist, album, genre } = props.track;
  const values: [GroupSection, string | null][] = [
    ['artists', artist],
    ['albums', album],
    ['genres', genre],
  ];
  return values.filter(([, value]) => value !== null);
});

</script>

<template>
  <NasModal
    class="player_modal"
    :label="t.player.label"
    data-testid="player_full"
    @close="player.expanded = false"
  >
    <section class="player_full">
      <header class="player_heading">
        <IconButton
          :icon="collapseIcon"
          :label="t.player.collapse"
          data-testid="player_collapse"
          @click="player.expanded = false"
        />
        <IconButton
          :icon="closeIcon"
          :label="t.player.close"
          data-testid="player_full_close"
          @click="player.close()"
        />
      </header>

      <div class="player_body modal_body">
        <div class="player_now">
          <CoverImage class="player_cover" :track="track" />
          <h2>{{ track.title }}</h2>
          <p class="player_details">
            <template v-for="[section, value] in details" :key="section">
              <button
                v-if="inLibrary"
                type="button"
                class="player_link"
                :data-testid="`player_open_${section}`"
                @click="emit('open', section)"
              >
                {{ value }}
              </button>
              <span v-else>{{ value }}</span>
            </template>
            <span v-if="track.year">{{ track.year }}</span>
          </p>
        </div>

        <div v-if="upcoming.length > 0" class="player_queue">
          <h3>{{ t.player.upcoming }}</h3>
          <ol>
            <li v-for="(item, index) in upcoming" :key="`${index}_${item.id}`">
              <button
                type="button"
                class="queue_item"
                data-testid="queue_item"
                @click="player.jumpTo(item)"
              >
                <CoverImage class="queue_cover" :track="item" small />
                <span class="queue_text">
                  <strong>{{ item.title }}</strong>
                  <small>{{ item.artist ?? t.unknown.artists }}</small>
                </span>
                <small>{{ formatDuration(item.durationMs) }}</small>
              </button>
            </li>
          </ol>
        </div>
      </div>

      <footer class="player_footer">
        <p v-if="player.error" class="player_error" role="alert">
          {{ t.player.errors[player.error] }}
        </p>
        <PlayerProgress />
        <div class="player_actions">
          <IconButton
            :icon="stopIcon"
            :label="t.player.stop"
            data-testid="player_stop"
            @click="player.stop()"
          />
          <PlayerControls />
          <PlayerVolume />
        </div>
      </footer>
    </section>
  </NasModal>
</template>

<style scoped lang="scss">

.player_modal {
  --nas-modal-height: 100dvh;
}

.player_full {
  width: 100%;
  border: 1px solid var(--nas-border);
  border-radius: 12px;
  background: var(--nas-surface);
  color: var(--nas-foreground);
}

.player_heading {
  display: flex;
  justify-content: space-between;
  padding: 12px 16px 0;
}

.player_body {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 24px 56px;
  padding: 8px 28px 20px;
}

.player_now {
  flex: 0 1 380px;
  min-width: 0;
  text-align: center;

  h2 {
    margin: 18px 0 4px;
    font-size: 24px;
    overflow-wrap: anywhere;
  }

  .player_cover {
    width: min(100%, 46vh);
    margin-inline: auto;
  }
}

.player_details {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 4px 14px;
  margin: 0;
  color: var(--nas-muted);
}

.player_link {
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--accent);

  &:hover {
    text-decoration: underline;
  }
}

.player_queue {
  flex: 1 1 300px;
  max-width: 520px;
  min-width: 0;

  h3 {
    margin: 0 0 8px;
    color: var(--nas-muted);
    font-size: 14px;
  }

  ol {
    @extend %reset_list;
  }
}

.queue_item {
  @extend %fx_row_center;
  gap: 12px;
  width: 100%;
  padding: 6px 8px;
  border: 0;
  border-radius: 8px;
  background: transparent;
  color: var(--nas-foreground);
  text-align: start;

  &:hover {
    background: var(--nas-hover);
  }

  small {
    color: var(--nas-muted);
  }
}

.queue_cover {
  width: 40px;
}

.queue_text {
  flex: 1;
  min-width: 0;

  strong,
  small {
    @extend %text_ellipsis;
    display: block;
  }
}

.player_footer {
  display: grid;
  gap: 10px;
  padding: 14px 28px 20px;
  border-top: 1px solid var(--nas-border);
}

.player_actions {
  @extend %fx_between;
  flex-wrap: wrap;
  gap: 12px;
}

.player_error {
  margin: 0;
  color: var(--nas-error);
  text-align: center;
}

@media (max-width: $nas_mobile_breakpoint) {
  .player_modal {
    padding: 0;
  }

  .player_modal[open] > .player_full {
    height: 100dvh;
    max-height: none;
    border: 0;
    border-radius: 0;
  }

  .player_body {
    flex-flow: column;
    align-items: center;
    justify-content: flex-start;
    padding: 4px 20px 16px;
  }

  .player_now {
    flex: none;
    width: 100%;

    .player_cover {
      width: min(78vw, 40vh);
    }
  }

  .player_queue {
    flex: none;
    width: 100%;
  }

  .player_footer {
    padding: 12px 20px 16px;
  }

  // The volume of a phone has its own keys, so only the mute is kept.
  .player_actions {
    flex-wrap: nowrap;

    :deep(input) {
      display: none;
    }
  }
}

</style>
