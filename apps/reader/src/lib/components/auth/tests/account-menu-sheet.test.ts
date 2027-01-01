import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import AccountMenuSheet from '../account-menu-sheet.svelte';

const identity = { displayName: 'Maya Reader', userId: 'maya', username: 'maya@example.org' };
const displayAddress = 'https://feeds.example.org';

test('AccountMenuSheet shows the signed-in identity, service/server, preference note, and closes', async () => {
  const onclose = vi.fn();

  render(AccountMenuSheet, {
    displayAddress,
    identity,
    onclose,
    onsignout: vi.fn(),
    onswitchaccount: vi.fn(),
    open: true,
    serviceId: 'freshrss-greader',
  });

  expect(screen.getByRole('dialog', { name: 'Account' })).toBeInTheDocument();
  expect(screen.getByText('Maya Reader')).toBeInTheDocument();
  expect(screen.getByText('FreshRSS (GReader) · https://feeds.example.org')).toBeInTheDocument();
  expect(screen.queryByText('maya@example.org')).not.toBeInTheDocument();
  expect(screen.getByText('Preferences are saved on this device.')).toBeInTheDocument();
  expect(screen.queryByText(/No tracking, no ads/u)).not.toBeInTheDocument();
  await userEvent.setup().click(screen.getByRole('button', { name: 'Close' }));
  expect(onclose).toHaveBeenCalledOnce();
});

test('AccountMenuSheet shows the local service without a server address', () => {
  render(AccountMenuSheet, {
    displayAddress: '',
    identity,
    onclose: vi.fn(),
    onsignout: vi.fn(),
    onswitchaccount: vi.fn(),
    open: true,
    serviceId: 'local',
  });

  expect(screen.getByText('On this device')).toBeInTheDocument();
  expect(screen.queryByText('maya@example.org')).not.toBeInTheDocument();
});

test('AccountMenuSheet reports switch and sign-out actions', async () => {
  const onsignout = vi.fn();
  const onswitchaccount = vi.fn();
  const user = userEvent.setup();

  render(AccountMenuSheet, {
    displayAddress,
    identity,
    onclose: vi.fn(),
    onsignout,
    onswitchaccount,
    open: true,
  });

  await user.click(screen.getByRole('button', { name: 'Switch account' }));
  expect(onswitchaccount).toHaveBeenCalledOnce();

  await user.click(screen.getByRole('button', { name: 'Sign out' }));
  expect(onsignout).toHaveBeenCalledOnce();
});
