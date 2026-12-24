import type {
  EditOutcome,
  ImportMode,
  Library,
  LibraryStatus,
  TagChanges,
  Track,
} from '@/types/library';

/** Refusal of the backend, with the code the catalogue translates. */
export class ApiError extends Error {
  constructor(readonly code: string) {
    super(code);
    this.name = 'ApiError';
  }
}

export function errorCode(error: unknown): string {
  return error instanceof ApiError ? error.code : 'internal';
}

async function request<T>(path: string, method = 'GET', body?: BodyInit, type?: string) {
  let response: Response;
  try {
    response = await fetch(`api/${path}`, {
      method,
      headers: type ? { 'Content-Type': type } : {},
      body,
    });
  } catch {
    throw new ApiError('connection');
  }

  const answer: unknown = await response.json().catch(() => null);
  if (!response.ok) {
    const code = (answer as { error?: unknown } | null)?.error;
    throw new ApiError(typeof code === 'string' ? code : 'internal');
  }

  return answer as T;
}

function send<T>(path: string, method: string, body: unknown = {}) {
  return request<T>(path, method, JSON.stringify(body), 'application/json');
}

export const fetchLibraries = () => request<Library[]>('libraries');
export const createLibrary = (name: string) => send<Library>('libraries', 'POST', { name });
export const renameLibrary = (id: number, name: string) =>
  send<Library>(`libraries/${id}`, 'PUT', { name });
export const deleteLibrary = (id: number) => send<null>(`libraries/${id}`, 'DELETE');

export const fetchTracks = (id: number) => request<Track[]>(`libraries/${id}/tracks`);
export const fetchStatus = (id: number) => request<LibraryStatus>(`libraries/${id}/status`);
export const scanLibrary = (id: number) => send<null>(`libraries/${id}/scan`, 'POST');

export const addFolder = (id: number, path: string) =>
  send<Library>(`libraries/${id}/folders`, 'POST', { path });
export const removeFolder = (id: number, path: string) =>
  send<Library>(`libraries/${id}/folders?${new URLSearchParams({ path })}`, 'DELETE');
export const addFiles = (id: number, paths: string[]) =>
  send<null>(`libraries/${id}/files`, 'POST', { paths });
export const removeTracks = (id: number, ids: number[]) =>
  send<null>(`libraries/${id}/tracks`, 'DELETE', { ids });

export const exportLibrary = (id: number) => request<object>(`libraries/${id}/export`);
export const importLibrary = (id: number, content: string, mode: ImportMode) =>
  request<Library>(`libraries/${id}/import?mode=${mode}`, 'POST', content, 'application/json');

export const writeTags = (ids: number[], changes: TagChanges) =>
  send<EditOutcome>('tracks/tags', 'PUT', { ids, changes });

/** Replaces the cover of the tracks, or removes it without a picture. */
export const writeCover = (ids: number[], picture: Blob | null) =>
  request<EditOutcome>(
    `tracks/cover?ids=${ids.join(',')}`,
    picture ? 'PUT' : 'DELETE',
    picture ?? undefined,
    'application/octet-stream',
  );

/** Reads a file opened from File Manager, which may belong to no library. */
export const fetchFile = (path: string) => request<Track>(`file?${new URLSearchParams({ path })}`);

/** Address of what a track plays or shows. It changes with the file, so the browser can keep it. */
function mediaUrl(track: Track, kind: 'audio' | 'cover'): string {
  const version = String(track.modified);
  return track.id === 0
    ? `api/file/${kind}?${new URLSearchParams({ path: track.path, v: version })}`
    : `api/tracks/${track.id}/${kind}?v=${version}`;
}

export const audioUrl = (track: Track) => mediaUrl(track, 'audio');

/** Address of the cover, `small` where it is only a few pixels wide. */
export function coverUrl(track: Track, small = false): string | null {
  return track.hasCover ? `${mediaUrl(track, 'cover')}${small ? '&size=small' : ''}` : null;
}
