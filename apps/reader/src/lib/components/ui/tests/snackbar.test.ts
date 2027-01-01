import { act, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { afterEach, expect, test, vi } from 'vitest';
import Snackbar from '../snackbar.svelte';

afterEach(() => {
  vi.useRealTimers();
});

test('Snackbar announces the message and exposes an Undo action', () => {
  render(Snackbar, { actionLabel: 'Undo', icon: 'close', message: 'Dismissed' });

  expect(screen.getByRole('status')).toHaveTextContent('Dismissed');
  expect(screen.getByRole('status').querySelector('.icon')).toHaveAttribute('aria-hidden', 'true');
  expect(screen.getByRole('button', { name: 'Undo' })).toBeInTheDocument();
});

test('Snackbar calls the Undo callback', async () => {
  const onaction = vi.fn();
  render(Snackbar, { actionLabel: 'Undo', message: 'Restored', onaction });

  await userEvent.setup().click(screen.getByRole('button', { name: 'Undo' }));
  expect(onaction).toHaveBeenCalledOnce();
});

test('Snackbar supports a message without an action', () => {
  render(Snackbar, { message: 'Feed limit updated' });

  expect(screen.getByRole('status')).toHaveTextContent('Feed limit updated');
  expect(screen.queryByRole('button')).not.toBeInTheDocument();
});

test('Snackbar dismisses after its timeout', async () => {
  vi.useFakeTimers();
  const ondismiss = vi.fn();
  render(Snackbar, { message: 'Dismissed', ondismiss });

  await act();
  vi.runAllTimers();

  expect(ondismiss).toHaveBeenCalledOnce();
});

test('Snackbar renders nothing for an empty message', () => {
  render(Snackbar, { message: '' });

  expect(screen.queryByRole('status')).not.toBeInTheDocument();
});
