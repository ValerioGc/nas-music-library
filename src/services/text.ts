export interface Plural {
  one: string;
  other: string;
}

export function fill(text: string, values: Record<string, string | number>): string {
  return text.replace(/\{(\w+)\}/g, (placeholder, name: string) =>
    name in values ? String(values[name]) : placeholder,
  );
}

export function counted(forms: Plural, count: number, locale: string): string {
  const text = new Intl.PluralRules(locale).select(count) === 'one' ? forms.one : forms.other;
  return fill(text, { count: count.toLocaleString(locale) });
}

/** Lowercase text with single spaces, so that names written differently compare equal. */
export function normalized(value: string): string {
  return value.trim().toLocaleLowerCase().replace(/\s+/g, ' ');
}
