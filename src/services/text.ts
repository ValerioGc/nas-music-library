export interface Plural {
  one: string;
  other: string;
}

/** Fills the `{name}` placeholders of a text of the catalogue. */
export function fill(text: string, values: Record<string, string | number>): string {
  return text.replace(/\{(\w+)\}/g, (placeholder, name: string) =>
    name in values ? String(values[name]) : placeholder,
  );
}

/** Text for a number of things, with the number in the `{count}` placeholder. */
export function counted(forms: Plural, count: number, locale: string): string {
  const text = new Intl.PluralRules(locale).select(count) === 'one' ? forms.one : forms.other;
  return fill(text, { count: count.toLocaleString(locale) });
}

/** Lowercase text with single spaces, so that names written differently compare equal. */
export function normalized(value: string): string {
  return value.trim().toLocaleLowerCase().replace(/\s+/g, ' ');
}
