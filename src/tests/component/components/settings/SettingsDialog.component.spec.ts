import { flushPromises, type VueWrapper } from '@vue/test-utils';
import { afterEach, describe, expect, it, vi } from 'vitest';
import SettingsDialog from '@/components/settings/SettingsDialog.vue';
import { usePreferences } from '@/composables/usePreferences';
import { downloadText } from '@/services/download';
import { pickNasFolder } from '@/services/nasShell';
import { useLibraryStore } from '@/stores/libraryStore';
import { libraryOf, refusal, status } from '@tests/helpers/backend';
import { track } from '@tests/helpers/tracks';
import {
  byId,
  chooseFile,
  click,
  exists,
  mountInPage,
  openLibrary,
  submit,
  type,
} from '../../helpers/mount';
import { setMobile } from '../../helpers/viewport';

vi.mock('@/services/download', () => ({ downloadText: vi.fn() }));
vi.mock('@/services/nasShell', () => ({ pickNasFolder: vi.fn(), pickNasTracks: vi.fn() }));

let dialog: VueWrapper;

async function open(folders: string[] = ['/disk/Music']) {
  const backend = await openLibrary([track(1)], libraryOf(1, { name: 'Musica', folders }));
  dialog = mountInPage(SettingsDialog);
  return backend;
}

const disabled = (testid: string) => (byId(testid) as HTMLButtonElement).disabled;

afterEach(() => {
  dialog.unmount();
  vi.unstubAllGlobals();
  vi.clearAllMocks();
});

describe('the libraries', () => {
  it('renames the open one and keeps the last one', async () => {
    const backend = await open();
    backend.routes['PUT libraries/1'] = null;
    expect([disabled('library_rename'), disabled('library_delete')]).toEqual([true, true]);
    await type('library_name', 'Jazz');
    await submit('library_rename');
    expect(backend.sent('PUT libraries/1')).toEqual([{ name: 'Jazz' }]);
  });

  it('creates one, tells a name already taken and deletes it', async () => {
    const backend = await open();
    backend.routes['POST libraries'] = refusal(409, 'name_taken');
    await type('library_new_name', 'Musica');
    await submit('library_create');
    expect(dialog.text()).toContain('Esiste già una libreria con questo nome.');
    backend.routes['POST libraries'] = libraryOf(2);
    backend.routes['GET libraries'] = [libraryOf(1), libraryOf(2)];
    backend.routes['GET libraries/2/status'] = status();
    backend.routes['GET libraries/2/tracks'] = [];
    backend.routes['DELETE libraries/2'] = null;
    await submit('library_create');
    expect(useLibraryStore().libraryId).toBe(2);
    expect((byId('library_new_name') as HTMLInputElement).value).toBe('');
    await click('library_delete');
    backend.routes['GET libraries'] = [libraryOf(1)];
    await click('library_delete_confirm');
    expect(useLibraryStore().libraryId).toBe(1);
    expect(exists('library_delete_confirm')).toBe(false);
  });
});

describe('the folders', () => {
  it('removes one after a confirmation', async () => {
    const backend = await open();
    backend.routes['DELETE libraries/1/folders'] = null;
    expect(byId('followed_folder').textContent).toContain('Disco/Music');
    await click('folder_remove');
    expect(document.body.textContent).toContain('I brani della cartella Disco/Music');
    await click('folder_remove_confirm');
    const removal = backend.calls.find(({ route }) => route === 'DELETE libraries/1/folders');
    expect(removal?.url.searchParams.get('path')).toBe('/disk/Music');
  });

  it('adds one, looks for changes and marks what is out of reach', async () => {
    const backend = await open();
    backend.routes['POST libraries/1/scan'] = null;
    backend.routes['POST libraries/1/folders'] = refusal(409, 'already_added');
    await click('library_scan');
    expect(backend.sent('POST libraries/1/scan')).toHaveLength(1);
    vi.mocked(pickNasFolder).mockResolvedValue('/disk/Music');
    await click('folder_add');
    expect(dialog.text()).toContain('La cartella fa già parte della libreria.');
    useLibraryStore().status = status({ offline: ['/disk/Music'] });
    await flushPromises();
    expect(byId('followed_folder').textContent).toContain('Non raggiungibile');
  });

  it('tells when there are none', async () => {
    await open([]);
    expect(dialog.text()).toContain('Nessuna cartella sincronizzata');
  });
});

describe('the columns', () => {
  it('are left out on a phone, where the list has none', async () => {
    setMobile(true);
    await open();
    expect(exists('column_genre')).toBe(false);
  });

  it('chooses what the list shows', async () => {
    await open();
    await click('column_genre');
    expect(usePreferences().preferences.value.columns).toContain('genre');
    await click('column_artist');
    expect(usePreferences().preferences.value.columns).not.toContain('artist');
  });
});

describe('import and export', () => {
  it('saves the library and the lists of its tracks', async () => {
    const backend = await open();
    backend.routes['GET libraries/1/export'] = { app: 'nas-music-library' };
    await click('export_library');
    await click('export_csv');
    await click('export_txt');
    const saved = vi.mocked(downloadText).mock.calls;
    expect(saved.map(([name, , format]) => [name, format])).toEqual([
      ['Musica.json', 'application/json'],
      ['Musica.csv', 'text/csv'],
      ['Musica.txt', 'text/plain'],
    ]);
    expect(JSON.parse(saved[0][1])).toEqual({ app: 'nas-music-library' });
  });

  it('asks how to import a library', async () => {
    const backend = await open();
    backend.routes['POST libraries/1/import'] = null;
    const file = Object.assign(new File([], 'old.json'), { text: async () => '{"app":"x"}' });
    await chooseFile('import_input', file);
    expect(byId('import_confirm').textContent).toContain('Importare la libreria old.json?');
    await click('import_merge');
    expect(exists('import_confirm')).toBe(false);
    await chooseFile('import_input', file);
    await click('import_replace');
    const modes = backend.calls
      .filter(({ route }) => route === 'POST libraries/1/import')
      .map(({ url }) => url.searchParams.get('mode'));
    expect(modes).toEqual(['merge', 'replace']);
    backend.routes['POST libraries/1/import'] = refusal(400, 'invalid_import');
    await chooseFile('import_input', file);
    await click('import_merge');
    expect(dialog.text()).toContain('Il file non contiene una libreria valida.');
  });

  it('closes', async () => {
    await open();
    await click('modal_close');
    expect(dialog.emitted('close')).toHaveLength(1);
  });
});
