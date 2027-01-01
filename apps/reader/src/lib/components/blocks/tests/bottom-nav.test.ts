import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import BottomNav from '../bottom-nav.svelte';

test('BottomNav exposes three destinations with the active destination selected', () => {
  render(BottomNav, { active: 'later' });

  expect(screen.getByRole('navigation', { name: 'Primary' })).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Feed' })).not.toHaveAttribute('aria-current');
  expect(screen.getByRole('button', { name: 'Later' })).toHaveAttribute('aria-current', 'page');
  expect(screen.getByRole('button', { name: 'Favourites' })).not.toHaveAttribute('aria-current');

  expect(screen.getByRole('button', { name: 'Later' }).querySelector('.icon')).toHaveClass(
    'icon-[ph--bookmark-simple-fill]',
  );
});

test('BottomNav reports destination changes', async () => {
  const onnavigate = vi.fn();

  render(BottomNav, { active: 'feed', onnavigate });

  await userEvent.setup().click(screen.getByRole('button', { name: 'Favourites' }));

  expect(onnavigate).toHaveBeenCalledWith('favourites');
});
