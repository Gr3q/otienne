import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import Banner from '../banner.svelte';

test('Banner offline variant announces status with icon and message', () => {
  render(Banner, {
    message: "Offline — showing saved articles. Changes will sync when you're back online.",
    variant: 'offline',
  });

  const status = screen.getByRole('status');

  expect(status).toHaveTextContent(
    "Offline — showing saved articles. Changes will sync when you're back online.",
  );

  expect(status.querySelector('.icon')).toHaveAttribute('aria-hidden', 'true');
});

test('Banner error variant exposes and triggers its retry action', async () => {
  const onaction = vi.fn();

  render(Banner, {
    actionLabel: 'Try again',
    message: "Couldn't refresh. Showing saved articles.",
    onaction,
    variant: 'error',
  });

  expect(screen.getByRole('status')).toHaveTextContent("Couldn't refresh. Showing saved articles.");
  await userEvent.setup().click(screen.getByRole('button', { name: 'Try again' }));
  expect(onaction).toHaveBeenCalledOnce();
});

test('Banner info variant renders a quiet note with a real action button', async () => {
  const onaction = vi.fn();

  render(Banner, {
    actionLabel: 'Change',
    message: "Feed shows the newest 5 from this source. You're seeing everything here.",
    onaction,
    variant: 'info',
  });

  expect(screen.queryByRole('status')).not.toBeInTheDocument();
  await userEvent.setup().click(screen.getByRole('button', { name: 'Change' }));
  expect(onaction).toHaveBeenCalledOnce();
});
