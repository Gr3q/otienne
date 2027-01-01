import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { createRawSnippet } from 'svelte';
import { expect, test, vi } from 'vitest';
import ReaderContent from '../reader-content.svelte';
import type { ReaderArticleData } from '../types';

const baseArticle: ReaderArticleData = {
  publishedLabel: '12 March 2026',
  readLater: false,
  readingMeta: '6 min · 1,240 words',
  readingState: 'unread',
  sourceName: 'Field Notes',
  starred: false,
  title: 'The quiet architecture of a reading room',
};

const bodySnippet = createRawSnippet(() => ({
  render: () => '<p>Article body copy</p>',
}));

const makeArticle = (overrides: Partial<ReaderArticleData>): ReaderArticleData => ({
  ...baseArticle,
  ...overrides,
});

test('ReaderContent renders metadata, body, and open-original action', async () => {
  const onopenoriginal = vi.fn();

  render(ReaderContent, {
    article: baseArticle,
    body: bodySnippet,
    onopenoriginal,
  });

  expect(screen.getByRole('heading', { level: 1, name: baseArticle.title })).toBeInTheDocument();

  expect(screen.getByText('Field Notes')).toBeInTheDocument();
  expect(screen.getByText('12 March 2026')).toBeInTheDocument();
  expect(screen.getByText('6 min · 1,240 words')).toBeInTheDocument();
  expect(screen.getByText('Article body copy')).toBeInTheDocument();

  await userEvent.setup().click(screen.getByRole('button', { name: 'Open original' }));
  expect(onopenoriginal).toHaveBeenCalledOnce();
});

test('ReaderContent header actions report state and callbacks', async () => {
  const onback = vi.fn();
  const ontoggleReadLater = vi.fn();
  const user = userEvent.setup();

  render(ReaderContent, {
    article: makeArticle({ readLater: true, starred: true }),
    onback,
    ontoggleReadLater,
  });

  await user.click(screen.getByRole('button', { name: `Back from ${baseArticle.title}` }));
  await user.click(screen.getByRole('button', { name: `Remove from Later: ${baseArticle.title}` }));

  expect(onback).toHaveBeenCalledOnce();
  expect(ontoggleReadLater).toHaveBeenCalledOnce();
});

test('ReaderContent star action reflects starred state', async () => {
  const ontoggleStar = vi.fn();

  render(ReaderContent, {
    article: makeArticle({ readLater: true, starred: true }),
    ontoggleStar,
  });

  await userEvent
    .setup()
    .click(screen.getByRole('button', { name: `Unstar article: ${baseArticle.title}` }));

  expect(ontoggleStar).toHaveBeenCalledOnce();
});

test('ReaderContent More menu marks a read article unread', async () => {
  const onmarkRead = vi.fn();
  const onmarkUnread = vi.fn();
  const user = userEvent.setup();

  render(ReaderContent, {
    article: makeArticle({ readingState: 'read' }),
    onmarkRead,
    onmarkUnread,
  });

  await user.click(screen.getByRole('button', { name: 'More actions' }));
  expect(screen.queryByRole('menuitem', { name: /Mark as read:/u })).toBeNull();
  await user.click(screen.getByRole('menuitem', { name: `Mark as unread: ${baseArticle.title}` }));

  expect(onmarkRead).not.toHaveBeenCalled();
  expect(onmarkUnread).toHaveBeenCalledOnce();
});

test('ReaderContent More menu marks an unread article read', async () => {
  const onmarkRead = vi.fn();
  const onmarkUnread = vi.fn();
  const user = userEvent.setup();

  render(ReaderContent, {
    article: makeArticle({ readingState: 'unread' }),
    onmarkRead,
    onmarkUnread,
  });

  await user.click(screen.getByRole('button', { name: 'More actions' }));
  expect(screen.queryByRole('menuitem', { name: /Mark as unread:/u })).toBeNull();
  await user.click(screen.getByRole('menuitem', { name: `Mark as read: ${baseArticle.title}` }));

  expect(onmarkRead).toHaveBeenCalledOnce();
  expect(onmarkUnread).not.toHaveBeenCalled();
});

