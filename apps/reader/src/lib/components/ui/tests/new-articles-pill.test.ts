import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import NewArticlesPill from '../new-articles-pill.svelte';

test('NewArticlesPill renders a text-only scroll action', () => {
  render(NewArticlesPill, {});

  const button = screen.getByRole('button', { name: 'New articles' });
  expect(button).toHaveAttribute('type', 'button');
  expect(button.querySelector('.icon')).toHaveAttribute('aria-hidden', 'true');
});

test('NewArticlesPill triggers its action', async () => {
  const onclick = vi.fn();
  render(NewArticlesPill, { onclick });

  await userEvent.setup().click(screen.getByRole('button', { name: 'New articles' }));
  expect(onclick).toHaveBeenCalledOnce();
});
