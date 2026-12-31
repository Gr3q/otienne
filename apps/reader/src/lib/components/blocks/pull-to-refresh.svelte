<script module lang="ts">
  const NO_TOUCH_ID = -1;
  const PULL_AXIS_RATIO = 1.5;
  const PULL_HOLD_PX = 56;
  const PULL_INDICATOR_HEIGHT_PX = 48;
  const PULL_MAX_PX = 112;
  const PULL_SLOP_PX = 8;
  const PULL_THRESHOLD_PX = 64;
</script>

<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from '../ui/icon.svelte';
  import { i18n } from '../../i18n';
  import { cn } from '../../utils/cn';

  type PullPhase = 'holding' | 'idle' | 'pulling' | 'refreshing';

  interface Props {
    children: Snippet;
    enabled?: boolean;
    onrefresh?: (() => void) | undefined;
    refreshing?: boolean;
    scrollTop?: number;
  }

  interface PullTouch {
    readonly clientX: number;
    readonly clientY: number;
    readonly identifier: number;
  }

  let { children, enabled = false, onrefresh, refreshing = false, scrollTop = 0 }: Props = $props();

  let root = $state<HTMLDivElement>();
  let pullOffset = $state(0);
  let pullPhase = $state<PullPhase>('idle');
  let pullTouchId = NO_TOUCH_ID;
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

  const findTouch = (touches: TouchList, identifier: number): PullTouch | undefined => {
    for (let index = 0; index < touches.length; index += 1) {
      const touch = touches.item(index);

      if (touch?.identifier === identifier) {
        return touch;
      }
    }

    return undefined;
  };

  const resetTouch = (): void => {
    pullTouchId = NO_TOUCH_ID;
    pullIgnored = false;
  };

  const isHorizontalDrag = (dx: number, dy: number): boolean =>
    Math.abs(dx) * PULL_AXIS_RATIO >= dy;

  const pullDistanceFor = (dy: number): number =>
    PULL_MAX_PX * (1 - Math.exp(-Math.max(0, dy - PULL_SLOP_PX) / PULL_MAX_PX));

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

    pullTouchId = touch.identifier;
    pullStartX = touch.clientX;
    pullStartY = touch.clientY;
    return true;
  };

  const handleTouchStart = (event: TouchEvent): void => {
    if (!beginTouchTracking(event)) {
      resetTouch();
      pullIgnored = true;
      return;
    }

    pullIgnored = scrollTop > 0 || pullPhase !== 'idle';
  };

  const touchDelta = (
    event: TouchEvent,
  ): { readonly dx: number; readonly dy: number } | undefined => {
    if (pullIgnored || pullTouchId === NO_TOUCH_ID) {
      return undefined;
    }

    const touch = findTouch(event.touches, pullTouchId);

    if (touch === undefined) {
      return undefined;
    }

    return {
      dx: touch.clientX - pullStartX,
      dy: touch.clientY - pullStartY,
    };
  };

  const handleTouchMove = (event: TouchEvent): void => {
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

  const handleTouchEnd = (event: TouchEvent): void => {
    if (pullTouchId === NO_TOUCH_ID || findTouch(event.changedTouches, pullTouchId) === undefined) {
      return;
    }

    const wasPulling = pullPhase === 'pulling';
    const finalOffset = pullOffset;
    resetTouch();

    if (wasPulling) {
      finishPull(finalOffset);
    }
  };

  const handleTouchCancel = (): void => {
    resetTouch();

    if (pullPhase === 'pulling') {
      pullPhase = 'idle';
      pullOffset = 0;
    }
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

    node.addEventListener('touchstart', handleTouchStart, { passive: true });
    node.addEventListener('touchmove', handleTouchMove, { passive: false });
    node.addEventListener('touchend', handleTouchEnd, { passive: true });
    node.addEventListener('touchcancel', handleTouchCancel, { passive: true });

    return () => {
      node.removeEventListener('touchstart', handleTouchStart);
      node.removeEventListener('touchmove', handleTouchMove);
      node.removeEventListener('touchend', handleTouchEnd);
      node.removeEventListener('touchcancel', handleTouchCancel);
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
        <span class="pull-spinner animate-spin motion-reduce:animate-none"></span>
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

<style>
  .pull-spinner {
    display: inline-block;
    flex: 0 0 auto;
    width: 14px;
    height: 14px;
    border: 2px solid currentColor;
    border-right-color: transparent;
    border-radius: 999px;
    opacity: 0.8;
  }
</style>
