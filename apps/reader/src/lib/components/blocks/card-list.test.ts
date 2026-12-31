import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import CardList from './card-list.svelte';
import type { ArticleCardData } from './types';

const LAST_ITEM = -1;

const baseCard: ArticleCardData = {
  id: 'article-1',
  publishedLabel: '2h ago',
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

test('CardList renders the shell and forwards card actions with the card', async () => {
  const onopen = vi.fn();
  const user = userEvent.setup();

  render(CardList, {
    props: {
      activeTab: 'feed',
      cards: [baseCard],
      context: 'feed',
      onopen,
      showRead: false,
    },
  });

  expect(screen.getByRole('heading', { name: 'Feed' })).toBeInTheDocument();
  expect(screen.getByRole('navigation', { name: 'Primary' })).toBeInTheDocument();
  await user.click(screen.getByRole('article', { name: baseCard.title }));

  expect(onopen).toHaveBeenCalledWith(baseCard);
});

test('CardList forwards mark read and mark unread with the card', async () => {
  const onmarkRead = vi.fn();
  const onmarkUnread = vi.fn();
  const user = userEvent.setup();

  render(CardList, {
    props: {
      activeTab: 'feed',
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

test('CardList Later separates read-later and in-progress articles', () => {
  render(CardList, {
    props: {
      activeTab: 'later',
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

test('CardList Dismissed renders Restore and forwards restore', async () => {
  const onrestore = vi.fn();

  render(CardList, {
    props: {
      activeTab: 'feed',
      cards: [baseCard],
      context: 'dismissed',
      onback: vi.fn(),
      onrestore,
    },
  });

  const restore = screen.getByRole('button', {
    name: `Restore article: ${baseCard.title}`,
  });

  expect(screen.getByRole('heading', { name: 'Dismissed' })).toBeInTheDocument();
  await userEvent.setup().click(restore);
  expect(onrestore).toHaveBeenCalledWith(baseCard);
});

test('CardList loading state exposes busy skeleton without cards', () => {
  const { container } = render(CardList, {
    props: {
      activeTab: 'feed',
      context: 'feed',
      status: 'loading',
    },
  });

  expect(container.querySelector('[aria-busy="true"]')).toBeInTheDocument();
  expect(container.querySelector('[aria-busy="true"] .skeleton-pulse')).toBeInTheDocument();
  expect(screen.queryByRole('article')).not.toBeInTheDocument();
});

test('CardList Feed empty states follow Show read and report actions', async () => {
  const onemptyaction = vi.fn();
  const user = userEvent.setup();

  render(CardList, {
    props: {
      activeTab: 'feed',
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

test('CardList explicit empty states render context copy and ordered actions', async () => {
  const onemptyaction = vi.fn();

  render(CardList, {
    props: {
      activeTab: 'feed',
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

test('CardList source empty state uses the source name and hides Show read when on', () => {
  render(CardList, {
    props: {
      activeTab: 'feed',
      context: 'source',
      onback: vi.fn(),
      showRead: true,
      title: 'Field Notes',
    },
  });

  expect(screen.getByRole('heading', { level: 2, name: 'Field Notes' })).toBeInTheDocument();
  expect(screen.getByText('No articles from this source right now.')).toBeInTheDocument();
  expect(screen.getAllByRole('button', { name: 'Show read' })).toHaveLength(1);
  expect(screen.getAllByRole('button', { name: 'Back' }).length).toBeGreaterThan(1);
});

test('CardList error state retries without cached cards', async () => {
  const onretry = vi.fn();

  const { container } = render(CardList, {
    props: {
      activeTab: 'feed',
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

test('CardList refresh-error banner offers retry with cached cards', async () => {
  const onretry = vi.fn();

  render(CardList, {
    props: {
      activeTab: 'feed',
      banner: { onretry, variant: 'refresh-error' },
      cards: [baseCard],
      context: 'feed',
    },
  });

  expect(screen.getByRole('status')).toHaveTextContent("Couldn't refresh. Showing saved articles.");
  await userEvent.setup().click(screen.getByRole('button', { name: 'Try again' }));
  expect(onretry).toHaveBeenCalledOnce();
});

test('CardList new-articles pill and snackbar wire actions', async () => {
  const onaction = vi.fn();
  const onshownewarticles = vi.fn();
  const user = userEvent.setup();

  render(CardList, {
    props: {
      activeTab: 'feed',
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

test('CardList announces new articles in the polite live region', () => {
  const { container } = render(CardList, {
    props: {
      activeTab: 'feed',
      cards: [baseCard],
      context: 'feed',
      showNewArticles: true,
    },
  });

  expect(container.querySelector('[aria-live="polite"]')).toHaveTextContent('New articles');
});

test('CardList announces load-more errors in the polite live region', () => {
  const { container } = render(CardList, {
    props: {
      activeTab: 'feed',
      cards: [baseCard],
      context: 'feed',
      loadMoreError: true,
    },
  });

  expect(container.querySelector('[aria-live="polite"]')).toHaveTextContent("Couldn't load more.");
});
