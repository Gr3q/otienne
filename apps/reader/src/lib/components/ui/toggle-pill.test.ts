import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import TogglePill from './toggle-pill.svelte';

test('TogglePill renders a labelled pressed-state toggle', () => {
  render(TogglePill, { checked: false, label: 'Show read' });

  const toggle = screen.getByRole('button', { name: 'Show read' });
  expect(toggle).toHaveAttribute('aria-pressed', 'false');
});

test('TogglePill toggles pressed state and reports changes', async () => {
  const onchange = vi.fn();
  render(TogglePill, { checked: false, label: 'Show read', onchange });

  await userEvent.setup().click(screen.getByRole('button', { name: 'Show read' }));

  expect(screen.getByRole('button', { name: 'Show read' })).toHaveAttribute('aria-pressed', 'true');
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
