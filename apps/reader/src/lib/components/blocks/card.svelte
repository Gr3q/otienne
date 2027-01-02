<script module lang="ts">
  const SWIPE_AXIS_RATIO = 1.5;
  const SWIPE_COMMIT_PX = 72;
  const SWIPE_MAX_PX = 132;
  const SWIPE_SLOP_PX = 8;
  const NO_POINTER_ID = -1;
</script>

<script lang="ts">
  import type { HTMLAttributes } from 'svelte/elements';
  import ActionMenu from './action-menu.svelte';
  import { hasTextSelection, isInteractiveTarget } from './card-interactions';
  import SourceMark from './source-mark.svelte';
  import type { ActionMenuItem, ArticleCardData } from './types';
  import Icon from '../ui/icon.svelte';
  import RelativeTime from '../ui/relative-time.svelte';
  import IconButton from '../ui/icon-button.svelte';
  import type { IconName } from '../ui/icons';
  import { usePan } from 'svelte-gestures';
  import type { GestureCustomEvent } from 'svelte-gestures';
  import { clamp } from 'lodash-es';
  import { i18n } from '../../i18n';
  import { progressPercent } from './progress';
  import { cardMenuItems } from './card-menu';
  import { cn } from '../../utils/cn';

  interface Props extends Omit<
    HTMLAttributes<HTMLElement>,
    'children' | 'class' | 'onclick' | 'onkeydown'
  > {
    card: ArticleCardData;
    class?: string;
    onopen?: () => void;
    onsource?: () => void;
    ontoggleStar?: () => void;
    ontoggleReadLater?: () => void;
    onmarkRead?: () => void;
    onmarkUnread?: () => void;
    ondismiss?: () => void;
    onrestore?: () => void;
  }

  let {
    card,
    class: className,
    onopen,
    onsource,
    ontoggleStar,
    ontoggleReadLater,
    onmarkRead,
    onmarkUnread,
    ondismiss,
    onrestore,
    ...rest
  }: Props = $props();

  const titleId = $props.id();

  let dragX = $state(0);
  let swiping = $state(false);
  let pointerId = NO_POINTER_ID;
  let startX = 0;
  let startY = 0;
  let axis: 'horizontal' | 'idle' | 'vertical' = 'idle';
  let suppressClick = false;

  const showRestore = $derived(card.dismissed === true);

  const canOpen = $derived(onopen !== undefined);

  const canDismiss = $derived(showRestore ? onrestore !== undefined : ondismiss !== undefined);

  const canSwipeRight = $derived(ontoggleReadLater !== undefined);

  const canSwipe = $derived(canDismiss || canSwipeRight);

  const hasQuickActions = $derived(
    ontoggleReadLater !== undefined || (!showRestore && ondismiss !== undefined),
  );

  const swipeLeftLabel = $derived(
    showRestore ? $i18n.t('article.restore') : $i18n.t('article.dismiss'),
  );

  const swipeLeftIcon = $derived<IconName>(showRestore ? 'restore' : 'close');

  const swipeRightLabel = $derived(
    card.readLater ? $i18n.t('article.removeFromLater') : $i18n.t('article.readLater'),
  );

  const showProgressLine = $derived(
    card.readingState === 'in-progress' &&
      card.progressVisible !== false &&
      card.progress !== undefined &&
      card.progress > 0,
  );

  const progressWidth = $derived(`${progressPercent(card.progress)}%`);

  const hasReadingFooter = $derived(
    card.readingState === 'in-progress' ||
      (card.readingMeta !== undefined && card.readingMeta.length > 0),
  );

  const menuItems = $derived<ActionMenuItem[]>(
    cardMenuItems({
      labels: {
        dismiss: $i18n.t('article.dismiss'),
        dismissWithTitle: $i18n.t('article.dismissWithTitle', { title: card.title }),
        markRead: $i18n.t('article.markRead'),
        markReadWithTitle: $i18n.t('article.markReadWithTitle', { title: card.title }),
        markUnread: $i18n.t('article.markUnread'),
        markUnreadWithTitle: $i18n.t('article.markUnreadWithTitle', { title: card.title }),
        readLater: $i18n.t('article.readLater'),
        readLaterWithTitle: $i18n.t('article.readLaterWithTitle', { title: card.title }),
        removeFromLater: $i18n.t('article.removeFromLater'),
        removeFromLaterWithTitle: $i18n.t('article.removeFromLaterWithTitle', {
          title: card.title,
        }),
        restore: $i18n.t('article.restore'),
        restoreWithTitle: $i18n.t('article.restoreWithTitle', { title: card.title }),
        star: $i18n.t('article.starMenu'),
        starWithTitle: $i18n.t('article.starWithTitle', { title: card.title }),
        unstar: $i18n.t('article.unstarMenu'),
        unstarWithTitle: $i18n.t('article.unstarWithTitle', { title: card.title }),
      },
      ondismiss,
      onmarkRead,
      onmarkUnread,
      onrestore,
      ontoggleReadLater,
      ontoggleStar,
      readLater: card.readLater,
      readingState: card.readingState,
      showRestore,
      starred: card.starred,
    }),
  );

  const resetPointer = () => {
    pointerId = NO_POINTER_ID;
    axis = 'idle';
    swiping = false;
    dragX = 0;
  };

  const commitSwipe = (finalX: number) => {
    if (finalX <= -SWIPE_COMMIT_PX && canDismiss) {
      if (showRestore) {
        onrestore?.();
      } else {
        ondismiss?.();
      }

      return;
    }

    if (finalX >= SWIPE_COMMIT_PX && ontoggleReadLater !== undefined) {
      ontoggleReadLater();
    }
  };

  const finishSwipe = () => {
    const finalX = dragX;
    const wasSwiping = swiping;

    resetPointer();

    if (wasSwiping) {
      commitSwipe(finalX);
    }
  };

  const beginPointer = (pointerEvent: PointerEvent) => {
    const { clientX, clientY, pointerId: nextPointerId } = pointerEvent;
    pointerId = nextPointerId;
    startX = clientX;
    startY = clientY;
    axis = 'idle';
    swiping = false;
  };

  const handlePanDown = (gestureEvent: GestureCustomEvent) => {
    const { event: pointerEvent, target } = gestureEvent.detail;
    suppressClick = false;

    if (
      !canSwipe ||
      pointerId !== NO_POINTER_ID ||
      pointerEvent.pointerType === 'mouse' ||
      isInteractiveTarget(target)
    ) {
      return;
    }

    beginPointer(pointerEvent);
  };

  const stopPointer = (nextAxis: 'idle' | 'vertical'): void => {
    axis = nextAxis;
    pointerId = NO_POINTER_ID;
  };

  const lockAxis = (dx: number, dy: number) => {
    if (Math.abs(dx) < SWIPE_SLOP_PX && Math.abs(dy) < SWIPE_SLOP_PX) {
      return;
    }

    if (Math.abs(dx) <= Math.abs(dy) * SWIPE_AXIS_RATIO) {
      stopPointer('vertical');
      return;
    }

    if (!(dx < 0 ? canDismiss : canSwipeRight)) {
      stopPointer('idle');
      return;
    }

    axis = 'horizontal';
    swiping = true;
  };

  const updateDrag = (dx: number, dy: number) => {
    if (axis === 'idle') {
      lockAxis(dx, dy);
    }

    if (axis !== 'horizontal') {
      return;
    }

    suppressClick = true;
    dragX = clamp(dx, canDismiss ? -SWIPE_MAX_PX : 0, canSwipeRight ? SWIPE_MAX_PX : 0);
  };

  const handlePanMove = (gestureEvent: GestureCustomEvent) => {
    const { event: pointerEvent } = gestureEvent.detail;

    if (pointerId !== pointerEvent.pointerId) {
      return;
    }

    updateDrag(pointerEvent.clientX - startX, pointerEvent.clientY - startY);
  };

  const handlePanUp = (gestureEvent: GestureCustomEvent) => {
    if (pointerId !== gestureEvent.detail.event.pointerId) {
      return;
    }

    finishSwipe();
  };

  const handlePointerCancel = (event: PointerEvent) => {
    if (pointerId !== event.pointerId) {
      return;
    }

    resetPointer();
  };

  const ignorePan = () => 0;

  const panGesture = usePan(ignorePan, () => ({ delay: 0, touchAction: 'pan-y' }), {
    onpandown: handlePanDown,
    onpanmove: handlePanMove,
    onpanup: handlePanUp,
  });

  const consumeSuppressedClick = (event: MouseEvent): boolean => {
    if (!suppressClick) {
      return false;
    }

    suppressClick = false;

    event.preventDefault();
    event.stopPropagation();
    return true;
  };

  const handleClick = (event: MouseEvent) => {
    if (
      consumeSuppressedClick(event) ||
      isInteractiveTarget(event.target ?? undefined) ||
      hasTextSelection()
    ) {
      return;
    }

    onopen?.();
  };

  const handleKeydown = (event: KeyboardEvent) => {
    if (event.target !== event.currentTarget) {
      return;
    }

    if (event.key !== 'Enter' && event.key !== ' ') {
      return;
    }

    suppressClick = false;
    event.preventDefault();
    onopen?.();
  };
