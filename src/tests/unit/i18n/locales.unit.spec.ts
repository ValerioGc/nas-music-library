import { describe, expect, it } from 'vitest';
import { en } from '@/i18n/locales/en';
import { it as italian } from '@/i18n/locales/it';

function texts(value: object, path = ''): [string, string][] {
  return Object.entries(value).flatMap(([key, item]: [string, object | string]) =>
    typeof item === 'string'
      ? [[`${path}${key}`, item] as [string, string]]
      : texts(item, `${path}${key}.`),
  );
}

const placeholders = (text: string) => (text.match(/\{\w+\}/g) ?? []).sort();

describe('the catalogues', () => {
  it('have the same keys and placeholders', () => {
    const [first, second] = [texts(italian), texts(en)];
    expect(second.map(([key]) => key)).toEqual(first.map(([key]) => key));
    second.forEach(([key, text], index) => {
      const [, other] = first[index];
      expect(text.trim(), key).not.toBe('');
      if (!key.endsWith('.one')) {
        expect(placeholders(text), key).toEqual(placeholders(other));
      }
    });
  });
});
