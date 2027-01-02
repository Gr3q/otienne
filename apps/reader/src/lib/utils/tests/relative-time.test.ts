import { expect, test } from 'vitest';
import { formatExactTimestamp, formatPublishedLabel } from '../relative-time';

const NOW = Date.parse('2026-12-31T12:00:00Z');
const TWO_HOURS_MS = 7_200_000;
const PUBLISHED_AT = new Date(NOW - TWO_HOURS_MS).toISOString();

test('formatPublishedLabel shows quiet relative and older date labels', () => {
  expect(formatPublishedLabel(PUBLISHED_AT, NOW)).toBe('2 hours ago');
  expect(formatPublishedLabel('2026-10-01T12:00:00Z', NOW)).toContain('Oct');
});

test('formatExactTimestamp exposes the localized exact date and time', () => {
  const expected = new Intl.DateTimeFormat(undefined, {
    dateStyle: 'long',
    timeStyle: 'short',
  }).format(new Date(PUBLISHED_AT));

  expect(formatExactTimestamp(PUBLISHED_AT)).toBe(expected);
  expect(formatExactTimestamp('not-a-date')).toBe('');
});
