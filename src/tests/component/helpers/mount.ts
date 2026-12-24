import { flushPromises, mount, type VueWrapper } from '@vue/test-utils';
import { createPinia, setActivePinia } from 'pinia';
import { expect } from 'vitest';
import { parsePreferences, usePreferences } from '@/composables/usePreferences';
import { useLibraryStore } from '@/stores/libraryStore';
import type { Library, Track } from '@/types/library';
import { stubAudio } from '@tests/helpers/audio';
import { oneLibrary, stubBackend } from '@tests/helpers/backend';

/** Fresh stores, an audio element that plays nothing and a backend with one library. */
export async function openLibrary(tracks: Track[], library?: Library) {
  setActivePinia(createPinia());
  stubAudio();
  const backend = stubBackend(oneLibrary(tracks, library));
  usePreferences().preferences.value = parsePreferences(null);
  await useLibraryStore().start(null);
  return backend;
}

/** Mounts a component in the page, where dialogs and focus work. */
export function mountInPage(component: Parameters<typeof mount>[0], props = {}): VueWrapper {
  return mount(component, { props, attachTo: document.body }) as VueWrapper;
}

/** Element of the page, also when it is teleported out of the component. */
export function byId(testid: string): HTMLElement {
  const element = document.querySelector<HTMLElement>(`[data-testid="${testid}"]`);
  expect(element, testid).not.toBeNull();
  return element as HTMLElement;
}

export const exists = (testid: string) =>
  document.querySelector(`[data-testid="${testid}"]`) !== null;

export async function click(testid: string) {
  byId(testid).click();
  await flushPromises();
}

export async function type(testid: string, value: string) {
  const field = byId(testid) as HTMLInputElement;
  field.value = value;
  field.dispatchEvent(new Event('input'));
  await flushPromises();
}

export async function choose(testid: string, value: string) {
  const field = byId(testid) as HTMLSelectElement;
  field.value = value;
  field.dispatchEvent(new Event('change'));
  await flushPromises();
}

/** Sends the form a field or a button belongs to. */
export async function submit(testid: string) {
  const form = (byId(testid) as HTMLButtonElement).form;
  form?.dispatchEvent(new Event('submit', { cancelable: true }));
  await flushPromises();
}

export async function chooseFile(testid: string, file: File) {
  const field = byId(testid);
  Object.defineProperty(field, 'files', { configurable: true, value: [file] });
  Object.defineProperty(field, 'value', { configurable: true, writable: true, value: '' });
  field.dispatchEvent(new Event('change'));
  await flushPromises();
}
