<script module lang="ts">
  const GO_TO_TOP_HIDE_PX = 160;
  const GO_TO_TOP_HIDE_SCREENS = 0.5;
  const GO_TO_TOP_MIN_PX = 600;
  const GO_TO_TOP_MIN_SCREENS = 3;
  const RESTORE_CONTEXT_PX = 32;
</script>

<script lang="ts">
  import { untrack } from 'svelte';
  import { get } from 'svelte/store';
  import { createVirtualizer } from '@tanstack/svelte-virtual';
  import type { SvelteVirtualizer } from '@tanstack/svelte-virtual';
  import Button from '../ui/button.svelte';
  import Icon from '../ui/icon.svelte';
  import Card from './card.svelte';
  import { cardActionProps } from './card-action-props';
  import {
    arrivalViewportHeight,
    cardArrivalMode,
    ESTIMATED_CARD_HEIGHT_PX,
  } from './card-list-state';
  import { i18n } from '../../i18n';
  import { cn } from '../../utils/cn';
  import type { ArticleCardData } from './types';

  interface Props {
    cards: readonly ArticleCardData[];
    hasMore?: boolean;
    loadingMore?: boolean;
    label?: string | undefined;
    loadMoreError?: boolean;
    newArticleIds?: readonly string[];
    snackbarVisible?: boolean;
    initialAnchorArticleId?: string | undefined;
    initialScrollTop?: number;
    restoreToken?: number;
    scrollToTopToken?: number;
    onloadmore?: (() => void) | undefined;
    onretryloadmore?: (() => void) | undefined;
    onviewscroll?: ((scrollTop: number, anchorArticleId: string | undefined) => void) | undefined;
    onopen?: ((card: ArticleCardData) => void) | undefined;
    onsource?: ((card: ArticleCardData) => void) | undefined;
    ontoggleStar?: ((card: ArticleCardData) => void) | undefined;
    ontoggleReadLater?: ((card: ArticleCardData) => void) | undefined;
    onmarkRead?: ((card: ArticleCardData) => void) | undefined;
    onmarkUnread?: ((card: ArticleCardData) => void) | undefined;
    ondismiss?: ((card: ArticleCardData) => void) | undefined;
    onrestore?: ((card: ArticleCardData) => void) | undefined;
  }

  let {
    cards,
    hasMore = false,
    loadingMore = false,
    label,
    loadMoreError = false,
    newArticleIds = [],
    snackbarVisible = false,
    initialAnchorArticleId,
    initialScrollTop = 0,
    restoreToken = 0,
    scrollToTopToken = 0,
    onloadmore,
    onretryloadmore,
    onviewscroll,
    onopen,
    onsource,
    ontoggleStar,
    ontoggleReadLater,
    onmarkRead,
    onmarkUnread,
    ondismiss,
    onrestore,
  }: Props = $props();

  interface RestoreScrollRequest {
    readonly anchorArticleId: string | undefined;
    readonly cardList: readonly ArticleCardData[];
    readonly savedScrollTop: number;
    readonly virtualizer: SvelteVirtualizer<HTMLElement, HTMLDivElement>;
  }

  const restoreScrollPosition = (request: Readonly<RestoreScrollRequest>): void => {
    const { anchorArticleId, cardList, savedScrollTop, virtualizer } = request;

    const anchorIndex =
      anchorArticleId === undefined
        ? undefined
        : cardList.findIndex((card) => card.id === anchorArticleId);

    if (anchorIndex !== undefined && anchorIndex >= 0) {
      virtualizer.scrollToIndex(anchorIndex, { align: 'start' });
      return;
    }

    if (savedScrollTop > 0) {
      const savedItem = virtualizer.getVirtualItemForOffset(savedScrollTop);

      if (savedItem !== undefined) {
        virtualizer.scrollToIndex(savedItem.index, { align: 'start' });
      }
    }
  };

  const LAST_ITEM_INDEX = -1;
  const LOAD_MORE_THRESHOLD = 4;

  let scrollElement = $state<HTMLDivElement>();
  let goToTopButton = $state<HTMLButtonElement>();
  let goToTopVisible = $state(false);
  let restoredScroll = false;
  let restoredRestoreToken = 0;
  let lastScrollToken = 0;

  const reducedMotion = (): boolean =>
    typeof globalThis.matchMedia === 'function' &&
    globalThis.matchMedia('(prefers-reduced-motion: reduce)').matches;

  const updateGoToTopVisibility = (nextTop: number): void => {
    const viewportHeight = scrollElement?.clientHeight ?? 0;
    const showAt = Math.max(GO_TO_TOP_MIN_PX, viewportHeight * GO_TO_TOP_MIN_SCREENS);
    const hideAt = Math.max(GO_TO_TOP_HIDE_PX, viewportHeight * GO_TO_TOP_HIDE_SCREENS);

    if (nextTop <= hideAt) {
      if (document.activeElement === goToTopButton) {
        scrollElement?.focus({ preventScroll: true });
      }

      goToTopVisible = false;
    } else if (nextTop > showAt) {
      goToTopVisible = true;
    }
  };

  const arrivalMode = $derived(
    cardArrivalMode(newArticleIds, arrivalViewportHeight(scrollElement?.clientHeight)),
  );

  const arrivalClass = (cardId: string): string => {
    if (arrivalMode === 'none') {
      return '';
    }

    if (arrivalMode === 'crossfade') {
      return 'card-fade';
    }

    return newArticleIds.includes(cardId) ? 'card-entry' : 'card-shift';
  };

  const scrollToTop = (moveFocus: boolean): void => {
    if (scrollElement === undefined) {
      return;
    }

    if (moveFocus) {
      scrollElement.focus({ preventScroll: true });
    }

    get(virtualizer).scrollToOffset(0, { behavior: reducedMotion() ? 'auto' : 'smooth' });
  };

  const virtualizer = createVirtualizer<HTMLElement, HTMLDivElement>({
    count: 0,
    estimateSize: () => ESTIMATED_CARD_HEIGHT_PX,
    getItemKey: (index) => cards[index]?.id ?? index,
    getScrollElement: () => scrollElement ?? document.documentElement,
    overscan: 5,
    scrollPaddingStart: RESTORE_CONTEXT_PX,
  });

  $effect(() => {
    get(virtualizer).setOptions({
      count: cards.length,
      getItemKey: (index: number) => cards[index]?.id ?? index,
    });
  });

  const measure = (node: HTMLDivElement) => {
    get(virtualizer).measureElement(node);
  };

  const virtualItems = $derived(
    $virtualizer.getVirtualItems().flatMap((item) => {
      const card = cards[item.index];
      return card === undefined ? [] : [{ ...item, card }];
    }),
  );

  const restoreInitialScroll = (): void => {
    if (initialAnchorArticleId === undefined && initialScrollTop <= 0) {
      return;
    }

    restoreScrollPosition({
      anchorArticleId: initialAnchorArticleId,
      cardList: cards,
      savedScrollTop: initialScrollTop,
      virtualizer: get(virtualizer),
    });
  };

  $effect(() => {
    const nextRestoreToken = restoreToken;

    if (
      (restoredScroll && nextRestoreToken === restoredRestoreToken) ||
      scrollElement === undefined ||
      cards.length === 0 ||
      $virtualizer.getTotalSize() <= 0
    ) {
      return;
    }

    restoreInitialScroll();
    restoredScroll = true;
    restoredRestoreToken = nextRestoreToken;
  });

  $effect(() => {
    const items = $virtualizer.getVirtualItems();

    if (
      !restoredScroll ||
      scrollElement === undefined ||
      cards.length === 0 ||
      items.length === 0
    ) {
      return;
    }

    const { scrollTop } = scrollElement;
    const topItem = get(virtualizer).getVirtualItemForOffset(scrollTop + RESTORE_CONTEXT_PX);
    const anchorArticleId = topItem === undefined ? undefined : cards[topItem.index]?.id;

    untrack(() => {
      updateGoToTopVisibility(scrollTop);
      onviewscroll?.(scrollTop, anchorArticleId);
    });
  });

  $effect(() => {
    if (scrollToTopToken !== lastScrollToken) {
      lastScrollToken = scrollToTopToken;
      scrollToTop(false);
    }
  });

  $effect(() => {
    const items = virtualItems;

    const last = items.at(LAST_ITEM_INDEX);

    if (
      last !== undefined &&
      hasMore &&
      !loadingMore &&
      !loadMoreError &&
      last.index >= Math.max(0, cards.length - LOAD_MORE_THRESHOLD)
    ) {
      onloadmore?.();
    }
  });

  const handleScroll = (): void => {
    if (scrollElement === undefined) {
      return;
    }

    const { scrollTop } = scrollElement;
    const topItem = get(virtualizer).getVirtualItemForOffset(scrollTop + RESTORE_CONTEXT_PX);

    const anchorArticleId = topItem === undefined ? undefined : cards[topItem.index]?.id;
    updateGoToTopVisibility(scrollTop);
    onviewscroll?.(scrollTop, anchorArticleId);
  };
