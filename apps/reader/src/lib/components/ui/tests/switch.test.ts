import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import Switch from '../switch.svelte';

test('Switch renders a labelled switch with linked helper', () => {
  render(Switch, {
    checked: false,
    helper: 'Off hides finished articles. Unread and in-progress articles stay visible.',
    label: 'Show read',
  });

  const control = screen.getByRole('switch', { name: 'Show read' });
  expect(control).not.toBeChecked();

  expect(control).toHaveAccessibleDescription(
    'Off hides finished articles. Unread and in-progress articles stay visible.',
  );
});

test('Switch toggles checked state and reports changes', async () => {
  const onchange = vi.fn();
  render(Switch, { checked: false, label: 'Include in Feed', onchange });

  await userEvent.setup().click(screen.getByRole('switch', { name: 'Include in Feed' }));

  expect(screen.getByRole('switch', { name: 'Include in Feed' })).toBeChecked();
  expect(onchange).toHaveBeenCalledWith(true);
});

test('Switch supports Space and Enter keyboard toggling', async () => {
  render(Switch, { checked: false, label: 'Show read' });

  const control = screen.getByRole('switch', { name: 'Show read' });
  const user = userEvent.setup();
  control.focus();

  await user.keyboard(' ');
  expect(control).toBeChecked();

  await user.keyboard('{Enter}');
  expect(control).not.toBeChecked();
});

test('Switch disabled state prevents changes', async () => {
  const onchange = vi.fn();
  render(Switch, { checked: false, disabled: true, label: 'Show read', onchange });

  expect(screen.getByRole('switch', { name: 'Show read' })).toBeDisabled();
  await userEvent.setup().click(screen.getByRole('switch', { name: 'Show read' }));
  expect(screen.getByRole('switch', { name: 'Show read' })).not.toBeChecked();
  expect(onchange).not.toHaveBeenCalled();
});

test('Switch pending state announces busy and ignores changes', async () => {
  const onchange = vi.fn();
  render(Switch, { checked: false, label: 'Show read', onchange, pending: true });

  expect(screen.getByRole('switch', { name: 'Show read' })).toHaveAttribute('aria-busy', 'true');
  await userEvent.setup().click(screen.getByRole('switch', { name: 'Show read' }));

  expect(screen.getByRole('switch', { name: 'Show read' })).not.toBeChecked();
  expect(onchange).not.toHaveBeenCalled();
});
