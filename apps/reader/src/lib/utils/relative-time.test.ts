import { expect, test } from 'vitest';
import { formatPublishedLabel } from './relative-time';

const NOW = Date.parse('2026-12-31T12:00:00Z');
const TWO_HOURS_MS = 7_200_000;

test('formatPublishedLabel shows quiet relative and older date labels', () => {
  expect(formatPublishedLabel(new Date(NOW - TWO_HOURS_MS).toISOString(), NOW)).toBe('2 hours ago');
  expect(formatPublishedLabel('2026-10-01T12:00:00Z', NOW)).toContain('Oct');
});
