// oxlint-disable typescript/prefer-readonly-parameter-types -- DOM elements are mutable platform objects in layout tests.
// oxlint-disable eslint/max-statements -- Layout tests configure measured scroll geometry and assert several scroll states.
// oxlint-disable eslint/max-lines -- Virtual list tests cover restoration, load-more, animation, and long-list navigation.
// oxlint-disable eslint/max-lines-per-function -- Scroll/navigation tests exercise several sequential scroll states.
import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import VirtualCardList from '../virtual-card-list.svelte';
import type { ArticleCardData } from '../types';

const VIEWPORT_HEIGHT = 800;
const CARD_HEIGHT = 160;
const CARD_COUNT = 100;
const RENDERED_LIMIT = 50;
const RESTORED_OFFSET = 4000;
const RESTORED_ANCHOR_INDEX = 40;
const RESTORED_ANCHOR = `card-${RESTORED_ANCHOR_INDEX}`;
const TALL_CARD_EXTRA = 32;
const MIXED_HEIGHT_VARIANTS = 3;
const TOP_ALIGNMENT_TOLERANCE = 2;
const RESTORE_CONTEXT_PX = 32;
const DEEP_SCROLL_TOP = 4000;
const BELOW_THRESHOLD_SCROLL_TOP = 2300;

const SCROLL_HEIGHT = CARD_COUNT * CARD_HEIGHT;

const originalClientHeight = Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'clientHeight');
const originalOffsetHeight = Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'offsetHeight');
const originalScrollHeight = Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'scrollHeight');
const originalScrollTo = Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'scrollTo');

type StubProperty = 'clientHeight' | 'offsetHeight' | 'scrollHeight' | 'scrollTo';

interface MeasuredCard {
  readonly end: number;
  readonly index: number;
  readonly start: number;
}

const mixedCardHeight = function mixedCardHeight(this: HTMLElement): number {
  const index = Number(this.dataset.index ?? '0');
  return CARD_HEIGHT + (index % MIXED_HEIGHT_VARIANTS) * TALL_CARD_EXTRA;
};

const translateY = (element: Readonly<HTMLElement> | null): number | undefined => {
  if (element === null) {
    return undefined;
  }

  const match = /^translateY\((?<value>-?\d+(?:\.\d+)?)px\)$/u.exec(element.style.transform);
  const value = match?.groups?.value;
  return value === undefined ? undefined : Number(value);
};

const firstVisibleCardIndex = (scroll: Readonly<HTMLElement>): number | undefined => {
  const visible: readonly MeasuredCard[] = [
    ...scroll.querySelectorAll<Readonly<HTMLElement>>('[data-index]'),
  ]
    .map((node): MeasuredCard => {
      const index = Number(node.dataset.index);
      const start = translateY(node) ?? Number.POSITIVE_INFINITY;
      return { end: start + node.offsetHeight, index, start };
    })
    .filter((item) => item.end > scroll.scrollTop + TOP_ALIGNMENT_TOLERANCE)
    .toSorted((left, right) => left.start - right.start);

  const [firstVisible] = visible;
  return firstVisible?.index;
};

const scrollToStub = function scrollToStub(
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
  publishedAt: '2020-01-02T12:00:00Z',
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
    props: { cards, initialScrollTop: RESTORED_OFFSET },
  });

  await vi.waitFor(() => {
    expect(screen.getAllByRole('article').length).toBeGreaterThan(0);
  });

  expect(screen.getAllByRole('article').length).toBeLessThan(RENDERED_LIMIT);
  expect(screen.queryByRole('button', { name: /Star article:/u })).toBeNull();
  expect(screen.getAllByRole('article')[0]).not.toHaveAttribute('tabindex');
  expect(screen.getByRole('region')).toHaveAttribute('tabindex', '0');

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
    },
  });

  await vi.waitFor(() => {
    expect(screen.getByText("Couldn't load more.")).toBeInTheDocument();
  });

  expect(onloadmore).not.toHaveBeenCalled();
  await user.click(screen.getByRole('button', { name: 'Try again' }));
  expect(onretryloadmore).toHaveBeenCalledOnce();
});

test('VirtualCardList restores the saved article below a fixed sliver of the previous card', async () => {
  Object.defineProperty(HTMLElement.prototype, 'offsetHeight', {
    configurable: true,
    get: mixedCardHeight,
  });

  const cards = Array.from({ length: CARD_COUNT }, (_value, index) => card(index));
  const onviewscroll = vi.fn();

  render(VirtualCardList, {
    props: { cards, initialAnchorArticleId: RESTORED_ANCHOR, onviewscroll },
  });

  await vi.waitFor(() => {
    const scroll = screen.getByTestId('virtual-card-scroll');

    const anchorStart = translateY(
      scroll.querySelector<Readonly<HTMLElement>>(`[data-index="${RESTORED_ANCHOR_INDEX}"]`),
    );

    expect(anchorStart).toBeDefined();
    expect(scroll.scrollTop).toBeGreaterThan(0);

    expect(
      Math.abs(scroll.scrollTop - Math.max(0, (anchorStart ?? 0) - RESTORE_CONTEXT_PX)),
    ).toBeLessThan(TOP_ALIGNMENT_TOLERANCE);

    const previous = scroll.querySelector<Readonly<HTMLElement>>(
      `[data-index="${RESTORED_ANCHOR_INDEX - 1}"]`,
    );

    const previousStart = translateY(previous);
    expect(previousStart).toBeDefined();
    expect(previousStart ?? Number.POSITIVE_INFINITY).toBeLessThan(scroll.scrollTop);
    expect((previousStart ?? 0) + (previous?.offsetHeight ?? 0)).toBeGreaterThan(scroll.scrollTop);
  });

  expect(firstVisibleCardIndex(screen.getByTestId('virtual-card-scroll'))).toBe(
    RESTORED_ANCHOR_INDEX - 1,
  );

  await vi.waitFor(() => {
    expect(onviewscroll).toHaveBeenLastCalledWith(expect.any(Number), RESTORED_ANCHOR);
  });
});

