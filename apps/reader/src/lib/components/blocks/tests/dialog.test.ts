import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { createRawSnippet } from 'svelte';
import { expect, test, vi } from 'vitest';
import Dialog from '../dialog.svelte';

const textSnippet = (text: string) => createRawSnippet(() => ({ render: () => text }));

test('Dialog renders an alert dialog with description and safe default focus', () => {
  render(Dialog, {
    actions: [
      { label: 'Cancel', variant: 'ghost' },
      { label: 'Reset', variant: 'primary' },
    ],
    children: textSnippet("This won't change your read articles."),
    oncancel: vi.fn(),
    open: true,
    title: 'Reset Feed controls?',
  });

  const dialog = screen.getByRole('alertdialog', { name: 'Reset Feed controls?' });

  expect(dialog).toHaveAccessibleDescription("This won't change your read articles.");
  expect(screen.getByRole('button', { name: 'Cancel' })).toHaveFocus();
  expect(screen.getByRole('button', { name: 'Reset' })).toBeInTheDocument();
});

test('Dialog actions call their handlers and cancel handles Escape', async () => {
  const onReset = vi.fn();
  const oncancel = vi.fn();
  const user = userEvent.setup();

  render(Dialog, {
    actions: [
      { label: 'Cancel', variant: 'ghost' },
      { label: 'Reset', onclick: onReset, variant: 'primary' },
    ],
    children: textSnippet('Dialog body'),
    oncancel,
    open: true,
    title: 'Reset Feed controls?',
  });

  await user.click(screen.getByRole('button', { name: 'Reset' }));
  expect(onReset).toHaveBeenCalledOnce();

  await user.keyboard('{Escape}');
  expect(oncancel).toHaveBeenCalledOnce();
});

test('Dialog scrim click cancels and error/disabled states render', async () => {
  const oncancel = vi.fn();

  const { container } = render(Dialog, {
    actions: [
      { disabled: true, label: 'Keep me signed in', variant: 'ghost' },
      { label: 'Sign out anyway', pending: true, variant: 'primary' },
    ],
    children: textSnippet('Sign out body'),
    error: 'Sign-out failed.',
    oncancel,
    open: true,
    title: 'Sign out?',
  });

  expect(screen.getByRole('alert')).toHaveTextContent('Sign-out failed.');
  expect(screen.getByRole('button', { name: 'Keep me signed in' })).toBeDisabled();

  expect(screen.getByRole('button', { name: 'Sign out anyway' })).toHaveAttribute(
    'aria-busy',
    'true',
  );

  const scrim = container.querySelector('[role="presentation"]');

  if (scrim !== null) {
    await fireEvent.click(scrim);
  }

  expect(oncancel).toHaveBeenCalledOnce();
});

test('Dialog supports dialog role and renders nothing when closed', () => {
  render(Dialog, {
    actions: [{ label: 'OK', variant: 'primary' }],
    children: textSnippet('Dialog body'),
    open: true,
    role: 'dialog',
    title: 'Notice',
  });

  expect(screen.getByRole('dialog', { name: 'Notice' })).toBeInTheDocument();

  render(Dialog, {
    actions: [{ label: 'OK', variant: 'primary' }],
    children: textSnippet('Hidden'),
    open: false,
    title: 'Hidden',
  });

  expect(screen.queryByRole('dialog', { name: 'Hidden' })).not.toBeInTheDocument();
});

test('Dialog skips a disabled first action for focus and Escape', async () => {
  const oncancel = vi.fn();

  render(Dialog, {
    actions: [
      { disabled: true, label: 'Keep me signed in', variant: 'ghost' },
      { label: 'Sign out anyway', variant: 'primary' },
    ],
    children: textSnippet('Sign out body'),
    oncancel,
    open: true,
    title: 'Sign out?',
  });

  expect(screen.getByRole('button', { name: 'Sign out anyway' })).toHaveFocus();
  await userEvent.setup().keyboard('{Escape}');
  expect(oncancel).toHaveBeenCalledOnce();
});

const renderDialogActions = () => {
  const { unmount } = render(Dialog, {
    actions: [
      { label: 'Cancel', variant: 'ghost' },
      { label: 'Reset', variant: 'primary' },
    ],
    children: textSnippet('Dialog body'),
    oncancel: vi.fn(),
    open: true,
    title: 'Reset Feed controls?',
  });

  return {
    cancel: screen.getByRole('button', { name: 'Cancel' }),
    reset: screen.getByRole('button', { name: 'Reset' }),
    unmount,
  };
};

test('Dialog traps focus within its actions', async () => {
  const user = userEvent.setup();
  const { cancel, reset } = renderDialogActions();

  expect(cancel).toHaveFocus();
  await user.tab();
  expect(reset).toHaveFocus();
  await user.tab();
  expect(cancel).toHaveFocus();
  await user.tab({ shift: true });
  expect(reset).toHaveFocus();
});

const createOpener = () => {
  const opener = document.createElement('button');

  opener.textContent = 'Open dialog';
  document.body.append(opener);
  opener.focus();

  return opener;
};

test('Dialog restores focus to the opener on unmount', () => {
  const opener = createOpener();
  const { cancel, unmount } = renderDialogActions();

  expect(cancel).toHaveFocus();
  unmount();
  expect(opener).toHaveFocus();
  opener.remove();
});

test('Dialog restores focus to a configured return target', () => {
  const opener = createOpener();
  const target = document.createElement('div');

  target.tabIndex = 0;
  document.body.append(target);

  const { unmount } = render(Dialog, {
    actions: [{ label: 'OK', variant: 'primary' }],
    children: textSnippet('Dialog body'),
    open: true,
    returnFocus: () => target,
    title: 'Notice',
  });

  expect(screen.getByRole('button', { name: 'OK' })).toHaveFocus();
  unmount();
  expect(target).toHaveFocus();
  opener.remove();
  target.remove();
});

test('Dialog handles Escape without leaking it to window listeners', async () => {
  const oncancel = vi.fn();
  const onWindowKeydown = vi.fn<() => void>();
  const user = userEvent.setup();

  render(Dialog, {
    actions: [{ label: 'OK', variant: 'primary' }],
    children: textSnippet('Dialog body'),
    oncancel,
    open: true,
    title: 'Notice',
  });

  globalThis.addEventListener('keydown', onWindowKeydown);
  await user.keyboard('{Escape}');

  expect(oncancel).toHaveBeenCalledOnce();
  expect(onWindowKeydown).not.toHaveBeenCalled();
  globalThis.removeEventListener('keydown', onWindowKeydown);
});
