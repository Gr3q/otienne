import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import ConnectForm from './connect-form.svelte';

test('ConnectForm shows the FreshRSS service, data-location help, address helper, and disabled empty submit', () => {
  render(ConnectForm, { onsubmit: vi.fn() });

  expect(screen.getByText('Service')).toBeInTheDocument();
  expect(screen.getByText('FreshRSS (GReader)')).toBeInTheDocument();

  expect(
    screen.getByText(
      'Feeds, articles, and read state stay on your server. Reading progress, read later, dismissed articles, and settings stay on this device and can be exported.',
    ),
  ).toBeInTheDocument();

  expect(screen.getByLabelText('Server address')).toHaveAccessibleDescription(
    'The address you use to open your reader.',
  );

  expect(screen.getByRole('button', { name: 'Continue' })).toBeDisabled();
});

test('ConnectForm trims and submits the server address', async () => {
  const onsubmit = vi.fn();
  const user = userEvent.setup();

  render(ConnectForm, { onsubmit });

  await user.type(screen.getByLabelText('Server address'), ' https://reader.example ');
  await user.click(screen.getByRole('button', { name: 'Continue' }));

  expect(onsubmit).toHaveBeenCalledWith('https://reader.example');
});

test('ConnectForm supports a prefilled address, busy state, and returning to accounts', async () => {
  const onback = vi.fn();

  render(ConnectForm, {
    busy: true,
    initialServerAddress: 'https://reader.example',
    onback,
    onsubmit: vi.fn(),
  });

  expect(screen.getByRole('button', { name: 'Connecting…' })).toHaveAttribute('aria-busy', 'true');
  expect(screen.getByLabelText('Server address')).toHaveValue('https://reader.example');
  expect(screen.getByLabelText('Server address')).toBeDisabled();
  await userEvent.setup().click(screen.getByRole('button', { name: 'Back' }));
  expect(onback).toHaveBeenCalledOnce();
});
