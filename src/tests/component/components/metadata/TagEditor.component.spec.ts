import type { VueWrapper } from '@vue/test-utils';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import TagEditor from '@/components/metadata/TagEditor.vue';
import { useLibraryStore } from '@/stores/libraryStore';
import type { Track } from '@/types/library';
import { refusal, type stubBackend } from '@tests/helpers/backend';
import { track } from '@tests/helpers/tracks';
import {
  byId,
  chooseFile,
  exists,
  click,
  mountInPage,
  openLibrary,
  submit,
  type,
} from '../../helpers/mount';

const tracks = [track(1), track(2, { artist: 'Other', year: null })];
const picture = (values: Partial<{ type: string; size: number }> = {}) => {
  const file = new File(['picture'], 'cover.png', { type: values.type ?? 'image/png' });
  return values.size ? Object.defineProperty(file, 'size', { value: values.size }) : file;
};

let editor: VueWrapper;
let backend: ReturnType<typeof stubBackend>;

async function edit(list: Track[]) {
  backend = await openLibrary(tracks);
  editor = mountInPage(TagEditor, { tracks: list });
}

beforeEach(() => {
  Object.assign(URL, { createObjectURL: vi.fn(() => 'blob:cover'), revokeObjectURL: vi.fn() });
});
afterEach(() => {
  editor.unmount();
  vi.unstubAllGlobals();
});

describe('TagEditor', () => {
  it('sends only what changed and shows it at once', async () => {
    await edit([tracks[0]]);
    backend.routes['PUT tracks/tags'] = { updated: [track(1, { title: 'New' })], failed: [] };
    expect((byId('editor_save') as HTMLButtonElement).disabled).toBe(true);
    await type('field_title', ' New ');
    await type('field_year', '2024');
    await type('field_genre', '');
    await submit('editor_save');
    expect(backend.sent('PUT tracks/tags')).toEqual([
      { ids: [1], changes: { title: 'New', year: 2024, genre: null } },
    ]);
    expect(useLibraryStore().tracks[0].title).toBe('New');
    expect(editor.emitted('close')).toHaveLength(1);
  });

  it('refuses an empty title and a year that is not one', async () => {
    await edit([tracks[0]]);
    await type('field_title', ' ');
    expect(document.body.textContent).toContain('Il titolo è obbligatorio.');
    await submit('editor_save');
    await type('field_title', 'Track 1');
    await type('field_year', '99');
    expect(document.body.textContent).toContain('quattro cifre');
    await type('field_year', '');
    expect((byId('editor_save') as HTMLButtonElement).disabled).toBe(false);
    expect(backend.sent('PUT tracks/tags')).toHaveLength(0);
  });

  it('marks the values that differ among several tracks', async () => {
    await edit(tracks);
    expect(byId('field_artist').getAttribute('placeholder')).toBe('Valori diversi');
    expect((byId('field_album') as HTMLInputElement).value).toBe('Album');
    expect(exists('field_title')).toBe(false);
  });

  it('writes the cover of the files whose tags were written', async () => {
    await edit(tracks);
    backend.routes['PUT tracks/tags'] = {
      updated: [track(1)],
      failed: [{ id: 2, error: 'read_only' }],
    };
    backend.routes['PUT tracks/cover'] = { updated: [track(1)], failed: [] };
    await type('field_album', 'New');
    await chooseFile('cover_input', picture());
    expect(byId('cover_preview').getAttribute('src')).toBe('blob:cover');
    await submit('editor_save');
    const sent = backend.calls.find(({ route }) => route === 'PUT tracks/cover');
    expect(sent?.url.search).toBe('?ids=1');
    expect(byId('editor_error').textContent).toContain(
      '1 file non modificato. Il file è in sola lettura.',
    );
    expect(editor.emitted('close')).toBeUndefined();
  });

  it('offers a cover to the rest of the album', async () => {
    await edit([tracks[0]]);
    expect(exists('whole_album')).toBe(false);
    await chooseFile('cover_input', picture());
    expect(document.body.textContent).toContain('tutto l’album, 2 brani');
    await type('field_album', 'New');
    expect(exists('whole_album')).toBe(false);
    await type('field_album', 'Album');
    await click('whole_album');
    backend.routes['PUT tracks/cover'] = { updated: [track(1), track(2)], failed: [] };
    await submit('editor_save');
    const sent = backend.calls.find(({ route }) => route === 'PUT tracks/cover');
    expect(sent?.url.searchParams.get('ids')).toBe('1,2');
  });

  it('suggests the genres of the library', async () => {
    await edit([tracks[0]]);
    const field = byId('field_genre') as HTMLInputElement;
    expect([...field.list!.options].map(({ value }) => value)).toEqual(['Rock']);
    expect((byId('field_artist') as HTMLInputElement).list).toBeNull();
  });

  it('removes a cover and refuses a wrong picture', async () => {
    await edit([tracks[0]]);
    backend.routes['DELETE tracks/cover'] = { updated: [track(1)], failed: [] };
    await chooseFile('cover_input', picture({ type: 'image/gif' }));
    expect(document.body.textContent).toContain('L’immagine deve essere in formato PNG o JPEG');
    await chooseFile('cover_input', picture({ size: 6 * 1024 * 1024 }));
    expect(exists('cover_preview')).toBe(false);
    await click('cover_remove');
    expect(exists('cover_remove')).toBe(false);
    await submit('editor_save');
    expect(backend.sent('DELETE tracks/cover')).toHaveLength(1);
    expect(editor.emitted('close')).toHaveLength(1);
  });

  it('stays open when the request fails', async () => {
    await edit([tracks[0]]);
    backend.routes['PUT tracks/tags'] = refusal(500);
    await type('field_title', 'New');
    await submit('editor_save');
    expect(byId('editor_error').textContent).toContain('Operazione non riuscita.');
    await click('modal_close');
    expect(editor.emitted('close')).toHaveLength(1);
  });
});
