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
const RESTORED_ANCHOR = 'card-40';

const SCROLL_HEIGHT = CARD_COUNT * CARD_HEIGHT;

const originalClientHeight = Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'clientHeight');
const originalOffsetHeight = Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'offsetHeight');
const originalScrollHeight = Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'scrollHeight');
const originalScrollTo = Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'scrollTo');

type StubProperty = 'clientHeight' | 'offsetHeight' | 'scrollHeight' | 'scrollTo';

const scrollToStub = function scrollToStub(
  // oxlint-disable-next-line typescript/prefer-readonly-parameter-types -- The stub mirrors the mutable DOM scroll method.
  this: HTMLElement,
  options?: Readonly<ScrollToOptions> | number,
  verticalCoordinate?: number,
): void {
  const { top } = typeof options === 'number' ? { top: verticalCoordinate } : (options ?? {});

  if (top !== undefined) {
    this.scrollTop = top;
    this.dispatchEvent(new Event('scroll'));
  }
};

const setPrototypeGetter = (property: StubProperty, read: () => number): void => {
  Object.defineProperty(HTMLElement.prototype, property, { configurable: true, get: read });
};

const restorePrototypeProperty = (
  property: StubProperty,
  descriptor: Readonly<PropertyDescriptor> | undefined,
): void => {
  if (descriptor === undefined) {
    Reflect.deleteProperty(HTMLElement.prototype, property);
  } else {
    Object.defineProperty(HTMLElement.prototype, property, descriptor);
  }
};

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
  setPrototypeGetter('clientHeight', () => VIEWPORT_HEIGHT);
  setPrototypeGetter('offsetHeight', () => CARD_HEIGHT);
  setPrototypeGetter('scrollHeight', () => SCROLL_HEIGHT);
  HTMLElement.prototype.scrollTo = scrollToStub;
});

afterEach(() => {
  vi.unstubAllGlobals();
  restorePrototypeProperty('clientHeight', originalClientHeight);
  restorePrototypeProperty('offsetHeight', originalOffsetHeight);
  restorePrototypeProperty('scrollHeight', originalScrollHeight);
  restorePrototypeProperty('scrollTo', originalScrollTo);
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
    const { scrollTop } = screen.getByTestId('virtual-card-scroll');
    expect(Math.abs(scrollTop - RESTORED_OFFSET)).toBeLessThan(CARD_HEIGHT);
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

test('VirtualCardList restores the saved article as the top card', async () => {
  const cards = Array.from({ length: CARD_COUNT }, (_value, index) => card(index));

  render(VirtualCardList, {
    props: { cards, initialAnchorArticleId: RESTORED_ANCHOR, readOnly: true },
  });

  await vi.waitFor(() => {
    expect(screen.getByTestId('virtual-card-scroll').scrollTop).toBeGreaterThan(0);
    expect(screen.getByRole('article', { name: 'Article 40' })).toBeInTheDocument();
  });
});
