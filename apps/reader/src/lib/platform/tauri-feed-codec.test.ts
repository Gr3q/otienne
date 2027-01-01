import { expect, test } from 'vitest';

import { parseRefreshOutcome } from './tauri-feed-codec';

test('parseRefreshOutcome parses failures with optional source ids', () => {
  expect(
    parseRefreshOutcome({
      failures: [{ category: 'unavailable', sourceId: 'source-1' }, { category: 'networkFailure' }],
    }),
  ).toEqual({
    failures: [{ category: 'unavailable', sourceId: 'source-1' }, { category: 'networkFailure' }],
  });
});

test('parseRefreshOutcome rejects unknown categories', () => {
  expect(() =>
    parseRefreshOutcome({
      failures: [{ category: 'mystery', sourceId: 'source-1' }],
    }),
  ).toThrow();
});
