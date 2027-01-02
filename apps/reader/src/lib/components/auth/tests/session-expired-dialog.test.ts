import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import SessionExpiredDialog from '../session-expired-dialog.svelte';

test('SessionExpiredDialog renders the expired-session copy and safe focus', () => {
  render(SessionExpiredDialog, {
    onnotnow: vi.fn(() => {}),
    onsignin: vi.fn(() => {}),
    open: true,
  });

  const dialog = screen.getByRole('alertdialog', { name: 'Your session expired' });

  expect(dialog).toHaveAccessibleDescription('Sign in again to continue where you left off.');
  expect(screen.getByRole('button', { name: 'Not now' })).toHaveFocus();
});

test('SessionExpiredDialog reports sign in and not now actions', async () => {
  const onsignin = vi.fn(() => {});
  const onnotnow = vi.fn(() => {});
  const user = userEvent.setup();

  render(SessionExpiredDialog, { onnotnow, onsignin, open: true });

  await user.click(screen.getByRole('button', { name: 'Sign in' }));
  await user.click(screen.getByRole('button', { name: 'Not now' }));

  expect(onsignin).toHaveBeenCalledOnce();
  expect(onnotnow).toHaveBeenCalledOnce();
});

test('SessionExpiredDialog disables actions and Escape while busy', async () => {
  const onnotnow = vi.fn(() => {});
  const onsignin = vi.fn(() => {});
  const user = userEvent.setup();

  render(SessionExpiredDialog, { busy: true, onnotnow, onsignin, open: true });

  expect(screen.getByRole('button', { name: 'Not now' })).toBeDisabled();
  expect(screen.getByRole('button', { name: 'Sign in' })).toBeDisabled();

  await user.keyboard('{Escape}');
  expect(onnotnow).not.toHaveBeenCalled();
});
