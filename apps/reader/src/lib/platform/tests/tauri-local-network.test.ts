import { beforeEach, expect, test, vi } from 'vitest';
import { createTauriLocalNetwork } from '../tauri-local-network';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));

beforeEach(() => {
  invoke.mockReset();
});

test('requests status and permission through the local network commands', async () => {
  const platform = createTauriLocalNetwork();

  invoke.mockResolvedValueOnce('requestable');
  await expect(platform.getStatus()).resolves.toBe('requestable');
  expect(invoke).toHaveBeenLastCalledWith('local_network_get_status');

  invoke.mockResolvedValueOnce('granted');
  await expect(platform.requestPermission()).resolves.toBe('granted');
  expect(invoke).toHaveBeenLastCalledWith('local_network_request_permission');
});

test('opens the platform settings page', async () => {
  const platform = createTauriLocalNetwork();

  invoke.mockResolvedValueOnce({});
  await platform.openSettings();
  expect(invoke).toHaveBeenLastCalledWith('local_network_open_settings');
});

test('rejects malformed native status responses', async () => {
  const platform = createTauriLocalNetwork();

  invoke.mockResolvedValueOnce('unknown');
  await expect(platform.getStatus()).rejects.toThrow();
});
