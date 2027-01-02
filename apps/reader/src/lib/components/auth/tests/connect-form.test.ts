import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import ConnectForm from '../connect-form.svelte';

const MIXED_LOCATION_HELP =
  'Feeds, articles, and read state stay on your server. Reading progress, read later, dismissed articles, and settings stay on this device and can be exported. Works without FreshRSS extensions.';

const expectNoLocationHelp = () => {
  expect(screen.queryByText(MIXED_LOCATION_HELP)).not.toBeInTheDocument();

  expect(
    screen.queryByText('Everything is stored locally on this device.'),
  ).not.toBeInTheDocument();

  expect(screen.queryByText('Everything is stored on your server.')).not.toBeInTheDocument();
};

test('ConnectForm starts with no service selected', () => {
  render(ConnectForm, { onsubmit: vi.fn() });

  const serviceSelect = screen.getByLabelText('Service');

  expect(serviceSelect).toHaveValue('');
  expect(screen.getByRole('option', { name: 'Select a service' })).toBeDisabled();
  expect(screen.getByRole('option', { name: 'FreshRSS (GReader)' })).toBeInTheDocument();
  expect(screen.queryByLabelText('Server address')).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Continue' })).toBeDisabled();
});

test('ConnectForm hides service help and blocks submit while no service is selected', async () => {
  const onsubmit = vi.fn();

  render(ConnectForm, { onsubmit });

  const serviceSelect = screen.getByLabelText('Service');

  expectNoLocationHelp();

  const form = serviceSelect.closest('form');

  if (form === null) {
    throw new Error('ConnectForm should render a form');
  }

  await fireEvent.submit(form);
  expect(onsubmit).not.toHaveBeenCalled();
});

test('ConnectForm shows FreshRSS help and server address after selection', async () => {
  const user = userEvent.setup();

  render(ConnectForm, { onsubmit: vi.fn() });

  await user.selectOptions(screen.getByLabelText('Service'), 'freshrss-greader');

  expect(screen.getByText(MIXED_LOCATION_HELP)).toBeInTheDocument();

  const address = screen.getByLabelText('Server address');

  expect(address).toHaveAccessibleDescription('The address you use to open your reader.');
  expect(screen.getByRole('button', { name: 'Continue' })).toBeDisabled();
});

test('ConnectForm trims and submits the server address', async () => {
  const onsubmit = vi.fn();
  const user = userEvent.setup();

  render(ConnectForm, { onsubmit });

  await user.selectOptions(screen.getByLabelText('Service'), 'freshrss-greader');
  await user.type(screen.getByLabelText('Server address'), ' https://reader.example ');
  await user.click(screen.getByRole('button', { name: 'Continue' }));

  expect(onsubmit).toHaveBeenCalledWith({
    serverAddress: 'https://reader.example',
    serviceId: 'freshrss-greader',
  });
});

test('ConnectForm supports the local service without a server address', async () => {
  const onsubmit = vi.fn();
  const user = userEvent.setup();

  render(ConnectForm, { onsubmit });

  await user.selectOptions(screen.getByLabelText('Service'), 'local');

  expect(screen.getByText('Everything is stored locally on this device.')).toBeInTheDocument();
  expect(screen.queryByLabelText('Server address')).not.toBeInTheDocument();

  const continueButton = screen.getByRole('button', { name: 'Continue' });

  expect(continueButton).toBeEnabled();

  await user.click(continueButton);
  expect(onsubmit).toHaveBeenCalledWith({ serviceId: 'local' });
});

test('ConnectForm supports a prefilled address and service, busy state, and returning to accounts', async () => {
  const onback = vi.fn();

  render(ConnectForm, {
    busy: true,
    initialServerAddress: 'https://reader.example',
    initialServiceId: 'freshrss-greader',
    onback,
    onsubmit: vi.fn(),
  });

  expect(screen.getByLabelText('Service')).toHaveValue('freshrss-greader');
  expect(screen.getByText(MIXED_LOCATION_HELP)).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Connecting…' })).toHaveAttribute('aria-busy', 'true');
  expect(screen.getByLabelText('Server address')).toHaveValue('https://reader.example');
  expect(screen.getByLabelText('Server address')).toBeDisabled();
  await userEvent.setup().click(screen.getByRole('button', { name: 'Back' }));
  expect(onback).toHaveBeenCalledOnce();
});

test('ConnectForm can reopen with the local service selected', () => {
  render(ConnectForm, {
    initialServiceId: 'local',
    onsubmit: vi.fn(),
  });

  expect(screen.getByLabelText('Service')).toHaveValue('local');
  expect(screen.getByText('Everything is stored locally on this device.')).toBeInTheDocument();
  expect(screen.queryByLabelText('Server address')).not.toBeInTheDocument();
});
