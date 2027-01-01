import { beforeEach, expect, test, vi } from 'vitest';
import { listenForBackButton } from '../app-back';

const { onBackButtonPress } = vi.hoisted(() => ({ onBackButtonPress: vi.fn() }));

vi.mock('@tauri-apps/api/app', () => ({ onBackButtonPress }));

beforeEach(() => {
  onBackButtonPress.mockReset();
});

test('listenForBackButton forwards Android back presses and unregisters', async () => {
  const unregister = vi.fn(async () => {});
  const handler = vi.fn(() => {});

  onBackButtonPress.mockImplementation(
    (callback: (payload: { readonly canGoBack: boolean }) => void) => {
      callback({ canGoBack: false });
      return Promise.resolve({ unregister });
    },
  );

  const cleanup = await listenForBackButton(handler);

  expect(handler).toHaveBeenCalledOnce();
  expect(cleanup).toBeTypeOf('function');
  cleanup?.();
  expect(unregister).toHaveBeenCalledOnce();
});

test('listenForBackButton returns undefined when the platform rejects registration', async () => {
  onBackButtonPress.mockRejectedValueOnce(new Error('unsupported'));
  expect(await listenForBackButton(() => {})).toBeUndefined();
});
