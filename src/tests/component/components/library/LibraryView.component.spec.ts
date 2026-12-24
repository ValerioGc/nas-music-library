import { flushPromises, type VueWrapper } from '@vue/test-utils';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import LibraryView from '@/components/library/LibraryView.vue';
import { usePreferences } from '@/composables/usePreferences';
import { pickNasFolder, pickNasTracks } from '@/services/nasShell';
import { useLibraryStore } from '@/stores/libraryStore';
import { usePlayerStore } from '@/stores/playerStore';
import type { SectionCode, Track } from '@/types/library';
import { libraryOf, refusal, status } from '@tests/helpers/backend';
import { track } from '@tests/helpers/tracks';
import { byId, choose, click, exists, mountInPage, openLibrary, type } from '../../helpers/mount';
import { setMobile } from '../../helpers/viewport';

vi.mock('@/services/nasShell', () => ({ pickNasFolder: vi.fn(), pickNasTracks: vi.fn() }));

const tracks = [
  track(1, { title: 'Beta', artist: 'Zed', album: 'Late', trackNumber: 2, year: 1999 }),
  track(2, { title: 'Alfa', artist: 'Ann', album: 'Early', manual: true }),
  track(3, { title: 'Gamma', artist: 'Zed', album: 'Late', trackNumber: 1, genre: null }),
];

let view: VueWrapper;

function show(section: SectionCode = 'tracks', group: string | null = null) {
  view = mountInPage(LibraryView, {
    section,
    group,
    'onUpdate:group': (next: string | null) => view.setProps({ group: next }),
  });
}

async function open(section: SectionCode = 'tracks', list: Track[] = tracks) {
  const backend = await openLibrary(list);
  show(section);
  await flushPromises();
  return backend;
}

const rows = () =>
  [...document.querySelectorAll('[data-testid="track_row"] strong')].map((row) => row.textContent);
const cards = () =>
  [...document.querySelectorAll('[data-testid="cover_card"]')].map((card) =>
    card.getAttribute('title'),
  );
const all = (testid: string) => [
  ...document.querySelectorAll<HTMLElement>(`[data-testid="${testid}"]`),
];

beforeEach(() => {
  vi.mocked(pickNasFolder).mockReset();
  vi.mocked(pickNasTracks).mockReset();
});
afterEach(() => {
  view.unmount();
  vi.unstubAllGlobals();
});

describe('the list', () => {
  it('orders by a column and remembers it', async () => {
    await open();
    expect(rows()).toEqual(['Alfa', 'Beta', 'Gamma']);
    expect(view.text()).toContain('3 brani · 3 min');
    await click('sort_title');
    expect(rows()).toEqual(['Gamma', 'Beta', 'Alfa']);
    await click('sort_year');
    expect(rows()[0]).toBe('Beta');
    expect(usePreferences().preferences.value.sort).toEqual({ column: 'year', direction: 'asc' });
    const heading = byId('sort_year').closest('[role="columnheader"]');
    expect(heading?.getAttribute('aria-sort')).toBe('ascending');
  });

  it('searches and keeps the tracks with something missing', async () => {
    await open();
    await type('library_search', 'zed');
    expect(rows()).toEqual(['Beta', 'Gamma']);
    await choose('track_filter', 'incomplete');
    expect(rows()).toEqual(['Gamma']);
    await choose('track_filter', 'cover');
    expect(rows()).toEqual([]);
    await type('library_search', 'nothing');
    expect(exists('no_results')).toBe(true);
  });

  it('plays what is shown, in its order', async () => {
    await open();
    const player = usePlayerStore();
    byId('track_row').dispatchEvent(new MouseEvent('dblclick', { bubbles: true }));
    await flushPromises();
    expect(player.current?.title).toBe('Alfa');
    expect(player.upcoming.map(({ title }) => title)).toEqual(['Beta', 'Gamma']);
    await click('track_play');
    expect(player.playing).toBe(false);
    all('track_play')[2].click();
    await flushPromises();
    expect(player.current?.title).toBe('Gamma');
    await click('play_all');
    expect(player.current?.title).toBe('Alfa');
    await click('shuffle_all');
    expect(player.shuffling).toBe(true);
  });

  it('shows the covers and plays one', async () => {
    await open();
    await click('view_grid');
    expect(cards()).toEqual(['Alfa', 'Beta', 'Gamma']);
    await click('sort_direction');
    expect(cards()).toEqual(['Gamma', 'Beta', 'Alfa']);
    await choose('sort_column', 'artist');
    expect(usePreferences().preferences.value.sort.column).toBe('artist');
    await click('cover_card');
    expect(usePlayerStore().current).not.toBeNull();
    await choose('cover_size', 'large');
    expect(usePreferences().preferences.value.coverSize).toBe('large');
    await click('view_list');
    expect(exists('cover_size')).toBe(false);
    expect(exists('track_table')).toBe(true);
  });

  it('shows an icon in place of a cover that cannot be read', async () => {
    await open('tracks', [track(1)]);
    view.get('.cover img').element.dispatchEvent(new Event('error'));
    await flushPromises();
    expect(view.find('.cover img').exists()).toBe(false);
  });
});

