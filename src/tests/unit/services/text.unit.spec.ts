import { describe, expect, it } from 'vitest';
import { counted, fill, normalized } from '@/services/text';

describe('text', () => {
  it('fills the known placeholders', () => {
    expect(fill('{a} and {b}', { a: 1 })).toBe('1 and {b}');
  });

  it('chooses the form for a number and writes it as the language does', () => {
    const forms = { one: '{count} brano', other: '{count} brani' };
    expect(counted(forms, 1, 'it')).toBe('1 brano');
    expect(counted(forms, 0, 'it')).toBe('0 brani');
    expect(counted(forms, 12_345, 'it')).toBe('12.345 brani');
  });

  it('compares names whatever the case and the spaces', () => {
    expect(normalized('  The   Band ')).toBe('the band');
  });
});
