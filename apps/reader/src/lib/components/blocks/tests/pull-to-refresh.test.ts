// oxlint-disable typescript/prefer-readonly-parameter-types -- DOM events and elements are mutable platform objects in gesture tests.
// oxlint-disable eslint/max-statements -- Gesture tests dispatch touch sequences and assert several states.
// oxlint-disable eslint/max-lines -- Gesture tests cover touch, pen, cancellation, and visual labels.
// oxlint-disable eslint/max-lines-per-function -- Gesture tests exercise sequential pointer and touch states.
import { render, screen } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { expect, test, vi } from 'vitest';
import PullToRefresh from '../pull-to-refresh.svelte';

interface TestTouch {
  readonly clientX: number;
  readonly clientY: number;
  readonly identifier: number;
}

interface TestTouchList {
  readonly length: number;
  item: (index: number) => TestTouch;
}

interface TouchDispatch {
  readonly changedTouches?: readonly TestTouch[];
  readonly target: Element;
  readonly touches: readonly TestTouch[];
  readonly type: 'touchcancel' | 'touchend' | 'touchmove' | 'touchstart';
}

interface DragOptions {
  readonly fromX?: number;
  readonly fromY: number;
  readonly target: Element;
  readonly toX?: number;
  readonly toY: number;
}

const touchList = (items: readonly TestTouch[]): TestTouchList => {
  const list: Record<number, TestTouch> & TestTouchList = {
    item: (index) => {
      const item = items.at(index);

      if (item === undefined) {
        throw new Error(`Missing test touch at index ${index}.`);
      }

      return item;
    },
    length: items.length,
  };

  items.forEach((item, index) => {
    list[index] = item;
  });

  return list;
};

const START_X = 100;
const START_Y = 100;
const SMALL_PULL_Y = 130;
const BELOW_THRESHOLD_Y = 150;
const RELEASE_Y = 230;
const HORIZONTAL_PULL_Y = 120;
const HORIZONTAL_END_X = 260;
const SCROLLED_TOP = 200;
const LAST_ITEM = -1;

const dispatchTouch = (request: Readonly<TouchDispatch>): Event => {
  const { changedTouches = request.touches, target, touches, type } = request;
  const event = new Event(type, { bubbles: true, cancelable: true });

  Object.defineProperties(event, {
    changedTouches: { value: touchList(changedTouches) },
    touches: { value: touchList(touches) },
  });

  target.dispatchEvent(event);
  return event;
};

interface TestPointer {
  readonly button?: number;
  readonly clientX: number;
  readonly clientY: number;
  readonly pointerId: number;
  readonly pointerType: 'mouse' | 'pen';
}

type PointerEventType = 'pointercancel' | 'pointerdown' | 'pointermove' | 'pointerup';

const dispatchPointer = (
  type: PointerEventType,
  target: Element,
  pointer: Readonly<TestPointer>,
): Event => {
  const event = new Event(type, { bubbles: true, cancelable: true });

  Object.defineProperties(event, {
    button: { value: pointer.button ?? 0 },
    clientX: { value: pointer.clientX },
    clientY: { value: pointer.clientY },
    pointerId: { value: pointer.pointerId },
    pointerType: { value: pointer.pointerType },
  });

  target.dispatchEvent(event);
  return event;
};

const dragPen = (options: Readonly<DragOptions>): readonly Event[] => {
  const { fromX = START_X, fromY, target, toX = START_X, toY } = options;

  const start: TestPointer = {
    clientX: fromX,
    clientY: fromY,
    pointerId: 1,
    pointerType: 'pen',
  };

  const moved: TestPointer = {
    clientX: toX,
    clientY: toY,
    pointerId: 1,
    pointerType: 'pen',
  };

  return [
    dispatchPointer('pointerdown', target, start),
    dispatchPointer('pointermove', target, moved),
    dispatchPointer('pointerup', target, moved),
  ];
};

const drag = (options: Readonly<DragOptions>): readonly Event[] => {
  const { fromX = START_X, fromY, target, toX = START_X, toY } = options;
  const touch: TestTouch = { clientX: fromX, clientY: fromY, identifier: 1 };
  const moved: TestTouch = { clientX: toX, clientY: toY, identifier: 1 };

  return [
    dispatchTouch({ target, touches: [touch], type: 'touchstart' }),
    dispatchTouch({ target, touches: [moved], type: 'touchmove' }),
    dispatchTouch({
      changedTouches: [moved],
      target,
      touches: [],
      type: 'touchend',
    }),
  ];
};

const contentSnippet = createRawSnippet(() => ({
  render: () => '<div data-testid="pull-content">Feed content</div>',
}));