describe('the groups', () => {
  it('opens an album in the order of the record', async () => {
    await open('albums');
    expect(cards()).toEqual(['Early', 'Late']);
    all('cover_card')[1].click();
    await flushPromises();
    expect(view.get('h1').text()).toBe('Late');
    expect(rows()).toEqual(['Gamma', 'Beta']);
    await click('sort_title');
    expect(rows()).toEqual(['Beta', 'Gamma']);
    await click('group_back');
    expect(cards()).toEqual(['Early', 'Late']);
  });

  it('names the tracks without a genre', async () => {
    await open('genres');
    expect(cards()).toEqual(['Rock', 'Genere sconosciuto']);
  });

  it('goes back when the open group has no tracks left', async () => {
    await open('artists');
    await click('cover_card');
    expect(view.get('h1').text()).toBe('Ann');
    useLibraryStore().apply({ updated: [{ ...tracks[1], artist: 'Zed' }], failed: [] });
    await flushPromises();
    expect(cards()).toEqual(['Zed']);
  });
});

describe('the selection', () => {
  it('extends with Shift and is cleared', async () => {
    await open();
    const boxes = all('track_select');
    boxes[0].click();
    boxes[2].dispatchEvent(new MouseEvent('click', { shiftKey: true, bubbles: true }));
    await flushPromises();
    expect(view.text()).toContain('3 brani selezionati');
    await click('selection_play');
    expect(usePlayerStore().queue).toHaveLength(3);
    all('track_select')[1].click();
    await flushPromises();
    expect(view.text()).toContain('2 brani selezionati');
    await click('selection_clear');
    expect(exists('selection_clear')).toBe(false);
    await click('select_all');
    expect(view.text()).toContain('3 brani selezionati');
    await click('select_all');
    expect(exists('selection_clear')).toBe(false);
  });

  it('removes only the files added one by one', async () => {
    const backend = await open();
    await click('select_all');
    expect((byId('selection_remove') as HTMLButtonElement).disabled).toBe(true);
    await click('selection_clear');
    await click('track_select');
    backend.routes['DELETE libraries/1/tracks'] = null;
    await click('selection_remove');
    await click('confirm_removal');
    expect(backend.sent('DELETE libraries/1/tracks')).toEqual([{ ids: [2] }]);
    expect(exists('confirm_removal')).toBe(false);
  });

  it('leaves alone a file a followed folder would add back', async () => {
    await openLibrary([tracks[1]], { ...libraryOf(1), folders: ['/disk/Music'] });
    show();
    await flushPromises();
    await click('track_select');
    expect((byId('selection_remove') as HTMLButtonElement).disabled).toBe(true);
  });

  it('removes together the files out of reach', async () => {
    const gone = { manual: true, missing: true };
    const backend = await open('tracks', [track(1, gone), track(2, gone), track(3)]);
    expect(byId('unreachable_files').textContent).toContain('2 file aggiunti singolarmente');
    backend.routes['DELETE libraries/1/tracks'] = null;
    await click('remove_unreachable');
    expect(document.body.textContent).toContain('Rimuovere 2 brani dalla libreria?');
    expect(document.body.textContent).toContain('vanno aggiunti di nuovo');
    await click('confirm_removal');
    expect(backend.sent('DELETE libraries/1/tracks')).toEqual([{ ids: [1, 2] }]);
  });

  it('waits for the scan before telling that a file is out of reach', async () => {
    const backend = await openLibrary([track(1, { manual: true, missing: true })]);
    backend.routes['GET libraries/1/status'] = status({ scanning: true, revision: 2 });
    await useLibraryStore().start(null);
    show();
    await flushPromises();
    expect(exists('unreachable_files')).toBe(false);
  });

  it('tells why a removal failed', async () => {
    const backend = await open();
    backend.routes['DELETE libraries/1/tracks'] = refusal(409, 'followed');
    await click('track_select');
    await click('selection_remove');
    await click('confirm_removal');
    expect(byId('library_error').textContent).toContain('cartelle sincronizzate');
  });

  it('opens the editor for one track or for the selection', async () => {
    await open();
    await click('track_edit');
    expect(exists('field_title')).toBe(true);
    await click('modal_close');
    await click('select_all');
    await click('selection_edit');
    expect(exists('field_title')).toBe(false);
    expect(exists('field_artist')).toBe(true);
    await click('modal_close');
    expect(exists('selection_clear')).toBe(false);
  });
});

