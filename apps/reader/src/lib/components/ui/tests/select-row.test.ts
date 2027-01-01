import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import SelectRow from '../select-row.svelte';

test('SelectRow renders the current value and optional summary', () => {
  render(SelectRow, { summary: 'First 5', value: 'Use default' });

  const row = screen.getByRole('button', { name: 'Use default First 5' });
  expect(row).toHaveTextContent('Use default');
  expect(row).toHaveTextContent('First 5');
});

test('SelectRow calls the click callback', async () => {
  const onclick = vi.fn();
  render(SelectRow, { onclick, value: 'Use default (First 5)' });

  await userEvent.setup().click(screen.getByRole('button', { name: 'Use default (First 5)' }));
  expect(onclick).toHaveBeenCalledOnce();
});

test('SelectRow disabled prevents activation', async () => {
  const onclick = vi.fn();
  render(SelectRow, { disabled: true, onclick, value: 'Use default (First 5)' });

  expect(screen.getByRole('button', { name: 'Use default (First 5)' })).toBeDisabled();
  await userEvent.setup().click(screen.getByRole('button', { name: 'Use default (First 5)' }));
  expect(onclick).not.toHaveBeenCalled();
});
