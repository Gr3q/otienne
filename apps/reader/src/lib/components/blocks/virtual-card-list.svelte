<script lang="ts">
  import { tick } from 'svelte';
  import { get } from 'svelte/store';
  import { createVirtualizer } from '@tanstack/svelte-virtual';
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
    initialScrollTop?: number;
    scrollToTopToken?: number;
    onloadmore?: (() => void) | undefined;
    onretryloadmore?: (() => void) | undefined;
    onviewscroll?: ((scrollTop: number) => void) | undefined;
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

  $effect(() => {
    const totalSize = $virtualizer.getTotalSize();
    const count = cards.length;

    if (
      restoredScroll ||
      scrollElement === undefined ||
      count === 0 ||
      initialScrollTop <= 0 ||
      totalSize <= 0
    ) {
      return;
    }

    let cancelled = false;

    const restore = async () => {
      await tick();
      await tick();

      if (cancelled || restoredScroll || scrollElement === undefined) {
        return;
      }

      scrollElement.scrollTop = initialScrollTop;
      restoredScroll = true;
    };

    void restore();

    return () => {
      cancelled = true;
    };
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
    if (scrollElement !== undefined) {
      onviewscroll?.(scrollElement.scrollTop);
    }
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