describe('the states', () => {
  it('adds a folder and files to an empty library', async () => {
    const backend = await open('tracks', []);
    backend.routes['POST libraries/1/folders'] = libraryOf(1);
    backend.routes['POST libraries/1/files'] = null;
    expect(exists('library_empty')).toBe(true);
    vi.mocked(pickNasFolder).mockResolvedValue('/disk/Music');
    await click('add_folder');
    expect(backend.sent('POST libraries/1/folders')).toEqual([{ path: '/disk/Music' }]);
    vi.mocked(pickNasTracks).mockResolvedValue(['/disk/a.mp3']);
    await click('add_files');
    expect(backend.sent('POST libraries/1/files')).toEqual([{ paths: ['/disk/a.mp3'] }]);
  });

  it('does nothing when the picker is cancelled and tells when it fails', async () => {
    const backend = await open('tracks', []);
    vi.mocked(pickNasFolder).mockResolvedValue(undefined);
    await click('add_folder');
    vi.mocked(pickNasTracks).mockResolvedValue([]);
    await click('add_files');
    expect(backend.calls.some(({ route }) => route.startsWith('POST'))).toBe(false);
    expect(exists('library_error')).toBe(false);
    vi.mocked(pickNasFolder).mockResolvedValue(null);
    await click('add_folder');
    expect(byId('library_error').textContent).toBe('Selezione dei file non disponibile.');
    vi.mocked(pickNasTracks).mockResolvedValue(null);
    await click('add_files');
    expect(byId('library_error').textContent).toBe('Selezione dei file non disponibile.');
  });

  it('shows a scan and the folders out of reach', async () => {
    await open();
    const library = useLibraryStore();
    library.status = status({ scanning: true, done: 3, total: 9, offline: ['/disk/Music'] });
    await flushPromises();
    expect(byId('scan_progress').textContent).toContain('3 di 9 file');
    expect(byId('offline_folders').textContent).toContain('Una cartella non è raggiungibile');
    library.status = status({ scanning: true });
    await flushPromises();
    expect(byId('scan_progress').textContent).toContain('in corso');
  });

  it('offers another try when the libraries cannot be read', async () => {
    const backend = await openLibrary([]);
    const answer = backend.routes['GET libraries'];
    const library = useLibraryStore();
    library.libraryId = null;
    backend.routes['GET libraries'] = refusal(500);
    await library.start(null);
    show();
    expect(exists('library_unavailable')).toBe(true);
    backend.routes['GET libraries'] = answer;
    await click('library_retry');
    expect(exists('library_unavailable')).toBe(false);
  });

  it('marks a file that cannot be reached', async () => {
    await open('tracks', [track(1, { missing: true })]);
    expect(byId('track_row').textContent).toContain('File non raggiungibile');
    expect((byId('track_edit') as HTMLButtonElement).disabled).toBe(true);
  });

  it('shows every optional column', async () => {
    await openLibrary([track(1)]);
    usePreferences().preferences.value.columns = ['genre', 'added'];
    show();
    await flushPromises();
    expect(byId('track_row').textContent).toContain('Rock');
    expect(byId('track_row').textContent).toContain('1970');
  });
});

