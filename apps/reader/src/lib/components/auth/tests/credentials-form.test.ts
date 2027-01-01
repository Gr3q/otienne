import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import type { CredentialField } from '../../../auth/types';
import CredentialsForm from '../credentials-form.svelte';

const fields: readonly CredentialField[] = [
  { id: 'username', label: 'Username', secret: false },
  {
    help: 'Use the API password from your reader profile.',
    id: 'api_password',
    label: 'API password',
    secret: true,
  },
];

test('CredentialsForm renders provider-supplied fields and submits their values', async () => {
  const onsubmit = vi.fn();
  const user = userEvent.setup();

  render(CredentialsForm, { fields, initialValues: { username: 'maya' }, onsubmit });

  expect(screen.getByLabelText('Username')).toHaveValue('maya');
  expect(screen.getByLabelText('API password')).toHaveAttribute('type', 'password');
  expect(screen.getByText('Use the API password from your reader profile.')).toBeInTheDocument();

  await user.type(screen.getByLabelText('API password'), 'secret');
  await user.click(screen.getByRole('button', { name: 'Sign in' }));

  expect(onsubmit).toHaveBeenCalledWith({ api_password: 'secret', username: 'maya' });
});

test('CredentialsForm keeps entered values when an error appears', async () => {
  const onsubmit = vi.fn();
  const user = userEvent.setup();
  const initialValues = { username: 'maya' };

  const { rerender } = render(CredentialsForm, {
    fields,
    initialValues,
    onsubmit,
  });

  await user.type(screen.getByLabelText('API password'), 'wrong');

  await rerender({
    error: "That username or password didn't work.",
    fields,
    initialValues,
    onsubmit,
  });

  expect(screen.getByRole('alert')).toHaveTextContent("That username or password didn't work.");
  expect(screen.getByLabelText('Username')).toHaveValue('maya');
  expect(screen.getByLabelText('API password')).toHaveValue('wrong');
});

test('CredentialsForm restores preserved values after an invalid attempt', () => {
  render(CredentialsForm, {
    error: "That username or password didn't work.",
    fields,
    initialValues: { api_password: 'wrong', username: 'maya' },
    onsubmit: vi.fn(),
  });

  expect(screen.getByRole('alert')).toHaveTextContent("That username or password didn't work.");
  expect(screen.getByLabelText('Username')).toHaveValue('maya');
  expect(screen.getByLabelText('API password')).toHaveValue('wrong');

  expect(screen.getByLabelText('API password')).toHaveAccessibleDescription(
    "That username or password didn't work.",
  );

  expect(screen.getByText('Use the API password from your reader profile.')).toHaveAttribute(
    'aria-hidden',
    'true',
  );
});

test('CredentialsForm exposes busy state and the change-server action', async () => {
  const onback = vi.fn();
  const onsubmit = vi.fn();

  render(CredentialsForm, { busy: true, fields, onback, onsubmit });

  expect(screen.getByRole('button', { name: 'Signing in…' })).toHaveAttribute('aria-busy', 'true');
  expect(screen.getByLabelText('Username')).toBeDisabled();
  expect(screen.getByLabelText('API password')).toBeDisabled();
  await userEvent.setup().click(screen.getByRole('button', { name: 'Change server' }));
  expect(onback).toHaveBeenCalledOnce();
});

test('CredentialsForm accepts a custom back label', async () => {
  const onback = vi.fn();

  render(CredentialsForm, {
    backLabel: 'Back',
    fields: [{ id: 'username', label: 'Username', secret: false }],
    onback,
    onsubmit: vi.fn(),
  });

  await userEvent.setup().click(screen.getByRole('button', { name: 'Back' }));
  expect(onback).toHaveBeenCalledOnce();
});