</script>

<div class="relative flex min-h-0 flex-1 flex-col overflow-hidden">
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <!-- The named scroll region is a keyboard focus target so the list can be scrolled without a pointer. -->
  <div
    bind:this={scrollElement}
    class="card-scroll-region relative min-h-0 flex-1 overflow-y-auto overscroll-contain px-3.5 pt-1 pb-3 focus:outline-none"
    data-testid="virtual-card-scroll"
    data-reauth-return-focus
    role="region"
    aria-label={label}
    tabindex="0"
    onscroll={handleScroll}
  >
    <div class="relative w-full" style:height={`${$virtualizer.getTotalSize()}px`}>
      {#each virtualItems as item (item.key)}
        <div
          class={cn(['absolute top-0 left-0 w-full pb-2.5', arrivalClass(item.card.id)])}
          data-index={item.index}
          style:transform={`translateY(${item.start}px)`}
          {@attach measure}
        >
          <Card
            card={item.card}
            {...cardActionProps(
              {
                onopen,
                onsource,
                ontoggleStar,
                ontoggleReadLater,
                onmarkRead,
                onmarkUnread,
                ondismiss,
                onrestore,
              },
              item.card,
            )}
          />
        </div>
      {/each}
    </div>
    {#if loadMoreError}
      <div class="flex flex-col items-center gap-2 px-3 py-4 text-center">
        <p class="font-ui text-body-ui text-text-muted">{$i18n.t('cardList.loadMore.error')}</p>
        <Button variant="secondary" onclick={() => onretryloadmore?.()}>
          {$i18n.t('common.tryAgain')}
        </Button>
      </div>
    {/if}
  </div>
  <button
    bind:this={goToTopButton}
    type="button"
    class={cn([
      'back-to-top absolute right-3.5 z-20 inline-flex min-h-11 cursor-pointer items-center gap-1.5 rounded-pill border px-3',
      'border-border-strong bg-background-surface font-ui text-meta font-bold text-text-primary shadow-card select-none',
      'transition-[bottom,border-color,background-color,opacity,translate] duration-(--motion-duration-standard) ease-out',
      'focus-visible:outline-none',
      'enabled:hover:border-text-control enabled:active:bg-background-soft',
      'motion-reduce:transition-none',
      snackbarVisible ? 'bottom-16' : 'bottom-3.5',
      goToTopVisible
        ? 'pointer-events-auto translate-y-0 opacity-100'
        : 'pointer-events-none translate-y-2 opacity-0',
    ])}
    aria-hidden={goToTopVisible ? undefined : 'true'}
    tabindex={goToTopVisible ? undefined : -1}
    onclick={() => {
      scrollToTop(true);
    }}
  >
    <Icon name="arrow-up" size="small" />
    {$i18n.t('cardList.backToTop')}
  </button>
</div>

<style>
  .card-scroll-region:focus-visible {
    box-shadow:
      inset 0 0 0 var(--focus-ring-width) var(--color-focus-ring),
      inset 0 0 0 calc(var(--focus-ring-width) * 2) var(--color-background-screen);
  }

  .back-to-top:focus-visible {
    box-shadow:
      inset 0 0 0 var(--focus-ring-width) var(--color-focus-ring),
      inset 0 0 0 calc(var(--focus-ring-width) * 2) var(--color-background-screen);
  }
</style>
