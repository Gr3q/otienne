// oxlint-disable eslint/max-lines -- Card list tests cover contexts, states, actions, and animation classes.
import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { afterEach, expect, test, vi } from 'vitest';
import CardListContent from '../card-list-content.svelte';
import type { ArticleCardData } from '../types';

const LAST_ITEM = -1;
const FALLBACK_LIST_HEIGHT = 600;
const FALLBACK_SCREENFUL_NEW_CARDS = 4;
const originalClientHeight = Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'clientHeight');

afterEach(() => {
  if (originalClientHeight === undefined) {
    Reflect.deleteProperty(HTMLElement.prototype, 'clientHeight');
  } else {
    Object.defineProperty(HTMLElement.prototype, 'clientHeight', originalClientHeight);
  }
});

const CROSSFADE_CARD_COUNT = 6;
const SCREENFUL_NEW_CARDS = 5;

const baseCard: ArticleCardData = {
  id: 'article-1',
  publishedAt: '2020-01-02T12:00:00Z',
  readLater: false,
  readingState: 'unread',
  sourceName: 'Field Notes',
  starred: false,
  title: 'The quiet architecture of a reading room',
};

const progressCard: ArticleCardData = {
  ...baseCard,
  id: 'article-2',
  readingState: 'in-progress',
  title: 'Small sites, long memories',
};

const deferredCard: ArticleCardData = {
  ...baseCard,
  id: 'article-3',
  readLater: true,
  title: 'A webring for the long haul',
};

test('CardListContent forwards card actions with the card', async () => {
  const onopen = vi.fn();
  const user = userEvent.setup();

  render(CardListContent, {
    props: {
      cards: [baseCard],
      context: 'feed',
      onopen,
      showRead: false,
    },
  });

  await user.click(screen.getByRole('article', { name: baseCard.title }));

  expect(onopen).toHaveBeenCalledWith(baseCard);
});

test('CardListContent omits card actions when no handlers are provided', () => {
  render(CardListContent, {
    props: {
      cards: [baseCard],
      context: 'feed',
    },
  });

  const article = screen.getByRole('article', { name: baseCard.title });

  expect(article).not.toHaveAttribute('tabindex');
  expect(screen.queryAllByRole('button')).toHaveLength(0);
});

test('CardListContent forwards mark read and mark unread with the card', async () => {
  const onmarkRead = vi.fn();
  const onmarkUnread = vi.fn();
  const user = userEvent.setup();

  render(CardListContent, {
    props: {
      cards: [progressCard],
      context: 'feed',
      onmarkRead,
      onmarkUnread,
      showRead: false,
    },
  });

  await user.click(screen.getByRole('button', { name: 'More actions' }));
  await user.click(screen.getByRole('menuitem', { name: `Mark as read: ${progressCard.title}` }));
  await user.click(screen.getByRole('button', { name: 'More actions' }));
  await user.click(screen.getByRole('menuitem', { name: `Mark as unread: ${progressCard.title}` }));

  expect(onmarkRead).toHaveBeenCalledWith(progressCard);
  expect(onmarkUnread).toHaveBeenCalledWith(progressCard);
});

test('CardListContent Later separates read-later and in-progress articles', () => {
  render(CardListContent, {
    props: {
      cards: [deferredCard, progressCard],
      context: 'later',
      showRead: true,
    },
  });

  expect(screen.getByRole('heading', { name: 'Read later' })).toBeInTheDocument();
  expect(screen.getByRole('heading', { name: 'In progress' })).toBeInTheDocument();
  expect(screen.getByRole('article', { name: deferredCard.title })).toBeInTheDocument();
  expect(screen.getByRole('article', { name: progressCard.title })).toBeInTheDocument();
});

test('CardListContent Dismissed renders Restore and forwards restore', async () => {
  const onrestore = vi.fn();

  render(CardListContent, {
    props: {
      cards: [baseCard],
      context: 'dismissed',
      onrestore,
    },
  });

  const restore = screen.getByRole('button', {
    name: `Restore article: ${baseCard.title}`,
  });

  await userEvent.setup().click(restore);
  expect(onrestore).toHaveBeenCalledWith(baseCard);
});

test('CardListContent loading state exposes busy skeleton without cards', () => {
  const { container } = render(CardListContent, {
    props: {
      context: 'feed',
      status: 'loading',
    },
  });

  expect(container.querySelector('[aria-busy="true"]')).toBeInTheDocument();
  expect(container.querySelector('[aria-busy="true"] .skeleton-pulse')).toBeInTheDocument();
  expect(screen.queryByRole('article')).not.toBeInTheDocument();
});

test('CardListContent Feed empty states follow Show read and report actions', async () => {
  const onemptyaction = vi.fn();
  const user = userEvent.setup();

  render(CardListContent, {
    props: {
      context: 'feed',
      onemptyaction,
      showRead: false,
    },
  });

  expect(screen.getByRole('heading', { name: "You're all caught up" })).toBeInTheDocument();

  expect(
    screen.getByText("Nothing new right now. Take a break, or look back at what you've read."),
  ).toBeInTheDocument();

  const emptyShowRead = screen.getAllByRole('button', { name: 'Show read' }).at(LAST_ITEM);

  if (emptyShowRead === undefined) {
    throw new Error('Expected an empty-state Show read action.');
  }

  await user.click(emptyShowRead);
  expect(onemptyaction).toHaveBeenCalledWith('show-read');
});

