import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import SearchField from '../search-field.svelte';

test('SearchField renders a labelled search input with placeholder example', () => {
  render(SearchField, { label: 'Find a source' });

  const input = screen.getByRole('searchbox', { name: 'Find a source' });
  expect(input).toHaveAttribute('placeholder', 'Find a source');
});

test('SearchField reports typed values', async () => {
  render(SearchField, { label: 'Find a source' });

  const input = screen.getByRole('searchbox', { name: 'Find a source' });
  await userEvent.setup().type(input, 'Field Notes');
  expect(input).toHaveValue('Field Notes');
});

test('SearchField disabled state is exposed', () => {
  render(SearchField, { disabled: true, label: 'Find a source' });

  expect(screen.getByRole('searchbox', { name: 'Find a source' })).toBeDisabled();
});