test('PullToRefresh refreshes after pulling past the threshold and waits for completion', async () => {
  const onrefresh = vi.fn();

  const { rerender } = render(PullToRefresh, {
    children: contentSnippet,
    enabled: true,
    onrefresh,
  });

  const content = screen.getByTestId('pull-content');
  const events = drag({ fromY: START_Y, target: content, toY: RELEASE_Y });

  expect(events[1]?.defaultPrevented).toBe(true);
  expect(onrefresh).toHaveBeenCalledOnce();

  await vi.waitFor(() => {
    expect(screen.getByText('Refreshing…')).toBeInTheDocument();
  });

  await rerender({ children: contentSnippet, enabled: true, onrefresh, refreshing: true });

  await vi.waitFor(() => {
    expect(screen.getByText('Refreshing…')).toBeInTheDocument();
  });

  await rerender({ children: contentSnippet, enabled: true, onrefresh, refreshing: false });

  await vi.waitFor(() => {
    expect(screen.queryByText('Refreshing…')).not.toBeInTheDocument();
  });
});

test('PullToRefresh cancels a pull below the threshold', () => {
  const onrefresh = vi.fn();

  render(PullToRefresh, {
    children: contentSnippet,
    enabled: true,
    onrefresh,
  });

  drag({ fromY: START_Y, target: screen.getByTestId('pull-content'), toY: BELOW_THRESHOLD_Y });

  expect(onrefresh).not.toHaveBeenCalled();
  expect(screen.queryByText('Refreshing…')).not.toBeInTheDocument();
});

test('PullToRefresh ignores horizontal drags and scrolled lists', () => {
  const onrefresh = vi.fn();

  render(PullToRefresh, {
    children: contentSnippet,
    enabled: true,
    onrefresh,
  });

  drag({
    fromY: START_Y,
    target: screen.getByTestId('pull-content'),
    toX: HORIZONTAL_END_X,
    toY: HORIZONTAL_PULL_Y,
  });

  expect(onrefresh).not.toHaveBeenCalled();

  render(PullToRefresh, {
    children: contentSnippet,
    enabled: true,
    onrefresh,
    scrollTop: SCROLLED_TOP,
  });

  const target = screen.getAllByTestId('pull-content').at(LAST_ITEM);

  if (target === undefined) {
    throw new Error('Expected pull content.');
  }

  drag({ fromY: START_Y, target, toY: RELEASE_Y });

  expect(onrefresh).not.toHaveBeenCalled();
});

test('PullToRefresh shows pull and release labels while dragging', async () => {
  const onrefresh = vi.fn();

  render(PullToRefresh, {
    children: contentSnippet,
    enabled: true,
    onrefresh,
  });

  const content = screen.getByTestId('pull-content');
  const start: TestTouch = { clientX: START_X, clientY: START_Y, identifier: 1 };
  const small: TestTouch = { clientX: START_X, clientY: SMALL_PULL_Y, identifier: 1 };
  const large: TestTouch = { clientX: START_X, clientY: RELEASE_Y, identifier: 1 };

  dispatchTouch({ target: content, touches: [start], type: 'touchstart' });
  dispatchTouch({ target: content, touches: [small], type: 'touchmove' });

  await vi.waitFor(() => {
    expect(screen.getByText('Pull to refresh')).toBeInTheDocument();
  });

  dispatchTouch({ target: content, touches: [large], type: 'touchmove' });

  await vi.waitFor(() => {
    expect(screen.getByText('Release to refresh')).toBeInTheDocument();
  });

  dispatchTouch({
    changedTouches: [large],
    target: content,
    touches: [],
    type: 'touchend',
  });

  expect(onrefresh).toHaveBeenCalledOnce();
});

test('PullToRefresh refreshes after a pen drag past the threshold', async () => {
  const onrefresh = vi.fn();

  const { rerender } = render(PullToRefresh, {
    children: contentSnippet,
    enabled: true,
    onrefresh,
  });

  const content = screen.getByTestId('pull-content');
  const events = dragPen({ fromY: START_Y, target: content, toY: RELEASE_Y });

  expect(events[1]?.defaultPrevented).toBe(true);
  expect(onrefresh).toHaveBeenCalledOnce();

  await vi.waitFor(() => {
    expect(screen.getByText('Refreshing…')).toBeInTheDocument();
  });

  await rerender({ children: contentSnippet, enabled: true, onrefresh, refreshing: true });
  await rerender({ children: contentSnippet, enabled: true, onrefresh, refreshing: false });

  await vi.waitFor(() => {
    expect(screen.queryByText('Refreshing…')).not.toBeInTheDocument();
  });
});

