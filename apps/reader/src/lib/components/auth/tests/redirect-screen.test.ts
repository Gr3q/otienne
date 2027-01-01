import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import RedirectScreen from '../redirect-screen.svelte';

test('RedirectScreen shows the waiting copy and both calm actions', async () => {
  const onopen = vi.fn();
  const oncancel = vi.fn();
  const user = userEvent.setup();

  render(RedirectScreen, { oncancel, onopen });

  expect(screen.getByRole('heading', { name: 'Signing you in…' })).toBeInTheDocument();

  expect(
    screen.getByText("Taking you to your reader's sign-in. You'll come straight back here."),
  ).toBeInTheDocument();

  await user.click(screen.getByRole('button', { name: 'Open browser' }));
  expect(onopen).toHaveBeenCalledOnce();

  await user.click(screen.getByRole('button', { name: 'Cancel' }));
  expect(oncancel).toHaveBeenCalledOnce();
});

test('RedirectScreen keeps actions visible while an action is pending', () => {
  render(RedirectScreen, { cancelling: false, oncancel: vi.fn(), onopen: vi.fn(), opening: true });

  const openButton = screen.getByRole('button', { name: 'Open browser' });
  const cancelButton = screen.getByRole('button', { name: 'Cancel' });

  expect(openButton).toHaveAttribute('aria-busy', 'true');
  expect(openButton).toBeVisible();
  expect(cancelButton).toBeDisabled();
  expect(cancelButton).toBeVisible();
});
