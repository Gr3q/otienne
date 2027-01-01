import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import TogglePill from '../toggle-pill.svelte';

test('TogglePill renders a labelled pressed-state toggle', () => {
  render(TogglePill, { checked: false, label: 'Show read' });

  const toggle = screen.getByRole('button', { name: 'Show read' });
  expect(toggle).toHaveAttribute('aria-pressed', 'false');
  expect(toggle.querySelector('.icon')).toHaveClass('icon-[ph--eye]');
});

test('TogglePill toggles pressed state and uses the filled icon when active', async () => {
  const onchange = vi.fn();
  render(TogglePill, { checked: false, label: 'Show read', onchange });

  await userEvent.setup().click(screen.getByRole('button', { name: 'Show read' }));

  expect(screen.getByRole('button', { name: 'Show read' })).toHaveAttribute('aria-pressed', 'true');

  expect(screen.getByRole('button', { name: 'Show read' }).querySelector('.icon')).toHaveClass(
    'icon-[ph--eye-fill]',
  );

  expect(onchange).toHaveBeenCalledWith(true);
});

test('TogglePill disabled state prevents changes', async () => {
  const onchange = vi.fn();
  render(TogglePill, { checked: true, disabled: true, label: 'Show read', onchange });

  expect(screen.getByRole('button', { name: 'Show read' })).toBeDisabled();
  await userEvent.setup().click(screen.getByRole('button', { name: 'Show read' }));
  expect(screen.getByRole('button', { name: 'Show read' })).toHaveAttribute('aria-pressed', 'true');
  expect(onchange).not.toHaveBeenCalled();
});