describe('the duplicates', () => {
  it('lists the copies and plays one', async () => {
    await open('tracks', [track(1, { title: 'Same' }), track(2, { title: 'Same' })]);
    await click('open_duplicates');
    const group = byId('duplicate_group');
    expect(group.textContent).toContain('Disco/Music/2.mp3');
    group.querySelectorAll('button')[1].click();
    await flushPromises();
    expect(usePlayerStore().current?.id).toBe(2);
    await click('modal_close');
    expect(exists('duplicate_group')).toBe(false);
  });

  it('removes a copy unless its folder is followed', async () => {
    const backend = await open('tracks', [
      track(1, { title: 'Same' }),
      track(2, { title: 'Same', manual: true }),
    ]);
    await click('open_duplicates');
    expect(all('duplicate_remove')).toHaveLength(1);
    expect(byId('modal_close').closest('dialog')?.textContent).toContain('cartelle sincronizzate');
    await click('duplicate_remove');
    expect(document.body.textContent).toContain('Il file Disco/Music/2.mp3 resta sul disco.');
    backend.routes['DELETE libraries/1/tracks'] = refusal(404, 'not_found');
    await click('confirm_removal');
    expect(byId('duplicates_error').textContent).toContain('Elemento non trovato.');
    backend.routes['DELETE libraries/1/tracks'] = null;
    await click('duplicate_remove');
    await click('confirm_removal');
    expect(backend.sent('DELETE libraries/1/tracks')).toEqual([{ ids: [2] }, { ids: [2] }]);
    expect(exists('duplicates_error')).toBe(false);
  });

  it('tells when there are none', async () => {
    await open();
    await click('open_duplicates');
    expect(exists('no_duplicates')).toBe(true);
  });
});

describe('on a phone', () => {
  beforeEach(() => setMobile(true));

  const heading = () => view.get('h1').text();

  it('counts what a section holds and plays a track with a tap', async () => {
    await open();
    const player = usePlayerStore();
    expect(heading()).toBe('3 brani');
    expect(exists('sort_title')).toBe(false);
    expect(byId('track_row').textContent).toContain('Ann');
    await click('track_row');
    expect(player.current?.title).toBe('Alfa');
    byId('track_row').dispatchEvent(new MouseEvent('dblclick', { bubbles: true }));
    expect(player.playing).toBe(true);
    await click('track_row');
    expect(player.playing).toBe(false);
    await click('play_all');
    expect(player.playing).toBe(true);
    await click('shuffle_all');
    expect(player.shuffling).toBe(true);
    await click('track_edit');
    expect(exists('field_title')).toBe(true);
  });

  it('opens a group without the search and goes back', async () => {
    await open('albums');
    expect(heading()).toBe('2 album');
    all('cover_card')[1].click();
    await flushPromises();
    expect(heading()).toBe('Late');
    expect(exists('library_search')).toBe(false);
    await click('group_back');
    expect(heading()).toBe('2 album');
  });

  it('sorts, filters and changes the view from the options', async () => {
    await open();
    await click('open_options');
    await click('sort_direction');
    expect(rows()).toEqual(['Gamma', 'Beta', 'Alfa']);
    await choose('track_filter', 'incomplete');
    expect(rows()).toEqual(['Gamma']);
    expect(view.text()).toContain('Dati mancanti · 1 min');
    await click('view_grid');
    expect(exists('select_tracks')).toBe(false);
    await click('modal_close');
    expect(exists('sort_direction')).toBe(false);
    expect(cards()).toEqual(['Gamma']);
  });

  it('selects from the options and ends when asked to', async () => {
    await open();
    await click('open_options');
    await click('select_tracks');
    expect((byId('selection_play') as HTMLButtonElement).disabled).toBe(true);
    expect(exists('track_edit')).toBe(false);
    await click('track_row');
    await click('track_play');
    expect(usePlayerStore().current).toBeNull();
    expect(view.text()).toContain('0 brani selezionati');
    await click('select_all');
    expect(view.text()).toContain('3 brani selezionati');
    await click('select_all');
    expect(view.text()).toContain('0 brani selezionati');
    await click('selection_clear');
    expect(exists('selection_clear')).toBe(false);
  });

  it('starts a selection with a long press', async () => {
    await open();
    const press = () => {
      const event = new MouseEvent('contextmenu', { bubbles: true, cancelable: true });
      byId('track_row').dispatchEvent(event);
      return event.defaultPrevented;
    };
    expect(press()).toBe(true);
    await flushPromises();
    expect(view.text()).toContain('1 brano selezionato');
    expect(press()).toBe(false);
  });

  it('adds music and looks for duplicates from the options', async () => {
    const backend = await open();
    backend.routes['POST libraries/1/folders'] = libraryOf(1);
    backend.routes['POST libraries/1/files'] = null;
    vi.mocked(pickNasFolder).mockResolvedValue('/disk/Music');
    vi.mocked(pickNasTracks).mockResolvedValue(['/disk/a.mp3']);
    await click('open_options');
    await click('add_folder');
    await click('open_options');
    await click('add_files');
    expect(backend.sent('POST libraries/1/folders')).toHaveLength(1);
    expect(backend.sent('POST libraries/1/files')).toHaveLength(1);
    await click('open_options');
    await click('open_duplicates');
    expect(exists('no_duplicates')).toBe(true);
  });
});