test('PullToRefresh ignores mouse and horizontal pen drags', () => {
  const onrefresh = vi.fn();

  render(PullToRefresh, {
    children: contentSnippet,
    enabled: true,
    onrefresh,
  });

  const content = screen.getByTestId('pull-content');

  const start: TestPointer = {
    clientX: START_X,
    clientY: START_Y,
    pointerId: 1,
    pointerType: 'mouse',
  };

  const end: TestPointer = { ...start, clientY: RELEASE_Y, pointerType: 'pen' };

  dispatchPointer('pointerdown', content, start);
  dispatchPointer('pointermove', content, end);
  dispatchPointer('pointerup', content, end);
  expect(onrefresh).not.toHaveBeenCalled();

  dragPen({
    fromY: START_Y,
    target: content,
    toX: HORIZONTAL_END_X,
    toY: HORIZONTAL_PULL_Y,
  });

  expect(onrefresh).not.toHaveBeenCalled();
});

test('PullToRefresh keeps a pen pull active with paired touch events', () => {
  const onrefresh = vi.fn();

  render(PullToRefresh, {
    children: contentSnippet,
    enabled: true,
    onrefresh,
  });

  const content = screen.getByTestId('pull-content');

  const start: TestPointer = {
    clientX: START_X,
    clientY: START_Y,
    pointerId: 1,
    pointerType: 'pen',
  };

  const moved: TestPointer = { ...start, clientY: RELEASE_Y };
  const startTouch: TestTouch = { clientX: START_X, clientY: START_Y, identifier: 1 };
  const movedTouch: TestTouch = { clientX: START_X, clientY: RELEASE_Y, identifier: 1 };

  dispatchPointer('pointerdown', content, start);

  const touchStart = dispatchTouch({
    target: content,
    touches: [startTouch],
    type: 'touchstart',
  });

  dispatchPointer('pointermove', content, moved);

  const touchMove = dispatchTouch({
    target: content,
    touches: [movedTouch],
    type: 'touchmove',
  });

  dispatchTouch({
    changedTouches: [movedTouch],
    target: content,
    touches: [],
    type: 'touchcancel',
  });

  dispatchPointer('pointerup', content, moved);

  dispatchTouch({
    changedTouches: [movedTouch],
    target: content,
    touches: [],
    type: 'touchend',
  });

  expect(touchStart.defaultPrevented).toBe(true);
  expect(touchMove.defaultPrevented).toBe(true);
  expect(onrefresh).toHaveBeenCalledOnce();
});

test('PullToRefresh cancels a pen pull', () => {
  const onrefresh = vi.fn();

  render(PullToRefresh, {
    children: contentSnippet,
    enabled: true,
    onrefresh,
  });

  const content = screen.getByTestId('pull-content');

  const penStart: TestPointer = {
    clientX: START_X,
    clientY: START_Y,
    pointerId: 2,
    pointerType: 'pen',
  };

  const penMoved: TestPointer = {
    ...penStart,
    clientY: RELEASE_Y,
  };

  dispatchPointer('pointerdown', content, penStart);
  dispatchPointer('pointermove', content, penMoved);
  dispatchPointer('pointercancel', content, penMoved);
  dispatchPointer('pointerup', content, penMoved);
  expect(onrefresh).not.toHaveBeenCalled();
});

test('PullToRefresh cancels an in-progress pull when another touch lands', async () => {
  const onrefresh = vi.fn();

  render(PullToRefresh, {
    children: contentSnippet,
    enabled: true,
    onrefresh,
  });

  const content = screen.getByTestId('pull-content');
  const start: TestTouch = { clientX: START_X, clientY: START_Y, identifier: 1 };
  const moved: TestTouch = { clientX: START_X, clientY: RELEASE_Y, identifier: 1 };
  const second: TestTouch = { clientX: START_X, clientY: START_Y, identifier: 2 };

  dispatchTouch({ target: content, touches: [start], type: 'touchstart' });
  dispatchTouch({ target: content, touches: [moved], type: 'touchmove' });

  await vi.waitFor(() => {
    expect(screen.getByText('Release to refresh')).toBeInTheDocument();
  });

  dispatchTouch({ target: content, touches: [moved, second], type: 'touchstart' });

  await vi.waitFor(() => {
    expect(screen.queryByText('Release to refresh')).not.toBeInTheDocument();
  });

  dispatchTouch({
    changedTouches: [moved, second],
    target: content,
    touches: [],
    type: 'touchend',
  });

  expect(onrefresh).not.toHaveBeenCalled();

  const tap: TestTouch = { clientX: START_X, clientY: START_Y, identifier: 3 };
  dispatchTouch({ target: content, touches: [tap], type: 'touchstart' });

  dispatchTouch({
    changedTouches: [tap],
    target: content,
    touches: [],
    type: 'touchend',
  });

  expect(onrefresh).not.toHaveBeenCalled();
});
