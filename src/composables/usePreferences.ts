import { storedDocument } from '@valeriogc/nas-base-app';
import type { CoverSize, OptionalColumn, SortColumn, SortState, ViewMode } from '@/types/library';

export const OPTIONAL_COLUMNS: OptionalColumn[] = [
  'artist',
  'album',
  'year',
  'genre',
  'duration',
  'added',
];

export const COVER_SIZES: CoverSize[] = ['small', 'medium', 'large'];

const SORT_COLUMNS: SortColumn[] = ['title', ...OPTIONAL_COLUMNS];
const DEFAULT_COLUMNS: OptionalColumn[] = ['artist', 'album', 'year', 'duration'];
const DEFAULT_VOLUME = 0.8;

export interface Preferences {
  libraryId: number | null;
  view: ViewMode;
  coverSize: CoverSize;
  sort: SortState;
  columns: OptionalColumn[];
  volume: number;
}

function parseSort(saved: unknown): SortState {
  const { column, direction } = (saved ?? {}) as Partial<SortState>;
  return {
    column: column && SORT_COLUMNS.includes(column) ? column : 'title',
    direction: direction === 'desc' ? 'desc' : 'asc',
  };
}

export function parsePreferences(saved: unknown): Preferences {
  const { libraryId, view, coverSize, sort, columns, volume } = (saved ??
    {}) as Partial<Preferences>;
  return {
    libraryId: typeof libraryId === 'number' ? libraryId : null,
    view: view === 'grid' ? 'grid' : 'list',
    coverSize: coverSize && COVER_SIZES.includes(coverSize) ? coverSize : 'medium',
    sort: parseSort(sort),
    columns: Array.isArray(columns)
      ? OPTIONAL_COLUMNS.filter((column) => columns.includes(column))
      : DEFAULT_COLUMNS,
    volume: typeof volume === 'number' && volume >= 0 && volume <= 1 ? volume : DEFAULT_VOLUME,
  };
}

const stored = storedDocument('preferences', { parse: parsePreferences });

/** Preferences kept by the backend, shared by every device. */
export function usePreferences() {
  return { preferences: stored.value, loadPreferences: stored.load };
}
