import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import VirtualCardList from './virtual-card-list.svelte';
import type { ArticleCardData } from './types';

const VIEWPORT_HEIGHT = 800;
const CARD_HEIGHT = 160;
const CARD_COUNT = 100;
const RENDERED_LIMIT = 50;
const RESTORED_OFFSET = 4000;

const originalClientHeight = Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'clientHeight');
const originalOffsetHeight = Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'offsetHeight');

class ResizeObserverStub {
  observe(): void {}
  unobserve(): void {}
  disconnect(): void {}
}

const card = (index: number): ArticleCardData => ({
  id: `card-${index}`,
  publishedLabel: '1 hour ago',
  readLater: false,
  readingState: 'unread',
  sourceName: 'Field Notes',
  starred: false,
  title: `Article ${index}`,
});

beforeEach(() => {
  vi.stubGlobal('ResizeObserver', ResizeObserverStub);

  Object.defineProperty(HTMLElement.prototype, 'clientHeight', {
    configurable: true,
    get: () => VIEWPORT_HEIGHT,
  });

  Object.defineProperty(HTMLElement.prototype, 'offsetHeight', {
    configurable: true,
    get: () => CARD_HEIGHT,
  });
});

afterEach(() => {
  vi.unstubAllGlobals();

  if (originalClientHeight === undefined) {
    Reflect.deleteProperty(HTMLElement.prototype, 'clientHeight');
  } else {
    Object.defineProperty(HTMLElement.prototype, 'clientHeight', originalClientHeight);
  }

  if (originalOffsetHeight === undefined) {
    Reflect.deleteProperty(HTMLElement.prototype, 'offsetHeight');
  } else {
    Object.defineProperty(HTMLElement.prototype, 'offsetHeight', originalOffsetHeight);
  }
});

test('VirtualCardList windows a long list and renders fewer cards than the input', async () => {
  const cards = Array.from({ length: CARD_COUNT }, (_value, index) => card(index));

  render(VirtualCardList, {
    props: { cards, initialScrollTop: RESTORED_OFFSET, readOnly: true },
  });

  await vi.waitFor(() => {
    expect(screen.getAllByRole('article').length).toBeGreaterThan(0);
  });

  expect(screen.getAllByRole('article').length).toBeLessThan(RENDERED_LIMIT);

  await vi.waitFor(() => {
    expect(screen.getByTestId('virtual-card-scroll').scrollTop).toBe(RESTORED_OFFSET);
  });
});

test('VirtualCardList pauses load-more on error and exposes the retry row', async () => {
  const onloadmore = vi.fn();
  const onretryloadmore = vi.fn();
  const user = userEvent.setup();

  render(VirtualCardList, {
    props: {
      cards: [card(0)],
      hasMore: true,
      loadMoreError: true,
      onloadmore,
      onretryloadmore,
      readOnly: true,
    },
  });

  await vi.waitFor(() => {
    expect(screen.getByText("Couldn't load more.")).toBeInTheDocument();
  });

  expect(onloadmore).not.toHaveBeenCalled();
  await user.click(screen.getByRole('button', { name: 'Try again' }));
  expect(onretryloadmore).toHaveBeenCalledOnce();
});
