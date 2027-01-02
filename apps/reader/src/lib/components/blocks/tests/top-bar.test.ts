import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import TopBar from '../top-bar.svelte';

test('TopBar toggles Show read and renders the Feed title', async () => {
  const onShowReadChange = vi.fn();

  render(TopBar, {
    onShowReadChange,
    showRead: false,
    title: 'Feed',
  });

  expect(screen.getByRole('heading', { name: 'Feed' })).toBeInTheDocument();

  const toggle = screen.getByRole('button', { name: 'Show read' });
  expect(toggle).toHaveAttribute('aria-pressed', 'false');
  await userEvent.setup().click(toggle);

  expect(onShowReadChange).toHaveBeenCalledWith(true);
});

const EXPECTED_ACTIONS = 3;

test('TopBar reports refresh, controls, and account actions', async () => {
  const onaction = vi.fn();
  const user = userEvent.setup();

  render(TopBar, {
    accountInitial: 'M',
    onaccount: onaction,
    oncontrols: onaction,
    onrefresh: onaction,
    title: 'Feed',
  });

  await user.click(screen.getByRole('button', { name: 'Refresh articles' }));
  await user.click(screen.getByRole('button', { name: 'Feed controls' }));
  await user.click(screen.getByRole('button', { name: 'Account' }));

  expect(onaction).toHaveBeenCalledTimes(EXPECTED_ACTIONS);
});

test('TopBar supports compact source variants and pending refresh', async () => {
  const onback = vi.fn();

  render(TopBar, {
    onback,
    onrefresh: vi.fn(),
    refreshing: true,
    title: 'Field Notes',
  });

  expect(screen.getByRole('heading', { name: 'Field Notes' })).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Refreshing…' })).toHaveAttribute('aria-busy', 'true');
  expect(screen.queryByRole('button', { name: 'Account' })).not.toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Show read' })).not.toBeInTheDocument();

  await userEvent.setup().click(screen.getByRole('button', { name: 'Back' }));
  expect(onback).toHaveBeenCalledOnce();
});

test('TopBar accepts a custom controls label', () => {
  render(TopBar, {
    controlsLabel: 'Source controls',
    oncontrols: vi.fn(),
    title: 'Field Notes',
  });

  expect(screen.getByRole('button', { name: 'Source controls' })).toBeInTheDocument();
});
