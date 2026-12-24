import { afterEach, describe, expect, it, vi } from 'vitest';
import { downloadText } from '@/services/download';

afterEach(() => vi.useRealTimers());

describe('downloadText', () => {
  it('offers the text with a safe name and releases it later', () => {
    vi.useFakeTimers();
    const create = vi.fn(() => 'blob:list');
    const revoke = vi.fn();
    Object.assign(URL, { createObjectURL: create, revokeObjectURL: revoke });
    let name = '';
    vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(function (
      this: HTMLAnchorElement,
    ) {
      name = this.download;
    });

    downloadText('AC/DC: "live".csv', 'content', 'text/csv');
    expect(name).toBe('AC_DC_ _live_.csv');
    expect(revoke).not.toHaveBeenCalled();
    vi.runAllTimers();
    expect(revoke).toHaveBeenCalledWith('blob:list');
  });
});