test('ReaderContent in-progress More menu offers mark read and mark unread', async () => {
  const onmarkRead = vi.fn();
  const onmarkUnread = vi.fn();
  const user = userEvent.setup();

  render(ReaderContent, {
    article: makeArticle({ progress: 0.62, readingState: 'in-progress' }),
    onmarkRead,
    onmarkUnread,
  });

  await user.click(screen.getByRole('button', { name: 'More actions' }));
  await user.click(screen.getByRole('menuitem', { name: `Mark as read: ${baseArticle.title}` }));
  await user.click(screen.getByRole('button', { name: 'More actions' }));
  await user.click(screen.getByRole('menuitem', { name: `Mark as unread: ${baseArticle.title}` }));

  expect(onmarkRead).toHaveBeenCalledOnce();
  expect(onmarkUnread).toHaveBeenCalledOnce();
});

test('ReaderContent More menu dismisses and opens original', async () => {
  const ondismiss = vi.fn();
  const onopenoriginal = vi.fn();
  const user = userEvent.setup();

  render(ReaderContent, {
    article: baseArticle,
    ondismiss,
    onopenoriginal,
  });

  await user.click(screen.getByRole('button', { name: 'More actions' }));
  await user.click(screen.getByRole('menuitem', { name: /Open original:/u }));
  await user.click(screen.getByRole('button', { name: 'More actions' }));
  await user.click(screen.getByRole('menuitem', { name: `Dismiss article: ${baseArticle.title}` }));

  expect(onopenoriginal).toHaveBeenCalledOnce();
  expect(ondismiss).toHaveBeenCalledOnce();
});

test('ReaderContent shows quiet progress and resume note for in-progress reading', () => {
  const { container } = render(ReaderContent, {
    article: makeArticle({
      progress: 0.62,
      readingState: 'in-progress',
      resumed: true,
    }),
  });

  expect(screen.getByText('Resumed where you left off')).toBeInTheDocument();
  expect(container.querySelector('.reader-progress > span')).toHaveStyle('width: 62%');
  expect(container.textContent).not.toContain('%');
});

test('ReaderContent hides the progress line when progress visibility is off', () => {
  const { container } = render(ReaderContent, {
    article: makeArticle({
      progress: 0.62,
      readingState: 'in-progress',
      resumed: true,
      showProgress: false,
    }),
  });

  expect(container.querySelector('.reader-progress')).toBeNull();
  expect(screen.getByText('Resumed where you left off')).toBeInTheDocument();
});

test('ReaderContent renders offline-cached note', () => {
  render(ReaderContent, {
    article: baseArticle,
    offlineCached: true,
  });

  expect(screen.getByRole('status')).toHaveTextContent(
    "Offline — showing saved article. Changes will sync when you're back online.",
  );
});

test('ReaderContent unavailable and error states offer retry and open original', async () => {
  const onretry = vi.fn();
  const onopenoriginal = vi.fn();
  const user = userEvent.setup();

  render(ReaderContent, {
    article: baseArticle,
    onopenoriginal,
    onretry,
    status: 'offline-unavailable',
  });

  expect(
    screen.getByText("This article isn't available offline. Try again when you're connected."),
  ).toBeInTheDocument();

  await user.click(screen.getByRole('button', { name: 'Retry' }));
  await user.click(screen.getByRole('button', { name: 'Open original' }));

  expect(onretry).toHaveBeenCalledOnce();
  expect(onopenoriginal).toHaveBeenCalledOnce();
});

test('ReaderContent error state shows load error', () => {
  render(ReaderContent, { article: baseArticle, status: 'error' });

  expect(screen.getByText("This article couldn't be loaded.")).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Retry' })).toBeInTheDocument();
});

test('ReaderContent loading state is busy and hides article content', () => {
  const { container } = render(ReaderContent, {
    article: baseArticle,
    status: 'loading',
  });

  expect(container.querySelector('[aria-busy="true"]')).toBeInTheDocument();
  expect(container.querySelector('[aria-busy="true"] .skeleton-pulse')).toBeInTheDocument();
  expect(screen.queryByRole('heading', { name: baseArticle.title })).not.toBeInTheDocument();
});

test('ReaderContent immersive mode hides chrome and restores it on dwell controls', async () => {
  const { container } = render(ReaderContent, {
    article: baseArticle,
    body: bodySnippet,
    immersive: true,
  });

  const surface = container.querySelector('section');

  if (surface !== null) {
    await userEvent.setup().click(surface);
  }

  expect(
    screen.queryByRole('button', { name: `Back from ${baseArticle.title}` }),
  ).not.toBeInTheDocument();

  await userEvent.setup().click(screen.getByRole('button', { name: 'Show reader controls' }));

  const back = screen.getByRole('button', { name: `Back from ${baseArticle.title}` });

  expect(back).toBeInTheDocument();

  await waitFor(() => {
    expect(back).toHaveFocus();
  });
});
