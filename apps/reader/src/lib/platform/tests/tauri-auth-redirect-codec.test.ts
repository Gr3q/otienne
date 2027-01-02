import { expect, test } from 'vitest';
import { ZodError } from 'zod';
import { parseRedirectResult } from '../tauri-auth-codec';

test('parseRedirectResult maps callback, cancellation, and failure results', () => {
  expect(
    parseRedirectResult({
      result: 'callback',
      url: 'dev.calmcolumn.reader://auth/callback?code=code-1&state=state-1',
    }),
  ).toStrictEqual({
    result: 'callback',
    url: 'dev.calmcolumn.reader://auth/callback?code=code-1&state=state-1',
  });

  expect(parseRedirectResult({ result: 'cancelled' })).toStrictEqual({
    result: 'cancelled',
  });

  expect(parseRedirectResult({ category: 'denied', result: 'failed' })).toStrictEqual({
    category: 'denied',
    result: 'failed',
  });

  expect(() => parseRedirectResult({ result: 'unknown' })).toThrow(ZodError);
});
