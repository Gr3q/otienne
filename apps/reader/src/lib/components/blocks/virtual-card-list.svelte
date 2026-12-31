<script lang="ts">
  import { createVirtualizer } from '@tanstack/svelte-virtual';
  import Card from './card.svelte';
  import type { ArticleCardData } from './types';

  interface Props {
    cards: readonly ArticleCardData[];
    readOnly?: boolean;
    hasMore?: boolean;
    loadingMore?: boolean;
    onloadmore?: (() => void) | undefined;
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
    onloadmore,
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

  const virtualizer = createVirtualizer<HTMLElement, HTMLDivElement>({
    count: 0,
    estimateSize: () => ESTIMATED_CARD_HEIGHT,
    getItemKey: (index) => cards[index]?.id ?? index,
    getScrollElement: () => scrollElement ?? document.documentElement,
    overscan: 5,
  });

  $effect(() => {
    $virtualizer.setOptions({
      count: cards.length,
      getItemKey: (index: number) => cards[index]?.id ?? index,
    });
  });

  const measure = (node: HTMLDivElement) => {
    $virtualizer.measureElement(node);
  };

  const virtualItems = $derived(
    $virtualizer.getVirtualItems().flatMap((item) => {
      const card = cards[item.index];
      return card === undefined ? [] : [{ ...item, card }];
    }),
  );

  $effect(() => {
    const items = virtualItems;

    const last = items.at(LAST_ITEM_INDEX);

    if (
      last !== undefined &&
      hasMore &&
      !loadingMore &&
      last.index >= Math.max(0, cards.length - LOAD_MORE_THRESHOLD)
    ) {
      onloadmore?.();
    }
  });
</script>

<div
  bind:this={scrollElement}
  class="relative min-h-0 flex-1 overflow-y-auto px-3.5 pt-1 pb-3"
  data-testid="virtual-card-scroll"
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
</div>
