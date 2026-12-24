import { normalized } from '@/services/text';
import type { Track } from '@/types/library';

function fileName(path: string): string {
  const name = path.slice(path.lastIndexOf('/') + 1);
  const dot = name.lastIndexOf('.');
  return normalized(dot > 0 ? name.slice(0, dot) : name);
}

/** Two tracks that share a key are copies of the same song. */
function keysOf(track: Track): string[] {
  const keys = [`file\n${fileName(track.path)}`];
  // Without an artist, the same title is not enough to tell a copy.
  if (track.artist) {
    keys.push(`title\n${normalized(track.title)}\n${normalized(track.artist)}`);
  }
  return keys;
}

/** Groups the copies of the same song, told by title and artist or by the name of the file. */
export function duplicateGroups(tracks: Track[]): Track[][] {
  const parents = tracks.map((_, index) => index);
  const seen = new Map<string, number>();

  function rootOf(index: number): number {
    let root = index;
    while (parents[root] !== root) {
      parents[root] = parents[parents[root]];
      root = parents[root];
    }
    return root;
  }

  tracks.forEach((track, index) => {
    for (const key of keysOf(track)) {
      const first = seen.get(key);
      if (first === undefined) {
        seen.set(key, index);
      } else {
        parents[rootOf(index)] = rootOf(first);
      }
    }
  });

  const groups = new Map<number, Track[]>();
  tracks.forEach((track, index) => {
    const root = rootOf(index);
    groups.set(root, [...(groups.get(root) ?? []), track]);
  });

  return [...groups.values()]
    .filter((group) => group.length > 1)
    .sort((left, right) => left[0].title.localeCompare(right[0].title));
}
