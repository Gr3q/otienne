import { expect, test } from 'vitest';
import { parsePreferences } from '../tauri-local-state-codec';

test('parses stored preference values', () => {
  expect(parsePreferences({ count: 3, 'show_read.feed': true, theme: 'dark' })).toEqual({
    values: { count: 3, 'show_read.feed': true, theme: 'dark' },
  });
});

test('rejects malformed preferences', () => {
  expect(() => parsePreferences(['not', 'preferences'])).toThrow();
});
