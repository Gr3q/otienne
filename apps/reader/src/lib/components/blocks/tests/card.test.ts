// oxlint-disable eslint/max-lines -- Card tests cover rendering, actions, menus, and gesture directions.
// oxlint-disable eslint/max-statements -- Card gesture tests perform pointer sequences and assert several states.
import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import Card from '../card.svelte';
import { formatPublishedLabel } from '../../../utils/relative-time';
import type { ArticleCardData } from '../types';

const baseCard: ArticleCardData = {
  id: 'article-1',
  publishedAt: '2020-01-02T12:00:00Z',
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
  render(Card, { card: baseCard, onsource: vi.fn(), ontoggleStar: vi.fn() });

  const article = screen.getByRole('article', { name: baseCard.title });

  expect(article).toHaveAccessibleName(baseCard.title);
  expect(screen.getByRole('heading', { name: baseCard.title })).toHaveClass('line-clamp-3');
  expect(screen.getByText('Unread')).toHaveClass('sr-only');
  expect(screen.getByText(baseCard.sourceName)).toBeInTheDocument();
  expect(screen.getByText(formatPublishedLabel(baseCard.publishedAt))).toBeInTheDocument();

  expect(
    screen.getByRole('button', { name: `Open source view: ${baseCard.sourceName}` }),
  ).toBeInTheDocument();

  expect(
    screen.getByRole('button', { name: `Star article: ${baseCard.title}` }),
  ).toBeInTheDocument();
});