test('VirtualCardList reports the new top article when the list changes at the top', async () => {
  const onviewscroll = vi.fn();
  const cards = Array.from({ length: CARD_COUNT }, (_value, index) => card(index));

  const { rerender } = render(VirtualCardList, {
    props: { cards, onviewscroll },
  });

  await vi.waitFor(() => {
    expect(screen.getAllByRole('article').length).toBeGreaterThan(0);
  });

  const freshCard = { ...card(0), id: 'fresh', title: 'Fresh article' };

  await rerender({ cards: [freshCard, ...cards], onviewscroll });

  await vi.waitFor(() => {
    expect(onviewscroll).toHaveBeenLastCalledWith(0, 'fresh');
  });
});

test('VirtualCardList marks arriving cards and shifted cards for animation', async () => {
  const cards = Array.from({ length: CARD_COUNT }, (_value, index) => card(index));

  const { container, rerender } = render(VirtualCardList, {
    props: { cards },
  });

  await vi.waitFor(() => {
    expect(screen.getAllByRole('article').length).toBeGreaterThan(0);
  });

  const freshCard: ArticleCardData = { ...card(0), id: 'fresh', title: 'Fresh article' };

  await rerender({ cards: [freshCard, ...cards], newArticleIds: ['fresh'] });

  await vi.waitFor(() => {
    expect(container.querySelector('.card-entry')).toBeInTheDocument();
    expect(container.querySelector('.card-shift')).toBeInTheDocument();
  });

  expect(screen.getByRole('article', { name: 'Fresh article' })).toBeInTheDocument();
});

test('VirtualCardList crossfades when new cards fill a screen', async () => {
  const cards = Array.from({ length: CARD_COUNT }, (_value, index) => card(index));

  const { container, rerender } = render(VirtualCardList, {
    props: { cards },
  });

  await vi.waitFor(() => {
    expect(screen.getAllByRole('article').length).toBeGreaterThan(0);
  });

  const fresh = Array.from({ length: 5 }, (_value, index) => ({
    ...card(0),
    id: `fresh-${index}`,
    title: `Fresh article ${index}`,
  }));

  await rerender({
    cards: [...fresh, ...cards],
    newArticleIds: fresh.map((item) => item.id),
  });

  await vi.waitFor(() => {
    expect(container.querySelectorAll('.card-fade').length).toBeGreaterThan(0);
  });

  expect(container.querySelector('.card-entry')).toBeNull();
  expect(container.querySelector('.card-shift')).toBeNull();
});

test('VirtualCardList shows Back to top after scrolling deep and returns top on use', async () => {
  const cards = Array.from({ length: CARD_COUNT }, (_value, index) => card(index));
  const user = userEvent.setup();

  render(VirtualCardList, {
    props: { cards, label: 'Feed' },
  });

  await vi.waitFor(() => {
    expect(screen.getAllByRole('article').length).toBeGreaterThan(0);
  });

  const scroll = screen.getByRole('region', { name: 'Feed' });
  expect(screen.queryByRole('button', { name: 'Back to top' })).not.toBeInTheDocument();

  scroll.scrollTo({ top: BELOW_THRESHOLD_SCROLL_TOP });

  await vi.waitFor(() => {
    expect(scroll.scrollTop).toBe(BELOW_THRESHOLD_SCROLL_TOP);
  });

  expect(screen.queryByRole('button', { name: 'Back to top' })).not.toBeInTheDocument();

  scroll.scrollTo({ top: DEEP_SCROLL_TOP });

  await vi.waitFor(() => {
    expect(scroll.scrollTop).toBe(DEEP_SCROLL_TOP);
    expect(screen.getByRole('button', { name: 'Back to top' })).toBeInTheDocument();
  });

  const button = screen.getByRole('button', { name: 'Back to top' });
  button.focus();
  scroll.scrollTo({ top: 0 });

  await vi.waitFor(() => {
    expect(screen.queryByRole('button', { name: 'Back to top' })).not.toBeInTheDocument();
  });

  expect(scroll).toHaveFocus();

  scroll.scrollTo({ top: DEEP_SCROLL_TOP });

  await vi.waitFor(() => {
    expect(screen.getByRole('button', { name: 'Back to top' })).toBeInTheDocument();
  });

  await user.click(screen.getByRole('button', { name: 'Back to top' }));

  await vi.waitFor(() => {
    expect(scroll.scrollTop).toBe(0);
  });

  expect(scroll).toHaveFocus();

  await vi.waitFor(() => {
    expect(screen.queryByRole('button', { name: 'Back to top' })).not.toBeInTheDocument();
  });
});
