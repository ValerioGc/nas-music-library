import { expect, test, type APIRequestContext, type Page } from '@playwright/test';
import { mkdir, rm, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { storage } from '../../../playwright.config';
import { tone } from './audio';

const PIXEL =
  'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==';

/** Creates a library of its own for a test, which follows a new folder with three tracks. */
async function seed(request: APIRequestContext, name: string, seconds = 20) {
  const folder = join(storage, name);
  await mkdir(folder, { recursive: true });
  for (const title of ['Alfa', 'Beta', 'Gamma']) {
    await writeFile(join(folder, `${title}.wav`), tone(seconds));
  }
  const created = await request.post('/api/libraries', { data: { name } });
  expect(created.ok()).toBe(true);
  const { id } = (await created.json()) as { id: number };
  const followed = await request.post(`/api/libraries/${id}/folders`, {
    data: { path: `/${name}` },
  });
  expect(followed.ok()).toBe(true);
  return folder;
}

async function open(page: Page, name: string) {
  await page.goto('/');
  await page.getByTestId('library_select').selectOption({ label: name });
}

const titles = (page: Page) => page.getByTestId('track_row').locator('strong');

test('follows a folder while it changes', async ({ page, request }) => {
  const folder = await seed(request, 'followed');
  await open(page, 'followed');
  await expect(titles(page)).toHaveText(['Alfa', 'Beta', 'Gamma']);
  await writeFile(join(folder, 'Delta.wav'), tone(2));
  await rm(join(folder, 'Alfa.wav'));
  await expect(titles(page)).toHaveText(['Beta', 'Delta', 'Gamma'], { timeout: 20_000 });
});

test('plays, seeks and goes on with the next track', async ({ page, request }) => {
  await seed(request, 'played', 4);
  await open(page, 'played');
  await titles(page).first().dblclick();
  await expect(page.getByTestId('player_title')).toHaveText('Alfa');
  const position = page.getByTestId('player_position');
  await expect.poll(async () => Number(await position.inputValue())).toBeGreaterThan(0);
  await position.fill('3');
  await expect(page.getByTestId('player_title')).toHaveText('Beta');
  await page.getByTestId('player_toggle').click();
  await expect(page.getByTestId('player_toggle')).toHaveAccessibleName('Riproduci');
});

test('writes the tags in the files and groups by them', async ({ page, request }) => {
  await seed(request, 'tagged');
  await open(page, 'tagged');
  await expect(titles(page)).toHaveCount(3);
  await page.getByTestId('select_all').check();
  await page.getByTestId('selection_edit').click();
  await page.getByTestId('field_artist').fill('Aurora');
  await page.getByTestId('field_album').fill('Coast');
  await page.getByTestId('editor_save').click();
  await expect(page.getByTestId('editor_save')).toBeHidden();
  await page.getByTestId('section_albums').click();
  await page.getByTestId('cover_card').filter({ hasText: 'Coast' }).click();
  await expect(titles(page)).toHaveText(['Alfa', 'Beta', 'Gamma']);

  const file = await request.get('/api/file?path=/tagged/Alfa.wav');
  expect(await file.json()).toMatchObject({ artist: 'Aurora', album: 'Coast' });

  await page.getByTestId('track_edit').first().click();
  await page.getByTestId('cover_input').setInputFiles({
    name: 'cover.png',
    mimeType: 'image/png',
    buffer: Buffer.from(PIXEL, 'base64'),
  });
  await page.getByTestId('whole_album').check();
  await page.getByTestId('editor_save').click();
  await expect(page.getByTestId('editor_save')).toBeHidden();
  await page.getByTestId('group_back').click();
  await page.getByTestId('track_filter').selectOption('cover');
  await expect(page.getByTestId('no_results')).toBeVisible();
});

test('removes a file out of reach', async ({ page, request }) => {
  const folder = await seed(request, 'alone');
  const created = await request.post('/api/libraries', { data: { name: 'files' } });
  const { id } = (await created.json()) as { id: number };
  await request.post(`/api/libraries/${id}/files`, {
    data: { paths: ['/alone/Alfa.wav', '/alone/Beta.wav'] },
  });
  await open(page, 'files');
  await expect(titles(page)).toHaveText(['Alfa', 'Beta']);
  await expect(page.getByTestId('unreachable_files')).toBeHidden();
  await rm(join(folder, 'Alfa.wav'));
  await request.post(`/api/libraries/${id}/scan`);
  await page.getByTestId('remove_unreachable').click();
  await page.getByTestId('confirm_removal').click();
  await expect(titles(page)).toHaveText(['Beta']);
});

test('opens a file named in the address', async ({ page, request }) => {
  await seed(request, 'linked');
  await page.goto('/?path=/linked/Beta.wav');
  await expect(page.getByTestId('player_full').getByRole('heading')).toHaveText('Beta');
});

test('removes a library and leaves the files', async ({ page, request }) => {
  await seed(request, 'removed');
  await open(page, 'removed');
  await expect(titles(page)).toHaveCount(3);
  await page.getByTestId('open_settings').click();
  await expect(page.getByTestId('library_name')).toHaveValue('removed');
  await page.getByTestId('library_delete').click();
  await page.getByTestId('library_delete_confirm').click();
  await expect(page.getByTestId('library_name')).not.toHaveValue('removed');
  expect((await request.get('/api/file?path=/removed/Alfa.wav')).ok()).toBe(true);
});

test.describe('on a phone', () => {
  test.use({ viewport: { width: 390, height: 780 }, hasTouch: true, isMobile: true });

  test('plays with a tap and selects from the options', async ({ page, request }) => {
    await seed(request, 'phone');
    await open(page, 'phone');
    await titles(page).nth(1).tap();
    await expect(page.getByTestId('player_mini')).toContainText('Beta');
    await page.getByTestId('player_expand').tap();
    await expect(page.getByTestId('player_full').getByRole('heading').first()).toHaveText('Beta');
    await page.getByTestId('player_collapse').tap();
    await page.getByTestId('open_options').tap();
    await page.getByTestId('select_tracks').tap();
    await titles(page).first().tap();
    await expect(page.getByTestId('player_mini')).toContainText('Beta');
    await expect(page.getByTestId('selection_play')).toBeEnabled();

    const settings = await page.getByTestId('open_settings').boundingBox();
    const library = await page.getByTestId('library_select').boundingBox();
    const section = await page.getByTestId('section_tracks').boundingBox();
    expect(settings!.y).toBeLessThan(library!.y + library!.height);
    expect(section!.y).toBeGreaterThanOrEqual(settings!.y + settings!.height);
  });
});
