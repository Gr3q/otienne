import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import TextField from '../text-field.svelte';

test('TextField renders a visible label and linked helper', () => {
  render(TextField, {
    helper: 'The address you use to open your reader.',
    label: 'Server address',
    placeholder: 'https://…',
  });

  const input = screen.getByLabelText('Server address');
  expect(input).toHaveAttribute('placeholder', 'https://…');
  expect(input).toHaveAccessibleDescription('The address you use to open your reader.');
});

test('TextField reports typed values and preserves supplied values', async () => {
  const oninput = vi.fn();
  render(TextField, { label: 'Username', oninput, value: 'maya' });

  expect(screen.getByLabelText('Username')).toHaveValue('maya');
  await userEvent.setup().type(screen.getByLabelText('Username'), '2');

  expect(screen.getByLabelText('Username')).toHaveValue('maya2');
  expect(oninput).toHaveBeenLastCalledWith('maya2');
});

test('TextField error is linked and announced', () => {
  render(TextField, {
    error: "That doesn't look like a web address.",
    label: 'Server address',
    value: 'reader.example',
  });

  const input = screen.getByLabelText('Server address');
  expect(input).toHaveAttribute('aria-invalid', 'true');
  expect(input).toHaveAccessibleDescription("That doesn't look like a web address.");
  expect(screen.getByRole('alert')).toHaveTextContent("That doesn't look like a web address.");
});

test('TextField replaces helper with error in the same message slot', () => {
  render(TextField, {
    error: "That doesn't look like a web address.",
    helper: 'The address you use to open your reader.',
    label: 'Server address',
    value: 'reader.example',
  });

  const helper = screen.getByText('The address you use to open your reader.');
  const error = screen.getByRole('alert');

  expect(helper).toHaveClass('col-start-1', 'row-start-1', 'invisible');
  expect(helper).toHaveAttribute('aria-hidden', 'true');
  expect(helper.parentElement).toContainElement(error);

  expect(screen.getByLabelText('Server address')).toHaveAccessibleDescription(
    "That doesn't look like a web address.",
  );
});

test('TextField disabled and required states are exposed', () => {
  render(TextField, { disabled: true, label: 'Username', required: true, value: 'maya' });

  const input = screen.getByLabelText('Username');
  expect(input).toBeDisabled();
  expect(input).toBeRequired();
});

test('TextField password control toggles visibility and names the action', async () => {
  render(TextField, { label: 'Password', type: 'password', value: 'secret' });

  const input = screen.getByLabelText('Password');
  const toggle = screen.getByRole('button', { name: 'Show password' });
  expect(input).toHaveAttribute('type', 'password');
  await userEvent.setup().click(toggle);
  expect(input).toHaveAttribute('type', 'text');
  expect(screen.getByRole('button', { name: 'Hide password' })).toBeInTheDocument();
});

test('TextField numeric validation uses numeric input mode', () => {
  render(TextField, {
    error: 'Enter a whole number from 1 to 100, or choose All.',
    inputmode: 'numeric',
    label: 'Articles per source',
    value: '150',
  });

  const input = screen.getByLabelText('Articles per source');
  expect(input).toHaveAttribute('inputmode', 'numeric');
  expect(input).toHaveAttribute('aria-invalid', 'true');
});
