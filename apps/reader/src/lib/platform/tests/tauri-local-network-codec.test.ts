import { expect, test } from 'vitest';
import { ZodError } from 'zod';
import { parseLocalNetworkPermissionStatus } from '../tauri-local-network-codec';

test('parses every local network permission status', () => {
  expect(parseLocalNetworkPermissionStatus('granted')).toBe('granted');
  expect(parseLocalNetworkPermissionStatus('requestable')).toBe('requestable');
  expect(parseLocalNetworkPermissionStatus('blocked')).toBe('blocked');
  expect(parseLocalNetworkPermissionStatus('notRequired')).toBe('notRequired');
});

test('rejects unknown local network permission statuses', () => {
  expect(() => parseLocalNetworkPermissionStatus('denied')).toThrow(ZodError);
  expect(() => parseLocalNetworkPermissionStatus({ status: 'granted' })).toThrow(ZodError);
});
