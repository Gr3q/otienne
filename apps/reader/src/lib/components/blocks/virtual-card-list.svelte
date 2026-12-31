<script lang="ts">
  import { tick, untrack } from 'svelte';
  import { get } from 'svelte/store';
  import { createVirtualizer } from '@tanstack/svelte-virtual';
  import type { SvelteVirtualizer } from '@tanstack/svelte-virtual';
  import Button from '../ui/button.svelte';
  import Card from './card.svelte';
  import { i18n } from '../../i18n';
  import type { ArticleCardData } from './types';

  interface Props {
    cards: readonly ArticleCardData[];
    readOnly?: boolean;
    hasMore?: boolean;
    loadingMore?: boolean;
    loadMoreError?: boolean;
    initialAnchorArticleId?: string | undefined;
    initialScrollTop?: number;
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
    readOnly = false,
    hasMore = false,
    loadingMore = false,
    loadMoreError = false,
    initialAnchorArticleId,
    initialScrollTop = 0,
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
    readonly scrollElement: HTMLDivElement;
    readonly virtualizer: SvelteVirtualizer<HTMLElement, HTMLDivElement>;
  }

  const restoreScrollPosition = (request: Readonly<RestoreScrollRequest>): void => {
    const { anchorArticleId, cardList, savedScrollTop, scrollElement, virtualizer } = request;

    const anchorIndex =
      anchorArticleId === undefined
        ? undefined
        : cardList.findIndex((card) => card.id === anchorArticleId);

    if (anchorIndex !== undefined && anchorIndex >= 0) {
      virtualizer.scrollToIndex(anchorIndex, { align: 'start' });
    } else if (savedScrollTop > 0) {
      scrollElement.scrollTop = savedScrollTop;
    }
  };

  const ESTIMATED_CARD_HEIGHT = 148;
  const LAST_ITEM_INDEX = -1;
  const LOAD_MORE_THRESHOLD = 4;

  let scrollElement = $state<HTMLDivElement>();
  let restoredScroll = false;
  let lastScrollToken = 0;

  const virtualizer = createVirtualizer<HTMLElement, HTMLDivElement>({
    count: 0,
    estimateSize: () => ESTIMATED_CARD_HEIGHT,
    getItemKey: (index) => cards[index]?.id ?? index,
    getScrollElement: () => scrollElement ?? document.documentElement,
    overscan: 5,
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

  const restoreAfterLayout = async (
    request: Readonly<RestoreScrollRequest>,
    isCancelled: () => boolean,
    markRestored: () => void,
  ): Promise<void> => {
    await tick();
    await tick();

    if (isCancelled()) {
      return;
    }

    restoreScrollPosition(request);
    markRestored();
  };

  $effect(() => {
    if (
      restoredScroll ||
      scrollElement === undefined ||
      cards.length === 0 ||
      $virtualizer.getTotalSize() <= 0
    ) {
      return;
    }

    const anchorArticleId = initialAnchorArticleId;
    const savedScrollTop = initialScrollTop;

    if (anchorArticleId === undefined && savedScrollTop <= 0) {
      restoredScroll = true;
      return;
    }

    let cancelled = false;

    void restoreAfterLayout(
      {
        anchorArticleId,
        cardList: cards,
        savedScrollTop,
        scrollElement,
        virtualizer: get(virtualizer),
      },
      () => cancelled || restoredScroll,
      () => {
        restoredScroll = true;
      },
    );

    return () => {
      cancelled = true;
    };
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
    const topItem = get(virtualizer).getVirtualItemForOffset(scrollTop);
    const anchorArticleId = topItem === undefined ? undefined : cards[topItem.index]?.id;

    untrack(() => {
      onviewscroll?.(scrollTop, anchorArticleId);
    });
  });

  $effect(() => {
    if (scrollToTopToken !== lastScrollToken) {
      lastScrollToken = scrollToTopToken;

      const reducedMotion =
        typeof globalThis.matchMedia === 'function' &&
        globalThis.matchMedia('(prefers-reduced-motion: reduce)').matches;

      scrollElement?.scrollTo({ behavior: reducedMotion ? 'auto' : 'smooth', top: 0 });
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
    const topItem = get(virtualizer).getVirtualItemForOffset(scrollTop);

    const anchorArticleId = topItem === undefined ? undefined : cards[topItem.index]?.id;
    onviewscroll?.(scrollTop, anchorArticleId);
  };
</script>

<div
  bind:this={scrollElement}
  class="relative min-h-0 flex-1 overflow-y-auto px-3.5 pt-1 pb-3"
  data-testid="virtual-card-scroll"
  onscroll={handleScroll}
>
  <div class="relative w-full" style:height={`${$virtualizer.getTotalSize()}px`}>
    {#each virtualItems as item (item.key)}
      <div
        class="absolute top-0 left-0 w-full pb-2.5"
        data-index={item.index}
        style:transform={`translateY(${item.start}px)`}
        {@attach measure}
      >
        <Card
          card={item.card}
          {readOnly}
          onopen={() => onopen?.(item.card)}
          onsource={() => onsource?.(item.card)}
          ontoggleStar={() => ontoggleStar?.(item.card)}
          ontoggleReadLater={() => ontoggleReadLater?.(item.card)}
          onmarkRead={() => onmarkRead?.(item.card)}
          onmarkUnread={() => onmarkUnread?.(item.card)}
          ondismiss={() => ondismiss?.(item.card)}
          onrestore={() => onrestore?.(item.card)}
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
