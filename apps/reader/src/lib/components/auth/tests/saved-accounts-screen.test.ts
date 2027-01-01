import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import type { SavedAccount } from '../../../auth/types';
import SavedAccountsScreen from '../saved-accounts-screen.svelte';

const EXPECTED_ACCOUNT_COUNT = 2;
const ACCOUNT_KEY_MAYA = 'greader:https://feeds.example.org/api/greader.php\u0000maya';

const storedAccount: SavedAccount = {
  account: { connectionId: 'greader:https://feeds.example.org/api/greader.php', userId: 'maya' },
  backendKind: 'greader',
  displayAddress: 'feeds.example.org',
  hasStoredAccess: true,
  identity: { displayName: 'Maya Reader', userId: 'maya', username: 'maya' },
  serviceId: 'freshrss-greader',
};

const signedOutAccount: SavedAccount = {
  account: { connectionId: 'greader:https://feeds.example.org/api/greader.php', userId: 'sam' },
  backendKind: 'greader',
  displayAddress: 'feeds.example.org',
  hasStoredAccess: false,
  identity: { displayName: 'Sam', userId: 'sam', username: 'sam' },
  serviceId: 'freshrss-greader',
};

test('SavedAccountsScreen shows identity, service, sign-in state, current marker, and note', () => {
  render(SavedAccountsScreen, {
    accounts: [storedAccount, signedOutAccount],
    currentAccount: storedAccount.account,
    onadd: vi.fn(),
    onremove: vi.fn(),
    onselect: vi.fn(),
  });

  expect(screen.getByRole('heading', { name: 'Choose an account' })).toBeInTheDocument();
  expect(screen.getByText('Maya Reader')).toBeInTheDocument();
  expect(screen.getByText('Sam')).toBeInTheDocument();

  expect(screen.getAllByText('FreshRSS (GReader) · feeds.example.org')).toHaveLength(
    EXPECTED_ACCOUNT_COUNT,
  );

  expect(screen.getByText('Sign in needed')).toBeInTheDocument();
  expect(screen.getByText('Current')).toBeInTheDocument();
  expect(screen.getByText('Saved accounts stay on this device.')).toBeInTheDocument();
});

test('SavedAccountsScreen reports select and add actions', async () => {
  const onadd = vi.fn();
  const onselect = vi.fn();
  const user = userEvent.setup();

  render(SavedAccountsScreen, {
    accounts: [storedAccount, signedOutAccount],
    onadd,
    onremove: vi.fn(),
    onselect,
  });

  await user.click(screen.getByRole('button', { name: /^Maya Reader/u }));
  expect(onselect).toHaveBeenCalledWith(storedAccount);

  await user.click(screen.getByRole('button', { name: 'Add another account' }));
  expect(onadd).toHaveBeenCalledOnce();
});

test('SavedAccountsScreen reports remove for the chosen account', async () => {
  const onremove = vi.fn();
  const user = userEvent.setup();

  render(SavedAccountsScreen, {
    accounts: [storedAccount, signedOutAccount],
    onadd: vi.fn(),
    onremove,
    onselect: vi.fn(),
  });

  const [removeFirst] = screen.getAllByRole('button', { name: /Remove account: /u });

  if (removeFirst === undefined) {
    throw new Error('expected a remove button');
  }

  await user.click(removeFirst);
  expect(onremove).toHaveBeenCalledWith(storedAccount);
});

test('SavedAccountsScreen shows an error, busy state, and optional back', async () => {
  const onback = vi.fn();

  render(SavedAccountsScreen, {
    accounts: [storedAccount, signedOutAccount],
    busyKey: ACCOUNT_KEY_MAYA,
    error: 'Check your connection and try again.',
    onadd: vi.fn(),
    onback,
    onremove: vi.fn(),
    onselect: vi.fn(),
  });

  expect(screen.getByText('Check your connection and try again.')).toBeInTheDocument();

  const signingIn = screen.getByText('Signing in…');
  const accountButton = screen.getByRole('button', { name: /^Maya Reader/u });

  expect(signingIn).toHaveAttribute('role', 'status');
  expect(accountButton).toBeDisabled();
  expect(accountButton).not.toContainElement(signingIn);
  await userEvent.setup().click(screen.getByRole('button', { name: 'Back' }));
  expect(onback).toHaveBeenCalledOnce();
});

test('SavedAccountsScreen omits the address separator when an account has no server address', () => {
  const localAccount: SavedAccount = {
    ...storedAccount,
    backendKind: 'local',
    displayAddress: '',
    serviceId: 'local',
  };

  render(SavedAccountsScreen, {
    accounts: [localAccount],
    onadd: vi.fn(),
    onremove: vi.fn(),
    onselect: vi.fn(),
  });

  expect(screen.getByText('On this device')).toBeInTheDocument();
});
