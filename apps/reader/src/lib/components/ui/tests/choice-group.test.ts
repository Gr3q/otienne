import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import ChoiceGroup from '../choice-group.svelte';

const options = [
  { description: 'Show every article from each source.', label: 'All', value: 'all' },
  { description: 'The newest 5 from each source.', label: 'First 5', value: '5' },
  { description: 'Choose a number from 1 to 100.', label: 'Custom…', value: 'custom' },
];

test('ChoiceGroup renders a labelled radio group with descriptions', () => {
  render(ChoiceGroup, { label: 'Newest per feed', options, value: 'all' });

  expect(screen.getByRole('radiogroup', { name: 'Newest per feed' })).toBeInTheDocument();
  const selected = screen.getByRole('radio', { name: 'All' });
  expect(selected).toBeChecked();
  expect(selected).toHaveAccessibleDescription('Show every article from each source.');
  expect(screen.getByRole('radio', { name: 'First 5' })).not.toBeChecked();
});

test('ChoiceGroup selects an option and reports its value', async () => {
  const onchange = vi.fn();
  render(ChoiceGroup, { label: 'Newest per feed', onchange, options, value: 'all' });

  await userEvent.setup().click(screen.getByRole('radio', { name: 'First 5' }));

  expect(screen.getByRole('radio', { name: 'First 5' })).toBeChecked();
  expect(screen.getByRole('radio', { name: 'All' })).not.toBeChecked();
  expect(onchange).toHaveBeenCalledWith('5');
});

test('ChoiceGroup supports keyboard selection', async () => {
  render(ChoiceGroup, { label: 'Newest per feed', options, value: 'all' });

  const radio = screen.getByRole('radio', { name: 'Custom…' });
  radio.focus();
  await userEvent.setup().keyboard(' ');

  expect(radio).toBeChecked();
});

test('ChoiceGroup disabled options cannot be selected', async () => {
  const onchange = vi.fn();

  render(ChoiceGroup, {
    label: 'Newest per feed',
    onchange,
    options: [
      { label: 'All', value: 'all' },
      { disabled: true, label: 'First 5', value: '5' },
    ],
    value: 'all',
  });

  expect(screen.getByRole('radio', { name: 'First 5' })).toBeDisabled();
  await userEvent.setup().click(screen.getByRole('radio', { name: 'First 5' }));
  expect(screen.getByRole('radio', { name: 'All' })).toBeChecked();
  expect(onchange).not.toHaveBeenCalled();
});

test('ChoiceGroup pill variant keeps single-choice semantics', async () => {
  const onchange = vi.fn();

  render(ChoiceGroup, {
    label: 'Reading density',
    onchange,
    options: [
      { label: 'Compact', value: 'compact' },
      { label: 'Open', value: 'open' },
      { disabled: true, label: 'Relaxed', value: 'relaxed' },
    ],
    value: 'open',
    variant: 'pill',
  });

  expect(screen.getByRole('radiogroup', { name: 'Reading density' })).toBeInTheDocument();
  expect(screen.getByRole('radio', { name: 'Open' })).toBeChecked();
  expect(screen.getByRole('radio', { name: 'Relaxed' })).toBeDisabled();
  await userEvent.setup().click(screen.getByRole('radio', { name: 'Compact' }));
  expect(screen.getByRole('radio', { name: 'Compact' })).toBeChecked();
  expect(onchange).toHaveBeenCalledWith('compact');
});
