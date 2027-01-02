<script lang="ts">
  // oxlint-disable eslint/max-statements -- Input listener setup pairs each listener with its cleanup.
  import type { Snippet } from 'svelte';
  import Icon from '../ui/icon.svelte';
  import Spinner from '../ui/spinner.svelte';
  import { i18n } from '../../i18n';
  import { cn } from '../../utils/cn';
  import {
    findTouch,
    isHorizontalDrag,
    NO_INPUT_ID,
    PULL_HOLD_PX,
    PULL_INDICATOR_HEIGHT_PX,
    PULL_SLOP_PX,
    PULL_THRESHOLD_PX,
    pullDistanceFor,
  } from './pull-to-refresh-mechanics';

  type PullPhase = 'holding' | 'idle' | 'pulling' | 'refreshing';

  interface Props {
    children: Snippet;
    enabled?: boolean;
    onrefresh?: (() => void) | undefined;
    refreshing?: boolean;
    scrollTop?: number;
  }

  let { children, enabled = false, onrefresh, refreshing = false, scrollTop = 0 }: Props = $props();
  let root = $state<HTMLDivElement>();
  let pullOffset = $state(0);
  let pullPhase = $state<PullPhase>('idle');
  let pullInput: 'none' | 'pen' | 'touch' = 'none';
  let pullInputId = NO_INPUT_ID;
  let pullIgnored = false;
  let pullStartX = 0;
  let pullStartY = 0;
  const pullArmed = $derived(pullOffset >= PULL_THRESHOLD_PX);
  const pullRefreshing = $derived(pullPhase === 'holding' || pullPhase === 'refreshing');
  const pullIndicatorOpacity = $derived(Math.min(1, pullOffset / PULL_HOLD_PX));
  const pullIndicatorTranslate = $derived(pullOffset - PULL_INDICATOR_HEIGHT_PX);

  const pullContentClass = $derived(
    pullPhase === 'pulling'
      ? 'transition-none'
      : 'transition-[translate] duration-(--motion-duration-standard) ease-out motion-reduce:transition-none',
  );

  const resetInput = (): void => {
    pullInput = 'none';
    pullInputId = NO_INPUT_ID;
    pullIgnored = false;
  };

  const beginInput = (
    input: 'pen' | 'touch',
    start: Readonly<{ readonly clientX: number; readonly clientY: number; readonly id: number }>,
  ): void => {
    pullInput = input;
    pullInputId = start.id;
    pullStartX = start.clientX;
    pullStartY = start.clientY;
  };

  const advancePullPhase = (dx: number, dy: number): boolean => {
    if (pullPhase === 'pulling') {
      return true;
    }

    if (scrollTop > 0 || dy <= PULL_SLOP_PX) {
      return false;
    }

    if (isHorizontalDrag(dx, dy)) {
      pullIgnored = Math.abs(dx) > PULL_SLOP_PX;
      return false;
    }

    pullPhase = 'pulling';
    return true;
  };

  const beginTouchTracking = (event: TouchEvent): boolean => {
    if (event.touches.length !== 1) {
      return false;
    }

    const touch = event.touches.item(0);

    if (touch === null) {
      return false;
    }

    beginInput('touch', {
      clientX: touch.clientX,
      clientY: touch.clientY,
      id: touch.identifier,
    });

    return true;
  };

  const cancelPull = (): void => {
    resetInput();

    if (pullPhase === 'pulling') {
      pullPhase = 'idle';
      pullOffset = 0;
    }
  };

  const handleTouchStart = (event: TouchEvent): void => {
    if (pullInput === 'pen') {
      event.preventDefault();
      return;
    }

    if (!beginTouchTracking(event)) {
      cancelPull();
      pullIgnored = true;
      return;
    }

    pullIgnored = scrollTop > 0 || pullPhase !== 'idle';
  };

  const touchDelta = (
    event: TouchEvent,
  ): { readonly dx: number; readonly dy: number } | undefined => {
    if (pullInput !== 'touch' || pullIgnored || pullInputId === NO_INPUT_ID) {
      return undefined;
    }

    const touch = findTouch(event.touches, pullInputId);

    if (touch === undefined) {
      return undefined;
    }

    return {
      dx: touch.clientX - pullStartX,
      dy: touch.clientY - pullStartY,
    };
  };

  const handleTouchMove = (event: TouchEvent): void => {
    if (pullInput === 'pen') {
      event.preventDefault();
      return;
    }

    const delta = touchDelta(event);

    if (delta === undefined || !advancePullPhase(delta.dx, delta.dy)) {
      return;
    }

    if (event.cancelable) {
      event.preventDefault();
    }

    pullOffset = pullDistanceFor(delta.dy);
  };

  const finishPull = (finalOffset: number): void => {
    if (finalOffset >= PULL_THRESHOLD_PX) {
      pullPhase = 'holding';
      pullOffset = PULL_HOLD_PX;
      onrefresh?.();
      return;
    }

    pullPhase = 'idle';
    pullOffset = 0;
  };

  const finishInput = (): void => {
    const wasPulling = pullPhase === 'pulling';
    const finalOffset = pullOffset;

    resetInput();

    if (wasPulling) {
      finishPull(finalOffset);
    }
  };

  const handleTouchCancel = (): void => {
    if (pullInput === 'touch') {
      cancelPull();
    }
  };

  const handleTouchEnd = (event: TouchEvent): void => {
    if (
      pullInput !== 'touch' ||
      pullInputId === NO_INPUT_ID ||
      findTouch(event.changedTouches, pullInputId) === undefined
    ) {
      return;
    }

    finishInput();
  };

  const canStartPenPull = (event: PointerEvent): boolean =>
    event.pointerType === 'pen' &&
    event.button === 0 &&
    pullInput === 'none' &&
    scrollTop === 0 &&
    pullPhase === 'idle';

  const handlePointerDown = (event: PointerEvent): void => {
    if (!canStartPenPull(event)) {
      return;
    }

    beginInput('pen', {
      clientX: event.clientX,
      clientY: event.clientY,
      id: event.pointerId,
    });

    pullIgnored = false;
  };

  const handlePointerMove = (event: PointerEvent): void => {
    if (pullInput !== 'pen' || pullInputId !== event.pointerId || pullIgnored) {
      return;
    }

    const dx = event.clientX - pullStartX;
    const dy = event.clientY - pullStartY;

    if (!advancePullPhase(dx, dy)) {
      return;
    }

    if (event.cancelable) {
      event.preventDefault();
    }

    pullOffset = pullDistanceFor(dy);
  };

  const handlePointerUp = (event: PointerEvent): void => {
    if (pullInput !== 'pen' || pullInputId !== event.pointerId) {
      return;
    }

    finishInput();
  };

  const handlePointerCancel = (event: PointerEvent): void => {
    if (pullInput !== 'pen' || pullInputId !== event.pointerId) {
      return;
    }

    cancelPull();
  };

  $effect(() => {
    if (pullPhase === 'holding' && refreshing) {
      pullPhase = 'refreshing';
    }

    if (pullPhase === 'refreshing' && !refreshing) {
      pullPhase = 'idle';
      pullOffset = 0;
    }
  });

  $effect(() => {
    const node = root;

    if (node === undefined || !enabled || onrefresh === undefined || refreshing) {
      return;
    }

    node.addEventListener('touchstart', handleTouchStart, { passive: false });
    node.addEventListener('touchmove', handleTouchMove, { passive: false });
    node.addEventListener('touchend', handleTouchEnd, { passive: true });
    node.addEventListener('touchcancel', handleTouchCancel, { passive: true });
    node.addEventListener('pointerdown', handlePointerDown);
    node.addEventListener('pointermove', handlePointerMove, { passive: false });
    node.addEventListener('pointerup', handlePointerUp, { passive: true });
    node.addEventListener('pointercancel', handlePointerCancel, { passive: true });

    return () => {
      node.removeEventListener('touchstart', handleTouchStart);
      node.removeEventListener('touchmove', handleTouchMove);
      node.removeEventListener('touchend', handleTouchEnd);
      node.removeEventListener('touchcancel', handleTouchCancel);
      node.removeEventListener('pointerdown', handlePointerDown);
      node.removeEventListener('pointermove', handlePointerMove);
      node.removeEventListener('pointerup', handlePointerUp);
      node.removeEventListener('pointercancel', handlePointerCancel);
    };
  });
</script>

<div class="relative flex min-h-0 flex-1 flex-col overflow-hidden" bind:this={root}>
  {#if pullPhase !== 'idle'}
    <div
      class="pointer-events-none absolute inset-x-0 top-0 z-0 flex h-12 items-center justify-center gap-1.5 font-ui text-meta font-semibold text-text-muted"
      style:translate={`0 ${pullIndicatorTranslate}px`}
      style:opacity={pullIndicatorOpacity}
      aria-hidden="true"
    >
      {#if pullRefreshing}
        <Spinner />
        {$i18n.t('cardList.refresh.loading')}
      {:else}
        <Icon
          name="arrow-down"
          size="small"
          class={cn(
            'transition-transform duration-(--motion-duration-micro) motion-reduce:transition-none',
            pullArmed ? 'rotate-180' : '',
          )}
        />
        {$i18n.t(pullArmed ? 'cardList.pull.release' : 'cardList.pull.pull')}
      {/if}
    </div>
  {/if}
  <div
    class={cn(['flex min-h-0 flex-1 flex-col', pullContentClass])}
    style:translate={`0 ${pullOffset}px`}
  >
    {@render children()}
  </div>
</div>
