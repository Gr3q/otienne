import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { createRawSnippet } from 'svelte';
import { expect, test, vi } from 'vitest';
import Button from '../button.svelte';

const buttonVariants: readonly ['primary', 'secondary', 'ghost', 'soft', 'attention'] = [
  'primary',
  'secondary',
  'ghost',
  'soft',
  'attention',
];

const label = (text: string) => createRawSnippet(() => ({ render: () => text }));

test('Button renders a labelled button with button type by default', () => {
  render(Button, { children: label('Continue') });

  const button = screen.getByRole('button', { name: 'Continue' });
  expect(button).toHaveAttribute('type', 'button');
  expect(button).toBeEnabled();
});

test('Button passes button type and full-width sizing', () => {
  render(Button, {
    children: label('Sign in'),
    fullWidth: true,
    type: 'submit',
  });

  const button = screen.getByRole('button', { name: 'Sign in' });
  expect(button).toHaveAttribute('type', 'submit');
  expect(button).toHaveClass('w-full');
});

test('Button calls the click callback', async () => {
  const onclick = vi.fn();
  render(Button, { children: label('Continue'), onclick });

  await userEvent.setup().click(screen.getByRole('button', { name: 'Continue' }));

  expect(onclick).toHaveBeenCalledOnce();
});

test('Button supports keyboard activation', async () => {
  const onclick = vi.fn();
  const user = userEvent.setup();
  render(Button, { children: label('Continue'), onclick });

  screen.getByRole('button', { name: 'Continue' }).focus();
  await user.keyboard('{Enter}');
  await user.keyboard(' ');

  expect(onclick.mock.calls.length).toBeGreaterThan(1);
});

test('Button disabled prevents activation and shows disabled semantics', async () => {
  const onclick = vi.fn();
  render(Button, { children: label('Continue'), disabled: true, onclick });

  expect(screen.getByRole('button', { name: 'Continue' })).toBeDisabled();
  await userEvent.setup().click(screen.getByRole('button', { name: 'Continue' }));
  expect(onclick).not.toHaveBeenCalled();
});

test('Button pending announces busy state, shows inline activity, and prevents double submit', async () => {
  const onclick = vi.fn();
  render(Button, { children: label('Signing in…'), onclick, pending: true });

  expect(screen.getByRole('button', { name: 'Signing in…' })).toHaveAttribute('aria-busy', 'true');
  expect(screen.getByRole('button', { name: 'Signing in…' })).toBeEnabled();

  expect(
    screen.getByRole('button', { name: 'Signing in…' }).querySelector('.btn-spinner'),
  ).toHaveAttribute('aria-hidden', 'true');

  expect(
    screen.getByRole('button', { name: 'Signing in…' }).querySelector('.btn-spinner'),
  ).toHaveClass('animate-spin', 'motion-reduce:animate-none');

  await userEvent.setup().click(screen.getByRole('button', { name: 'Signing in…' }));
  expect(onclick).not.toHaveBeenCalled();
});

test.for(buttonVariants)('Button renders the %s variant', (variant) => {
  render(Button, { children: label('Continue'), variant });

  expect(screen.getByRole('button', { name: 'Continue' })).toHaveClass('btn');
});

test('Button renders the small variant with its visual size', () => {
  render(Button, { children: label('Change'), size: 'small' });

  const button = screen.getByRole('button', { name: 'Change' });
  expect(button).toHaveClass('btn-small');
  expect(button).toHaveClass('min-h-[36px]');
});

test('Button merges caller class overrides', () => {
  render(Button, {
    children: label('Continue'),
    class: 'min-h-[50px] bg-background-surface',
  });

  const button = screen.getByRole('button', { name: 'Continue' });
  expect(button).toHaveClass('min-h-[50px]');
  expect(button).toHaveClass('bg-background-surface');
  expect(button).not.toHaveClass('min-h-11.5');
  expect(button).not.toHaveClass('bg-text-primary');
});
