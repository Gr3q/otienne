import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { createRawSnippet } from 'svelte';
import { expect, test, vi } from 'vitest';
import Sheet from '../sheet.svelte';

const textSnippet = (text: string) => createRawSnippet(() => ({ render: () => text }));

test('Sheet renders an accessible dialog and closes from its close button', async () => {
  const onclose = vi.fn();

  render(Sheet, {
    children: textSnippet('<p>Sheet body</p>'),
    onclose,
    open: true,
    title: 'Feed controls',
  });

  const dialog = screen.getByRole('dialog', { name: 'Feed controls' });

  expect(dialog).toHaveAttribute('aria-modal', 'true');
  expect(screen.getByRole('button', { name: 'Close' })).toHaveFocus();
  expect(screen.getByRole('tooltip', { hidden: true })).toHaveAttribute('data-open', 'false');

  await userEvent.setup().click(screen.getByRole('button', { name: 'Close' }));
  expect(onclose).toHaveBeenCalledOnce();
});

test('Sheet closes on Escape and scrim click', async () => {
  const onclose = vi.fn();

  const { container } = render(Sheet, {
    children: textSnippet('<p>Sheet body</p>'),
    onclose,
    open: true,
    title: 'Feed controls',
  });

  await userEvent.setup().keyboard('{Escape}');
  expect(onclose).toHaveBeenCalledOnce();

  const scrim = container.querySelector('[role="presentation"]');

  if (scrim !== null) {
    await fireEvent.click(scrim);
  }

  expect(onclose.mock.calls.length).toBeGreaterThan(1);
});

const createOpener = () => {
  const opener = document.createElement('button');

  opener.textContent = 'Open sheet';
  document.body.append(opener);
  opener.focus();

  return opener;
};

const renderTrapSheet = () => {
  const { unmount } = render(Sheet, {
    children: textSnippet('<button type="button">Inner action</button>'),
    onclose: vi.fn(),
    open: true,
    title: 'Feed controls',
  });

  return {
    close: screen.getByRole('button', { name: 'Close' }),
    inner: screen.getByRole('button', { name: 'Inner action' }),
    unmount,
  };
};

test('Sheet traps focus in both directions', async () => {
  const user = userEvent.setup();
  const { close, inner } = renderTrapSheet();

  expect(close).toHaveFocus();
  await user.tab();
  expect(inner).toHaveFocus();
  await user.tab();
  expect(close).toHaveFocus();
  await user.tab({ shift: true });
  expect(inner).toHaveFocus();
});

test('Sheet restores focus to the opener on unmount', () => {
  const opener = createOpener();
  const { unmount } = renderTrapSheet();

  expect(screen.getByRole('button', { name: 'Close' })).toHaveFocus();
  unmount();
  expect(opener).toHaveFocus();
  opener.remove();
});

test('Sheet renders nothing when closed', () => {
  render(Sheet, {
    children: textSnippet('Sheet body'),
    onclose: vi.fn(),
    open: false,
    title: 'Feed controls',
  });

  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
});

const DRAG_START_Y = 100;
const DRAG_END_Y = 220;

test('Sheet closes when dragged down past the threshold', async () => {
  const onclose = vi.fn();

  render(Sheet, {
    children: textSnippet('<p>Sheet body</p>'),
    onclose,
    open: true,
    title: 'Feed controls',
  });

  const heading = screen.getByRole('heading', { name: 'Feed controls' });
  const pointer = { button: 0, clientX: 10, pointerId: 1, pointerType: 'touch' };

  await fireEvent.pointerDown(heading, { ...pointer, clientY: DRAG_START_Y });
  await fireEvent.pointerMove(heading, { ...pointer, clientY: DRAG_END_Y });
  await fireEvent.pointerUp(heading, { ...pointer, clientY: DRAG_END_Y });

  expect(onclose).toHaveBeenCalledOnce();
});