test('Card without handlers renders no dead controls or focus target', async () => {
  const { container } = render(Card, { card: baseCard });
  const article = screen.getByRole('article', { name: baseCard.title });
  const pointer = { button: 0, clientY: SWIPE_Y, pointerId: 1, pointerType: 'touch' };

  expect(article).not.toHaveAttribute('tabindex');
  expect(screen.queryAllByRole('button')).toHaveLength(0);
  expect(container.querySelector('[role="menu"]')).toBeNull();

  await fireEvent.pointerDown(article, { ...pointer, clientX: SWIPE_START_X });
  await fireEvent.pointerMove(article, { ...pointer, clientX: SWIPE_END_X });
  await fireEvent.pointerUp(article, { ...pointer, clientX: SWIPE_END_X });

  expect(article.style.transform).toBe('translateX(0px)');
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
    onrestore: vi.fn(),
    ontoggleStar: vi.fn(),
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

test('Card menu reflects state, dismisses, and returns focus to its trigger', async () => {
  const ondismiss = vi.fn();
  const user = userEvent.setup();

  render(Card, {
    card: makeCard({ readingState: 'read' }),
    ondismiss,
    onmarkUnread: vi.fn(),
  });

  await user.click(screen.getByRole('button', { name: 'More actions' }));

  expect(
    screen.getByRole('menuitem', { name: `Mark as unread: ${baseCard.title}` }),
  ).toBeInTheDocument();

  expect(screen.queryByRole('menuitem', { name: /Mark as read:/u })).toBeNull();

  await user.click(screen.getByRole('menuitem', { name: `Dismiss article: ${baseCard.title}` }));

  expect(screen.getByRole('button', { name: 'More actions' })).toHaveFocus();
  expect(ondismiss).toHaveBeenCalledOnce();
});

test('Card star button reports the toggle', async () => {
  const ontoggleStar = vi.fn();

  render(Card, { card: baseCard, ontoggleStar });

  await userEvent
    .setup()
    .click(screen.getByRole('button', { name: `Star article: ${baseCard.title}` }));

  expect(ontoggleStar).toHaveBeenCalledOnce();
});

test('Card menu reports read-later and mark-read actions', async () => {
  const onmarkRead = vi.fn();
  const ontoggleReadLater = vi.fn();
  const user = userEvent.setup();

  render(Card, {
    card: baseCard,
    onmarkRead,
    ontoggleReadLater,
  });

  await user.click(screen.getByRole('button', { name: 'More actions' }));
  await user.click(screen.getByRole('menuitem', { name: /Read later:/u }));
  await user.click(screen.getByRole('button', { name: 'More actions' }));
  await user.click(screen.getByRole('menuitem', { name: /Mark as read:/u }));

  expect(ontoggleReadLater).toHaveBeenCalledOnce();
  expect(onmarkRead).toHaveBeenCalledOnce();
});

test('Card in-progress menu offers mark read and mark unread', async () => {
  const onmarkRead = vi.fn();
  const onmarkUnread = vi.fn();
  const user = userEvent.setup();

  render(Card, {
    card: makeCard({ progress: 0.4, readingState: 'in-progress' }),
    onmarkRead,
    onmarkUnread,
  });

  await user.click(screen.getByRole('button', { name: 'More actions' }));
  await user.click(screen.getByRole('menuitem', { name: `Mark as read: ${baseCard.title}` }));
  await user.click(screen.getByRole('button', { name: 'More actions' }));
  await user.click(screen.getByRole('menuitem', { name: `Mark as unread: ${baseCard.title}` }));

  expect(onmarkRead).toHaveBeenCalledOnce();
  expect(onmarkUnread).toHaveBeenCalledOnce();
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

test('Card menu renders in a portal and padding clicks stay inside it', async () => {
  const onopen = vi.fn();

  render(Card, { card: baseCard, ondismiss: vi.fn(), onopen });
  await userEvent.setup().click(screen.getByRole('button', { name: 'More actions' }));

  const menu = screen.getByRole('menu');

  expect(menu.parentElement).toBe(document.body);
  await fireEvent.click(menu);
  expect(onopen).not.toHaveBeenCalled();
});

test('Card desktop quick actions report read later and dismiss', async () => {
  const ondismiss = vi.fn();
  const ontoggleReadLater = vi.fn();
  const user = userEvent.setup();

  render(Card, { card: baseCard, ondismiss, ontoggleReadLater });

  await user.click(screen.getByRole('button', { name: `Read later: ${baseCard.title}` }));
  await user.click(screen.getByRole('button', { name: `Dismiss article: ${baseCard.title}` }));

  expect(ontoggleReadLater).toHaveBeenCalledOnce();
  expect(ondismiss).toHaveBeenCalledOnce();
});

test('Card menu closes when focus tabs out of the portaled panel', async () => {
  const user = userEvent.setup();

  render(Card, { card: baseCard, ondismiss: vi.fn() });
  await user.click(screen.getByRole('button', { name: 'More actions' }));

  const menu = screen.getByRole('menu');

  await user.tab();
  await user.tab();
  await user.tab();
  await user.tab();

  expect(menu).not.toBeInTheDocument();
});

test('Card only exposes and arms the swipe direction that has a handler', async () => {
  const ondismiss = vi.fn();

  const { container } = render(Card, { card: baseCard, ondismiss });

  const underlay = container.querySelector('.pointer-events-none.absolute');
  const article = screen.getByRole('article', { name: baseCard.title });
  const pointer = { button: 0, clientY: SWIPE_Y, pointerId: 1, pointerType: 'touch' };

  expect(underlay).toHaveTextContent('Dismiss');
  expect(underlay).not.toHaveTextContent('Read later');

  await fireEvent.pointerDown(article, { ...pointer, clientX: SWIPE_END_X });
  await fireEvent.pointerMove(article, { ...pointer, clientX: SWIPE_START_X });
  await fireEvent.pointerUp(article, { ...pointer, clientX: SWIPE_START_X });

  expect(article.style.transform).toBe('translateX(0px)');
  expect(ondismiss).not.toHaveBeenCalled();

  await fireEvent.pointerDown(article, { ...pointer, clientX: SWIPE_START_X });
  await fireEvent.pointerMove(article, { ...pointer, clientX: SWIPE_END_X });
  await fireEvent.pointerUp(article, { ...pointer, clientX: SWIPE_END_X });

  expect(ondismiss).toHaveBeenCalledOnce();
});

test('Card hides the dismiss swipe label when only read later is available', async () => {
  const ontoggleReadLater = vi.fn();

  const { container } = render(Card, { card: baseCard, ontoggleReadLater });

  const underlay = container.querySelector('.pointer-events-none.absolute');
  const article = screen.getByRole('article', { name: baseCard.title });
  const pointer = { button: 0, clientY: SWIPE_Y, pointerId: 1, pointerType: 'touch' };

  expect(underlay).not.toHaveTextContent('Dismiss');
  expect(underlay).toHaveTextContent('Read later');

  await fireEvent.pointerDown(article, { ...pointer, clientX: SWIPE_START_X });
  await fireEvent.pointerMove(article, { ...pointer, clientX: SWIPE_END_X });
  await fireEvent.pointerUp(article, { ...pointer, clientX: SWIPE_END_X });

  expect(article.style.transform).toBe('translateX(0px)');
  expect(ontoggleReadLater).not.toHaveBeenCalled();

  await fireEvent.pointerDown(article, { ...pointer, clientX: SWIPE_END_X });
  await fireEvent.pointerMove(article, { ...pointer, clientX: SWIPE_START_X });
  await fireEvent.pointerUp(article, { ...pointer, clientX: SWIPE_START_X });

  expect(ontoggleReadLater).toHaveBeenCalledOnce();
});
