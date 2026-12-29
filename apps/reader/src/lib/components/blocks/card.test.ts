import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import Card from './card.svelte';
import type { ArticleCardData } from './types';

const baseCard: ArticleCardData = {
  id: 'article-1',
  publishedLabel: '2h ago',
  readLater: false,
  readingState: 'unread',
  sourceName: 'Field Notes',
  starred: false,
  title: 'The quiet architecture of a reading room',
};

const SWIPE_START_X = 200;
const SWIPE_END_X = 80;
const SWIPE_Y = 100;

const makeCard = (overrides: Partial<ArticleCardData>): ArticleCardData => ({
  ...baseCard,
  ...overrides,
});

test('Card renders article context, action labels, and unread state', () => {
  render(Card, { card: baseCard });

  const article = screen.getByRole('article', { name: baseCard.title });

  expect(article).toHaveAccessibleName(baseCard.title);
  expect(screen.getByText('Unread')).toHaveClass('sr-only');
  expect(screen.getByText(baseCard.sourceName)).toBeInTheDocument();
  expect(screen.getByText(baseCard.publishedLabel)).toBeInTheDocument();

  expect(
    screen.getByRole('button', { name: `Open source view: ${baseCard.sourceName}` }),
  ).toBeInTheDocument();

  expect(
    screen.getByRole('button', { name: `Star article: ${baseCard.title}` }),
  ).toBeInTheDocument();
});

test('Card renders in-progress metadata without percentages', () => {
  const { container } = render(Card, {
    card: makeCard({
      progress: 0.4,
      readingMeta: '6 min · 1,240 words',
      readingState: 'in-progress',
    }),
  });

  const article = screen.getByRole('article', { name: baseCard.title });

  expect(screen.getByText('In progress')).toBeInTheDocument();
  expect(screen.getByText('6 min · 1,240 words')).toBeInTheDocument();
  expect(article.textContent).not.toContain('%');
  expect(container.querySelector('article [style*="width"]')).toBeInTheDocument();
});

test('Card hides the visual progress line when progress visibility is off', () => {
  const { container } = render(Card, {
    card: makeCard({
      progress: 0.4,
      progressVisible: false,
      readingState: 'in-progress',
    }),
  });

  expect(screen.getByText('In progress')).toBeInTheDocument();
  expect(container.querySelector('article [style*="width"]')).toBeNull();
});

test('Card renders read, read-later, starred, and dismissed states independently', () => {
  render(Card, {
    card: makeCard({
      dismissed: true,
      readLater: true,
      readingState: 'read',
      starred: true,
    }),
  });

  expect(screen.getByText('Read')).toBeInTheDocument();
  expect(screen.getByRole('img', { name: 'Read later' })).toBeInTheDocument();

  expect(
    screen.getByRole('button', { name: `Unstar article: ${baseCard.title}` }),
  ).toBeInTheDocument();

  expect(
    screen.getByRole('button', { name: `Restore article: ${baseCard.title}` }),
  ).toBeInTheDocument();
});

test('Card opens and invokes source view without opening the article', async () => {
  const onopen = vi.fn();
  const onsource = vi.fn();
  const user = userEvent.setup();

  render(Card, { card: baseCard, onopen, onsource });

  const article = screen.getByRole('article', { name: baseCard.title });
  await user.click(article);
  expect(onopen).toHaveBeenCalledOnce();

  await user.click(
    screen.getByRole('button', { name: `Open source view: ${baseCard.sourceName}` }),
  );

  expect(onsource).toHaveBeenCalledOnce();
  expect(onopen).toHaveBeenCalledOnce();
});

test('Card supports keyboard opening', async () => {
  const onopen = vi.fn();
  render(Card, { card: baseCard, onopen });

  const article = screen.getByRole('article', { name: baseCard.title });
  article.focus();
  await userEvent.setup().keyboard('{Enter}');

  expect(onopen).toHaveBeenCalledOnce();
});

test('Card menu reflects state and reports dismiss and star actions', async () => {
  const ondismiss = vi.fn();
  const ontoggleStar = vi.fn();
  const user = userEvent.setup();

  render(Card, {
    card: makeCard({ readingState: 'read' }),
    ondismiss,
    ontoggleStar,
  });

  await user.click(screen.getByRole('button', { name: 'More actions' }));

  expect(
    screen.getByRole('menuitem', { name: `Mark as unread: ${baseCard.title}` }),
  ).toBeInTheDocument();

  await user.click(screen.getByRole('menuitem', { name: `Dismiss article: ${baseCard.title}` }));
  await user.click(screen.getByRole('button', { name: `Star article: ${baseCard.title}` }));

  expect(ondismiss).toHaveBeenCalledOnce();
  expect(ontoggleStar).toHaveBeenCalledOnce();
});

test('Card menu reports read-later and mark-read actions', async () => {
  const ontoggleRead = vi.fn();
  const ontoggleReadLater = vi.fn();
  const user = userEvent.setup();

  render(Card, {
    card: baseCard,
    ontoggleRead,
    ontoggleReadLater,
  });

  await user.click(screen.getByRole('button', { name: 'More actions' }));
  await user.click(screen.getByRole('menuitem', { name: /Read later:/u }));
  await user.click(screen.getByRole('button', { name: 'More actions' }));
  await user.click(screen.getByRole('menuitem', { name: /Mark as read:/u }));

  expect(ontoggleReadLater).toHaveBeenCalledOnce();
  expect(ontoggleRead).toHaveBeenCalledOnce();
});

test('Card supports left swipe to dismiss', async () => {
  const ondismiss = vi.fn();

  render(Card, { card: baseCard, ondismiss });

  const article = screen.getByRole('article', { name: baseCard.title });
  const pointer = { button: 0, clientY: SWIPE_Y, pointerId: 1, pointerType: 'touch' };

  await fireEvent.pointerDown(article, { ...pointer, clientX: SWIPE_START_X });
  await fireEvent.pointerMove(article, { ...pointer, clientX: SWIPE_END_X });
  await fireEvent.pointerUp(article, { ...pointer, clientX: SWIPE_END_X });

  expect(ondismiss).toHaveBeenCalledOnce();
});

test('Card supports right swipe to defer', async () => {
  const ontoggleReadLater = vi.fn();

  render(Card, { card: baseCard, ontoggleReadLater });

  const article = screen.getByRole('article', { name: baseCard.title });
  const pointer = { button: 0, clientY: SWIPE_Y, pointerId: 1, pointerType: 'touch' };

  await fireEvent.pointerDown(article, { ...pointer, clientX: SWIPE_END_X });
  await fireEvent.pointerMove(article, { ...pointer, clientX: SWIPE_START_X });
  await fireEvent.pointerUp(article, { ...pointer, clientX: SWIPE_START_X });

  expect(ontoggleReadLater).toHaveBeenCalledOnce();
});