test('CardListContent explicit empty states render context copy and ordered actions', async () => {
  const onemptyaction = vi.fn();

  render(CardListContent, {
    props: {
      context: 'feed',
      emptyKind: 'feed-no-sources',
      onemptyaction,
    },
  });

  expect(screen.getByRole('heading', { name: 'No sources yet' })).toBeInTheDocument();

  expect(
    screen.getByText('Feeds available to your account will appear here after you refresh.'),
  ).toBeInTheDocument();

  expect(screen.getByRole('button', { name: 'Refresh' })).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Feed controls' })).toBeInTheDocument();
  await userEvent.setup().click(screen.getByRole('button', { name: 'Refresh' }));
  expect(onemptyaction).toHaveBeenCalledWith('refresh');
});

test('CardListContent source empty state uses the source name and hides Show read when on', () => {
  render(CardListContent, {
    props: {
      context: 'source',
      showRead: true,
      title: 'Field Notes',
    },
  });

  expect(screen.getByRole('heading', { level: 2, name: 'Field Notes' })).toBeInTheDocument();
  expect(screen.getByText('No articles from this source right now.')).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Show read' })).not.toBeInTheDocument();
  expect(screen.getAllByRole('button', { name: 'Back' })).toHaveLength(1);
});

test('CardListContent error state retries without cached cards', async () => {
  const onretry = vi.fn();

  const { container } = render(CardListContent, {
    props: {
      context: 'feed',
      onretry,
      status: 'error',
    },
  });

  expect(screen.getByRole('heading', { name: "Couldn't load your feed." })).toBeInTheDocument();

  expect(container.querySelector('[aria-live="polite"]')).toHaveTextContent(
    "Couldn't load your feed. Check your connection and try again.",
  );

  await userEvent.setup().click(screen.getByRole('button', { name: 'Try again' }));
  expect(onretry).toHaveBeenCalledOnce();
});

test('CardListContent refresh-error banner offers retry with cached cards', async () => {
  const onretry = vi.fn();

  render(CardListContent, {
    props: {
      banner: { onretry, variant: 'refresh-error' },
      cards: [baseCard],
      context: 'feed',
    },
  });

  expect(screen.getByRole('status')).toHaveTextContent("Couldn't refresh. Showing saved articles.");
  await userEvent.setup().click(screen.getByRole('button', { name: 'Try again' }));
  expect(onretry).toHaveBeenCalledOnce();
});

test('CardListContent new-articles pill and snackbar wire actions', async () => {
  const onaction = vi.fn();
  const onshownewarticles = vi.fn();
  const user = userEvent.setup();

  render(CardListContent, {
    props: {
      cards: [baseCard],
      context: 'feed',
      onshownewarticles,
      showNewArticles: true,
      snackbar: { actionLabel: 'Undo', message: 'Dismissed', onaction },
    },
  });

  await user.click(screen.getByRole('button', { name: 'New articles' }));
  await user.click(screen.getByRole('button', { name: 'Undo' }));

  expect(onshownewarticles).toHaveBeenCalledOnce();
  expect(onaction).toHaveBeenCalledOnce();
});

test('CardListContent announces new articles in the polite live region', () => {
  const { container } = render(CardListContent, {
    props: {
      cards: [baseCard],
      context: 'feed',
      showNewArticles: true,
    },
  });

  expect(container.querySelector('[aria-live="polite"]')).toHaveTextContent('New articles');
});

test('CardListContent announces load-more errors in the polite live region', () => {
  const { container } = render(CardListContent, {
    props: {
      cards: [baseCard],
      context: 'feed',
      loadMoreError: true,
    },
  });

  expect(container.querySelector('[aria-live="polite"]')).toHaveTextContent("Couldn't load more.");
});

test('CardListContent announces refreshing in the polite live region', () => {
  const { container } = render(CardListContent, {
    props: {
      cards: [baseCard],
      context: 'feed',
      refreshing: true,
    },
  });

  expect(container.querySelector('[aria-live="polite"]')).toHaveTextContent('Refreshing…');
});

test('CardListContent marks arriving cards for entry animation', () => {
  const { container } = render(CardListContent, {
    props: {
      cards: [baseCard],
      context: 'feed',
      newArticleIds: [baseCard.id],
    },
  });

  expect(container.querySelector('.card-entry')).toBeInTheDocument();
});

test('CardListContent crossfades when new cards fill a screen', () => {
  const cards = Array.from({ length: CROSSFADE_CARD_COUNT }, (_value, index) => ({
    ...baseCard,
    id: `article-${index}`,
    title: `Article ${index}`,
  }));

  const newArticleIds = cards
    .slice(0, SCREENFUL_NEW_CARDS)
    .map((card: Readonly<ArticleCardData>) => card.id);

  const { container } = render(CardListContent, {
    props: {
      cards,
      context: 'feed',
      newArticleIds,
    },
  });

  expect(container.querySelectorAll('.card-fade')).toHaveLength(cards.length);
  expect(container.querySelector('.card-entry')).toBeNull();
});

test('CardListContent fallback arrival threshold uses the list height, not window height', () => {
  Object.defineProperty(HTMLElement.prototype, 'clientHeight', {
    configurable: true,
    get: () => FALLBACK_LIST_HEIGHT,
  });

  const cards = Array.from({ length: FALLBACK_SCREENFUL_NEW_CARDS }, (_value, index) => ({
    ...baseCard,
    id: `fallback-${index}`,
    title: `Fallback article ${index}`,
  }));

  const { container } = render(CardListContent, {
    props: {
      cards,
      context: 'feed',
      newArticleIds: cards.map((card: Readonly<ArticleCardData>) => card.id),
    },
  });

  expect(container.querySelectorAll('.card-fade')).toHaveLength(FALLBACK_SCREENFUL_NEW_CARDS);
  expect(container.querySelector('.card-entry')).toBeNull();
});
