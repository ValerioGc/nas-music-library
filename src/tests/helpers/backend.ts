import { vi } from 'vitest';
import type { Library, LibraryStatus, Track } from '@/types/library';

type Answer = unknown | ((body: unknown, url: URL) => unknown);

export interface Refusal {
  refuse: number;
  error?: string;
}

export const refusal = (refuse: number, error?: string): Refusal => ({ refuse, error });

function isRefusal(answer: unknown): answer is Refusal {
  return typeof answer === 'object' && answer !== null && 'refuse' in answer;
}

function read(body: unknown): unknown {
  return typeof body === 'string' && body ? JSON.parse(body) : body;
}

/** Stands in for the backend. Each route is `METHOD path`, and an unknown one is not found. */
export function stubBackend(routes: Record<string, Answer>) {
  const calls: { route: string; url: URL; body: unknown }[] = [];
  const fetch = vi.fn(async (address: string, init: RequestInit = {}) => {
    const url = new URL(address, 'http://nas/');
    const route = `${init.method ?? 'GET'} ${url.pathname.replace('/api/', '')}`;
    const body = read(init.body);
    calls.push({ route, url, body });
    const known = routes[route];
    const answer = route in routes ? known : refusal(404, 'not_found');
    const value: unknown = typeof answer === 'function' ? answer(body, url) : answer;
    return isRefusal(value)
      ? new Response(JSON.stringify({ error: value.error }), { status: value.refuse })
      : new Response(JSON.stringify(value ?? null));
  });
  vi.stubGlobal('fetch', fetch);

  return {
    routes,
    calls,
    /** Bodies sent to a route. */
    sent: (route: string) => calls.filter((call) => call.route === route).map(({ body }) => body),
  };
}

export const status = (values: Partial<LibraryStatus> = {}): LibraryStatus => ({
  scanning: false,
  done: 0,
  total: 0,
  revision: 1,
  offline: [],
  ...values,
});

export const libraryOf = (id: number, values: Partial<Library> = {}): Library => ({
  id,
  name: `Library ${id}`,
  trackCount: 0,
  folders: [],
  ...values,
});

/** Routes of a NAS with one library that holds the given tracks. */
export function oneLibrary(tracks: Track[], library = libraryOf(1)): Record<string, Answer> {
  return {
    'GET libraries': [library],
    'GET volumes': [{ id: 'disk', name: 'Disco' }],
    'GET libraries/1/status': status(),
    'GET libraries/1/tracks': tracks,
    'GET documents/preferences': null,
    'PUT documents/preferences': null,
  };
}