</script>

{#snippet sourceContent()}
  <SourceMark name={card.sourceName} initial={card.sourceInitial} faviconUrl={card.faviconUrl} />
  <span class="min-w-0 truncate">{card.sourceName}</span>
{/snippet}

<div {...panGesture} class="relative rounded-card" onpointercancel={handlePointerCancel}>
  {#if canSwipe}
    <div
      class="pointer-events-none absolute inset-0 flex items-center justify-between rounded-card bg-underlay-background px-5 font-ui text-label text-underlay-foreground"
      aria-hidden="true"
    >
      {#if canSwipeRight}
        <span class="inline-flex items-center gap-1.75">
          <Icon name="bookmark" size="small" />
          {swipeRightLabel}
        </span>
      {/if}
      {#if canDismiss}
        <span class={cn('inline-flex items-center gap-1.75', !canSwipeRight ? 'ml-auto' : '')}>
          <Icon name={swipeLeftIcon} size="small" />
          {swipeLeftLabel}
        </span>
      {/if}
    </div>
  {/if}
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <!-- The card is a focus target when it has an open action; its action controls remain separate focus stops. -->
  <article
    {...rest}
    aria-labelledby={titleId}
    tabindex={canOpen ? 0 : undefined}
    class={cn([
      'card relative z-10 rounded-card border border-border-default px-3.5 pt-3 pb-3.25 font-ui text-meta text-text-muted',
      canOpen ? 'hover:border-border-strong active:bg-background-soft' : '',
      'focus-visible:outline-none',
      card.readingState === 'read'
        ? 'bg-background-sunken shadow-none'
        : 'bg-background-surface shadow-card',
      swiping
        ? 'transition-none'
        : cn([
            'transition-[transform,border-color,background-color,box-shadow]',
            'duration-(--motion-duration-standard) ease-out',
          ]),
      'motion-reduce:transition-none',
    ])}
    style:transform={`translateX(${dragX}px)`}
    onclick={canOpen ? handleClick : undefined}
    onkeydown={canOpen ? handleKeydown : undefined}
  >
    <div class="flex min-h-6.5 items-center gap-1.5">
      {#if onsource === undefined}
        <span
          class="source relative inline-flex min-w-0 items-center gap-1.5 truncate font-ui text-meta font-semibold text-text-muted select-none"
        >
          {@render sourceContent()}
        </span>
      {:else}
        <button
          type="button"
          class={cn([
            'source relative inline-flex min-w-0 cursor-pointer items-center gap-1.5 truncate border-0 bg-transparent p-0',
            'font-ui text-meta font-semibold text-text-muted select-none',
            'focus-visible:outline-none',
          ])}
          aria-label={$i18n.t('article.openSource', { source: card.sourceName })}
          onclick={() => {
            onsource();
          }}
        >
          {@render sourceContent()}
        </button>
      {/if}
      <span class="shrink-0 text-text-faint" aria-hidden="true">·</span>
      <RelativeTime
        class="shrink-0 whitespace-nowrap text-text-muted"
        publishedAt={card.publishedAt}
      />
      {#if card.readingState === 'read'}
        <span
          class="read-marker inline-flex shrink-0 items-center gap-0.75 rounded-pill bg-background-soft px-1.5 py-0.5 text-[9.5px] font-bold tracking-[0.06em] text-text-muted uppercase"
        >
          <Icon name="check" size="xsmall" />
          {$i18n.t('card.read')}
        </span>
      {/if}
      {#if card.readLater}
        <span class="shrink-0 text-text-faint" aria-hidden="true">·</span>
        <span
          class="inline-flex shrink-0 items-center text-text-muted"
          role="img"
          aria-label={$i18n.t('article.readLater')}
        >
          <Icon name="bookmark" size="xsmall" />
        </span>
      {/if}
      {#if hasQuickActions || menuItems.length > 0 || ontoggleStar !== undefined}
        <span class="ml-auto inline-flex shrink-0 items-center gap-0">
          {#if hasQuickActions}
            <span class="card-quick-actions hidden items-center gap-0">
              {#if ontoggleReadLater !== undefined}
                <IconButton
                  appearance="subtle"
                  icon="bookmark"
                  label={card.readLater
                    ? $i18n.t('article.removeFromLater')
                    : $i18n.t('article.readLater')}
                  aria-label={card.readLater
                    ? $i18n.t('article.removeFromLaterWithTitle', { title: card.title })
                    : $i18n.t('article.readLaterWithTitle', { title: card.title })}
                  selected={card.readLater}
                  onclick={() => {
                    ontoggleReadLater();
                  }}
                />
              {/if}
              {#if !showRestore && ondismiss !== undefined}
                <IconButton
                  appearance="subtle"
                  icon="dismissed"
                  label={$i18n.t('article.dismiss')}
                  aria-label={$i18n.t('article.dismissWithTitle', { title: card.title })}
                  onclick={() => {
                    ondismiss();
                  }}
                />
              {/if}
            </span>
          {/if}
          {#if menuItems.length > 0}
            <ActionMenu label={$i18n.t('article.more')} items={menuItems} />
          {/if}
          {#if ontoggleStar !== undefined}
            <IconButton
              appearance="subtle"
              icon="star"
              label={card.starred ? $i18n.t('article.unstar') : $i18n.t('article.star')}
              aria-label={card.starred
                ? $i18n.t('article.unstarWithTitle', { title: card.title })
                : $i18n.t('article.starWithTitle', { title: card.title })}
              selected={card.starred}
              onclick={() => {
                ontoggleStar();
              }}
            />
          {/if}
        </span>
      {/if}
    </div>

    {#if card.readingState === 'unread'}
      <span class="sr-only">{$i18n.t('card.unread')}</span>
    {/if}

    <h2
      id={titleId}
      class={cn([
        'mt-1 mb-1 line-clamp-3 font-reading text-title-card wrap-anywhere',
        card.readingState === 'read' ? 'text-text-muted' : 'text-text-primary',
      ])}
    >
      {card.title}
    </h2>

    {#if card.excerpt !== undefined && card.excerpt.length > 0}
      <p class="mb-2 line-clamp-2 font-ui text-body-excerpt wrap-anywhere text-text-muted">
        {card.excerpt}
      </p>
    {/if}

    {#if hasReadingFooter}
      <div class="mt-2 flex flex-col gap-1.25">
        {#if showProgressLine}
          <div class="h-0.5 overflow-hidden rounded-pill bg-border-strong" aria-hidden="true">
            <span class="block h-full rounded-pill bg-text-primary/70" style:width={progressWidth}
            ></span>
          </div>
        {/if}
        <div class="flex flex-wrap items-center gap-1.25 text-meta text-text-muted">
          {#if card.readingState === 'in-progress'}
            <span class="text-[9.5px] font-bold tracking-[0.06em] uppercase">
              {$i18n.t('card.inProgress')}
            </span>
          {/if}
          {#if card.readingState === 'in-progress' && card.readingMeta !== undefined}
            <span class="text-text-faint" aria-hidden="true">·</span>
          {/if}
          {#if card.readingMeta !== undefined && card.readingMeta.length > 0}
            <span class="whitespace-nowrap">{card.readingMeta}</span>
          {/if}
        </div>
      </div>
    {/if}

    {#if showRestore && onrestore !== undefined}
      <div class="mt-2 flex flex-wrap items-center gap-2">
        <button
          type="button"
          class={cn([
            'restore-btn relative ml-auto inline-flex h-6.75 cursor-pointer items-center gap-1 rounded-pill border border-border-strong px-2.25',
            'bg-background-soft font-ui text-[10.5px] font-bold text-text-primary select-none',
            'focus-visible:outline-none',
            'enabled:hover:bg-border-default enabled:active:bg-border-strong',
          ])}
          aria-label={$i18n.t('article.restoreWithTitle', { title: card.title })}
          onclick={() => {
            onrestore();
          }}
        >
          <Icon name="restore" size="xsmall" />
          {$i18n.t('article.restore')}
        </button>
      </div>
    {/if}
  </article>
</div>

<style>
  @media (hover: hover) and (pointer: fine) {
    .card:hover .card-quick-actions,
    .card:focus-within .card-quick-actions {
      display: inline-flex;
    }
  }

  .card:focus-visible {
    box-shadow:
      inset 0 0 0 var(--focus-ring-width) var(--color-focus-ring),
      inset 0 0 0 calc(var(--focus-ring-width) * 2) var(--color-background-screen);
  }

  .source:focus-visible {
    border-radius: 4px;
    box-shadow: inset 0 0 0 var(--focus-ring-width) var(--color-focus-ring);
  }

  .restore-btn::before {
    content: '';
    position: absolute;
    inset: -8.5px -6px;
  }

  .restore-btn:focus-visible {
    box-shadow:
      inset 0 0 0 var(--focus-ring-width) var(--color-focus-ring),
      inset 0 0 0 calc(var(--focus-ring-width) * 2) var(--color-background-screen);
  }
</style>
