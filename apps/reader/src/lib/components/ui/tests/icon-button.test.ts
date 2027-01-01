import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import IconButton from '../icon-button.svelte';

test('IconButton renders an icon-only button with a tooltip and accessible name', () => {
  render(IconButton, { icon: 'refresh', label: 'Refresh articles' });

  const button = screen.getByRole('button', { name: 'Refresh articles' });
  const tooltip = screen.getByRole('tooltip', { hidden: true });
  expect(button).toHaveAttribute('type', 'button');
  expect(button).not.toHaveAttribute('aria-pressed');
  expect(button).not.toHaveAttribute('aria-describedby');
  expect(button.querySelector('.icon')).toHaveAttribute('aria-hidden', 'true');
  expect(tooltip).toHaveTextContent('Refresh articles');
  expect(tooltip).toHaveAttribute('data-open', 'false');
});

test('IconButton tooltip stays closed when focused programmatically', () => {
  render(IconButton, { icon: 'close', label: 'Close' });

  const button = screen.getByRole('button', { name: 'Close' });
  const tooltip = screen.getByRole('tooltip', { hidden: true });

  button.focus();

  expect(button).toHaveFocus();
  expect(tooltip).toHaveAttribute('data-open', 'false');
});

test('IconButton tooltip opens on hover, positions, and closes on leave', async () => {
  render(IconButton, { icon: 'back', label: 'Back' });
  const button = screen.getByRole('button', { name: 'Back' });
  const tooltip = screen.getByRole('tooltip', { hidden: true });
  const user = userEvent.setup();

  await user.hover(button);
  expect(tooltip).toHaveAttribute('data-open', 'true');

  await waitFor(() => {
    expect(tooltip.style.top).not.toBe('0px');
  });

  await user.unhover(button);
  expect(tooltip).toHaveAttribute('data-open', 'false');
});

test('IconButton tooltip opens on keyboard focus and dismisses with Escape', async () => {
  render(IconButton, { icon: 'back', label: 'Back' });
  const button = screen.getByRole('button', { name: 'Back' });
  const tooltip = screen.getByRole('tooltip', { hidden: true });
  const user = userEvent.setup();

  await user.tab();
  expect(button).toHaveFocus();
  expect(tooltip).toHaveAttribute('data-open', 'true');

  await user.keyboard('{Escape}');
  expect(tooltip).toHaveAttribute('data-open', 'false');
});

test('IconButton pressed state is announced for stable-label toggles', () => {
  render(IconButton, { icon: 'star', label: 'Star article', pressed: true });

  const button = screen.getByRole('button', { name: 'Star article' });
  expect(button).toHaveAttribute('aria-pressed', 'true');
  expect(button.querySelector('.icon')).toHaveClass('icon-[ph--star-fill]');
});

test('IconButton selected state changes the icon shape without changing label semantics', () => {
  render(IconButton, { icon: 'star', label: 'Unstar article', selected: true });

  const button = screen.getByRole('button', { name: 'Unstar article' });
  expect(button).not.toHaveAttribute('aria-pressed');
  expect(button.querySelector('.icon')).toHaveClass('icon-[ph--star-fill]');
});

test('IconButton runs caller focus handlers alongside tooltip handling', async () => {
  const onfocus = vi.fn();
  render(IconButton, { icon: 'back', label: 'Back', onfocus });
  const button = screen.getByRole('button', { name: 'Back' });
  const tooltip = screen.getByRole('tooltip', { hidden: true });

  await userEvent.setup().tab();
  expect(button).toHaveFocus();
  expect(onfocus).toHaveBeenCalledOnce();
  expect(tooltip).toHaveAttribute('data-open', 'true');
});

test('IconButton runs caller blur handlers alongside tooltip handling', async () => {
  const onblur = vi.fn();
  render(IconButton, { icon: 'back', label: 'Back', onblur });
  const button = screen.getByRole('button', { name: 'Back' });
  const tooltip = screen.getByRole('tooltip', { hidden: true });

  button.focus();
  await userEvent.setup().tab();
  expect(button).not.toHaveFocus();
  expect(onblur).toHaveBeenCalledOnce();
  expect(tooltip).toHaveAttribute('data-open', 'false');
});

test('IconButton calls the click callback and supports keyboard activation', async () => {
  const onclick = vi.fn();
  render(IconButton, { icon: 'back', label: 'Back', onclick });

  await userEvent.setup().click(screen.getByRole('button', { name: 'Back' }));
  screen.getByRole('button', { name: 'Back' }).focus();
  await userEvent.setup().keyboard('{Enter}');

  expect(onclick.mock.calls.length).toBeGreaterThan(1);
});

test('IconButton disabled prevents activation', async () => {
  const onclick = vi.fn();
  render(IconButton, { disabled: true, icon: 'sliders', label: 'Feed controls', onclick });

  expect(screen.getByRole('button', { name: 'Feed controls' })).toBeDisabled();
  await userEvent.setup().click(screen.getByRole('button', { name: 'Feed controls' }));
  expect(onclick).not.toHaveBeenCalled();
});

test('IconButton pending shows activity, announces busy, and prevents repeat activation', async () => {
  const onclick = vi.fn();
  render(IconButton, { icon: 'refresh', label: 'Refreshing', onclick, pending: true });

  expect(screen.getByRole('button', { name: 'Refreshing' })).toHaveAttribute('aria-busy', 'true');

  expect(
    screen.getByRole('button', { name: 'Refreshing' }).querySelector('.icon-button-spinner'),
  ).toHaveAttribute('aria-hidden', 'true');

  expect(
    screen.getByRole('button', { name: 'Refreshing' }).querySelector('.icon-button-spinner'),
  ).toHaveClass('animate-spin', 'motion-reduce:animate-none');

  expect(screen.getByRole('button', { name: 'Refreshing' }).querySelector('.icon')).toBeNull();
  await userEvent.setup().click(screen.getByRole('button', { name: 'Refreshing' }));
  expect(onclick).not.toHaveBeenCalled();
});

const sizes: readonly ['standard', 'small', 'xsmall'] = ['standard', 'small', 'xsmall'];

test.for(sizes)('IconButton renders the %s glyph size', (size) => {
  render(IconButton, { icon: 'eye', label: 'Show read', size });

  expect(screen.getByRole('button', { name: 'Show read' }).querySelector('.icon')).not.toBeNull();
});
