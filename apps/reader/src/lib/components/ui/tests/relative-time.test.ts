import { act, render, screen } from '@testing-library/svelte';
import { afterEach, expect, test, vi } from 'vitest';
import RelativeTime from '../relative-time.svelte';

const NOW = Date.parse('2026-12-31T12:00:00Z');
const MINUTE_MS = 60_000;
const PUBLISHED_OFFSET_MS = 1000;
const CATCH_UP_MINUTES = 2;
const FOCUS_CATCH_UP_MINUTES = 4;
const PUBLISHED_AT = new Date(NOW - MINUTE_MS - PUBLISHED_OFFSET_MS).toISOString();

const controlVisibility = (initial: DocumentVisibilityState) => {
  let visibility = initial;

  vi.spyOn(document, 'visibilityState', 'get').mockImplementation(() => visibility);

  return (next: DocumentVisibilityState): void => {
    visibility = next;
    document.dispatchEvent(new Event('visibilitychange'));
  };
};

afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

test('RelativeTime updates at each minute boundary', async () => {
  vi.useFakeTimers();
  vi.setSystemTime(NOW);
  render(RelativeTime, { publishedAt: PUBLISHED_AT });

  expect(screen.getByText('1 minute ago')).toBeInTheDocument();

  await act(() => {
    vi.advanceTimersByTime(MINUTE_MS);
  });

  expect(screen.getByText('2 minutes ago')).toBeInTheDocument();
});

test('RelativeTime exposes the exact timestamp to assistive tech and hover', () => {
  vi.useFakeTimers();
  vi.setSystemTime(NOW);

  const expected = new Intl.DateTimeFormat(undefined, {
    dateStyle: 'long',
    timeStyle: 'short',
  }).format(new Date(PUBLISHED_AT));

  render(RelativeTime, { publishedAt: PUBLISHED_AT });

  const time = screen.getByText('1 minute ago');

  expect(time).toHaveAttribute('datetime', PUBLISHED_AT);
  expect(time).toHaveAttribute('title', expected);
  expect(time).toHaveAccessibleName(expected);
});

test('RelativeTime catches up when the app becomes visible', async () => {
  vi.useFakeTimers();
  vi.setSystemTime(NOW);
  const setVisibility = controlVisibility('visible');
  render(RelativeTime, { publishedAt: PUBLISHED_AT });

  setVisibility('hidden');
  vi.setSystemTime(NOW + CATCH_UP_MINUTES * MINUTE_MS);

  await act(() => {
    setVisibility('visible');
  });

  expect(screen.getByText('3 minutes ago')).toBeInTheDocument();
});

test('RelativeTime catches up when the window regains focus', async () => {
  vi.useFakeTimers();
  vi.setSystemTime(NOW);
  render(RelativeTime, { publishedAt: PUBLISHED_AT });

  vi.setSystemTime(NOW + FOCUS_CATCH_UP_MINUTES * MINUTE_MS);

  await act(() => {
    globalThis.dispatchEvent(new Event('focus'));
  });

  expect(screen.getByText('5 minutes ago')).toBeInTheDocument();
});
