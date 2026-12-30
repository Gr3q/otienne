<script module lang="ts">
  const INTERACTIVE_SELECTOR =
    'a, button, input, textarea, select, summary, [role="button"], [role="menuitem"]';
</script>

<script lang="ts">
  import { tick } from 'svelte';
  import type { Snippet } from 'svelte';
  import type { HTMLAttributes } from 'svelte/elements';
  import ActionMenu from './action-menu.svelte';
  import SourceMark from './source-mark.svelte';
  import type { ActionMenuItem, ReaderArticleData, ReaderContentStatus } from './types';
  import Button from '../ui/button.svelte';
  import Icon from '../ui/icon.svelte';
  import IconButton from '../ui/icon-button.svelte';
  import { i18n } from '../../i18n';
  import { progressPercent } from './progress';
  import { readingMenuItems } from './reading-menu';
  import { cn } from '../../utils/cn';

  interface Props extends Omit<HTMLAttributes<HTMLElement>, 'children' | 'class'> {
    article: ReaderArticleData;
    status?: ReaderContentStatus;
    offlineCached?: boolean;
    immersive?: boolean;
    body?: Snippet;
    onback?: () => void;
    ontoggleReadLater?: () => void;
    ontoggleStar?: () => void;
    onmarkRead?: () => void;
    onmarkUnread?: () => void;
    ondismiss?: () => void;
    onopenoriginal?: () => void;
    onretry?: () => void;
    class?: string;
  }

  let {
    article,
    status = 'ready',
    offlineCached = false,
    immersive = false,
    body,
    onback,
    ontoggleReadLater,
    ontoggleStar,
    onmarkRead,
    onmarkUnread,
    ondismiss,
    onopenoriginal,
    onretry,
    class: className,
    ...rest
  }: Props = $props();

  let chromeVisible = $state(true);
  let surface = $state<HTMLElement>();

  $effect(() => {
    if (!immersive) {
      chromeVisible = true;
    }
  });

  const showChrome = $derived(!immersive || chromeVisible);

  const showProgressLine = $derived(
    article.readingState === 'in-progress' &&
      article.showProgress !== false &&
      article.progress !== undefined,
  );

  const showResumeNote = $derived(
    article.readingState === 'in-progress' && article.resumed === true,
  );

  const progressWidth = $derived(`${progressPercent(article.progress)}%`);

  const readingActionItems = $derived(
    readingMenuItems({
      labels: {
        markRead: $i18n.t('article.markRead'),
        markReadWithTitle: $i18n.t('article.markReadWithTitle', { title: article.title }),
        markUnread: $i18n.t('article.markUnread'),
        markUnreadWithTitle: $i18n.t('article.markUnreadWithTitle', { title: article.title }),
      },
      onmarkRead,
      onmarkUnread,
      readingState: article.readingState,
    }),
  );

  const menuItems = $derived<ActionMenuItem[]>([
    ...readingActionItems,
    {
      ariaLabel: $i18n.t('article.dismissWithTitle', { title: article.title }),
      icon: 'dismissed',
      label: $i18n.t('article.dismiss'),
      onselect: () => {
        ondismiss?.();
      },
    },
    {
      ariaLabel: $i18n.t('article.openOriginalWithTitle', { title: article.title }),
      icon: 'external',
      label: $i18n.t('article.openOriginal'),
      onselect: () => {
        onopenoriginal?.();
      },
    },
  ]);

  const revealChrome = () => {
    chromeVisible = true;

    void tick().then(() => {
      surface?.querySelector<HTMLButtonElement>('header button')?.focus();
    });
  };

  const hasTextSelection = (): boolean => {
    const selection = globalThis.getSelection();

    return (selection?.toString().length ?? 0) > 0;
  };

  const handleSurfaceClick = (event: MouseEvent) => {
    if (!immersive) {
      return;
    }

    if (event.target instanceof Element && event.target.closest(INTERACTIVE_SELECTOR) !== null) {
      return;
    }

    if (hasTextSelection()) {
      return;
    }

    if (chromeVisible) {
      chromeVisible = false;
      return;
    }

    revealChrome();
  };

  const handleWindowKeydown = (event: KeyboardEvent) => {
    if (immersive && event.key === 'Escape' && !chromeVisible) {
      revealChrome();
    }
  };
</script>

<svelte:window onkeydown={handleWindowKeydown} />

<section
  {...rest}
  bind:this={surface}
  class={cn(
    'relative flex min-h-0 flex-1 flex-col bg-background-screen font-ui text-text-primary',
    className,
  )}
  onclick={handleSurfaceClick}
>
  {#if !showChrome}
    <button type="button" class="sr-only" onfocus={revealChrome} onclick={revealChrome}>
      {$i18n.t('reader.showControls')}
    </button>
  {/if}

  {#if showChrome}
    <header class="flex min-h-12 shrink-0 items-center gap-2 px-3.5 pt-0.5 pb-2">
      <span class="-ml-1.5 inline-flex shrink-0">
        <IconButton
          icon="back"
          label={$i18n.t('common.back')}
          aria-label={$i18n.t('reader.backWithTitle', { title: article.title })}
          onclick={() => {
            onback?.();
          }}
        />
      </span>
      <div class="ml-auto flex shrink-0 items-center gap-0.75">
        <IconButton
          icon="bookmark"
          label={article.readLater
            ? $i18n.t('article.removeFromLater')
            : $i18n.t('article.readLater')}
          aria-label={article.readLater
            ? $i18n.t('article.removeFromLaterWithTitle', { title: article.title })
            : $i18n.t('article.readLaterWithTitle', { title: article.title })}
          selected={article.readLater}
          onclick={() => {
            ontoggleReadLater?.();
          }}
        />
        <IconButton
          appearance="subtle"
          icon="star"
          label={article.starred ? $i18n.t('article.unstar') : $i18n.t('article.star')}
          aria-label={article.starred
            ? $i18n.t('article.unstarWithTitle', { title: article.title })
            : $i18n.t('article.starWithTitle', { title: article.title })}
          selected={article.starred}
          onclick={() => {
            ontoggleStar?.();
          }}
        />
        <ActionMenu label={$i18n.t('article.more')} items={menuItems} />
      </div>
    </header>
  {/if}

  {#if showChrome && showProgressLine}
    <div class="reader-progress h-0.5 shrink-0 overflow-hidden bg-border-strong" aria-hidden="true">
      <span class="block h-full rounded-pill bg-text-primary/70" style:width={progressWidth}></span>
    </div>
  {/if}

  <div
    class={cn(
      'flex min-h-0 flex-1 flex-col overflow-y-auto px-6 pb-5.5',
      showChrome ? 'pt-0.5' : 'pt-4',
    )}
  >
    <div class="mx-auto flex min-h-full w-full max-w-xl flex-col">
      {#if status === 'loading'}
        <div class="flex flex-col" aria-busy="true">
          <div class="mt-1.5 flex items-center gap-2" aria-hidden="true">
            <span class="skeleton-pulse h-2.5 w-30 rounded-pill bg-border-default"></span>
            <span class="skeleton-pulse h-2.5 w-22 rounded-pill bg-border-default"></span>
          </div>
          <span
            class="skeleton-pulse mt-4 mb-2 h-5.5 w-[88%] rounded-pill bg-border-default"
            aria-hidden="true"
          ></span>
          <span
            class="skeleton-pulse mb-4.5 h-5.5 w-[62%] rounded-pill bg-border-default"
            aria-hidden="true"
          ></span>
          <span
            class="skeleton-pulse mb-2.5 h-2.5 w-[96%] rounded-pill bg-border-default"
            aria-hidden="true"
          ></span>
          <span
            class="skeleton-pulse mb-2.5 h-2.5 w-[92%] rounded-pill bg-border-default"
            aria-hidden="true"
          ></span>
          <span
            class="skeleton-pulse mb-2.5 h-2.5 w-[97%] rounded-pill bg-border-default"
            aria-hidden="true"
          ></span>
          <span
            class="skeleton-pulse mb-4.5 h-2.5 w-[64%] rounded-pill bg-border-default"
            aria-hidden="true"
          ></span>
          <span
            class="skeleton-pulse mb-2.5 h-2.5 w-[94%] rounded-pill bg-border-default"
            aria-hidden="true"
          ></span>
          <span
            class="skeleton-pulse mb-2.5 h-2.5 w-[88%] rounded-pill bg-border-default"
            aria-hidden="true"
          ></span>
          <span
            class="skeleton-pulse h-2.5 w-[58%] rounded-pill bg-border-default"
            aria-hidden="true"
          ></span>
        </div>
      {:else}
        <div
          class="mt-1.5 flex flex-wrap items-center gap-1.5 text-meta font-semibold text-text-muted"
        >
          <SourceMark
            name={article.sourceName}
            initial={article.sourceInitial}
            faviconUrl={article.faviconUrl}
            class="size-4.5"
          />
          <span>{article.sourceName}</span>
          <span class="text-text-faint" aria-hidden="true">·</span>
          <span>{article.publishedLabel}</span>
          {#if article.readingMeta !== undefined && article.readingMeta.length > 0}
            <span class="text-text-faint" aria-hidden="true">·</span>
            <span>{article.readingMeta}</span>
          {/if}
        </div>

        <h1 class="mt-2.5 mb-3 font-reading text-title-reader wrap-anywhere text-text-primary">
          {article.title}
        </h1>
        <div class="mb-4 h-px bg-border-default" aria-hidden="true"></div>

        {#if status === 'offline-unavailable'}
          <p
            class="mb-3 rounded-small border border-border-default bg-background-soft px-2.5 py-2 font-ui text-meta leading-[1.45] text-text-muted"
            role="status"
          >
            {$i18n.t('reader.unavailable')}
          </p>
          <div class="flex flex-wrap items-center gap-2">
            <Button size="small" variant="secondary" onclick={() => onretry?.()}>
              {$i18n.t('common.retry')}
            </Button>
            <Button size="small" variant="ghost" onclick={() => onopenoriginal?.()}>
              {$i18n.t('article.openOriginal')}
            </Button>
          </div>
        {:else if status === 'error'}
          <p
            class="mb-3 rounded-small border border-border-default bg-background-soft px-2.5 py-2 font-ui text-meta leading-[1.45] text-text-muted"
            role="status"
          >
            {$i18n.t('reader.loadError')}
          </p>
          <div class="flex flex-wrap items-center gap-2">
            <Button size="small" variant="secondary" onclick={() => onretry?.()}>
              {$i18n.t('common.retry')}
            </Button>
            <Button size="small" variant="ghost" onclick={() => onopenoriginal?.()}>
              {$i18n.t('article.openOriginal')}
            </Button>
          </div>
        {:else}
          {#if offlineCached}
            <p
              class="mb-3 rounded-small border border-border-default bg-background-soft px-2.5 py-2 font-ui text-meta leading-[1.45] text-text-muted"
              role="status"
            >
              <span class="mr-1 inline-flex align-[-2px]" aria-hidden="true">
                <Icon name="offline" size="xsmall" />
              </span>
              {$i18n.t('reader.offlineCached')}
            </p>
          {/if}

          {#if showResumeNote}
            <p
              class="mb-2 inline-flex items-center gap-1.25 text-[10.5px] font-bold tracking-[0.05em] text-text-muted uppercase"
            >
              <Icon name="bookmark" size="xsmall" />
              {$i18n.t('reader.resume')}
            </p>
          {/if}

          {#if body}
            <div
              class={cn([
                'flex min-w-0 flex-col font-reading text-body-reader text-text-body',
                '[&_p]:mb-3 [&_p]:wrap-anywhere',
                '[&_h2]:mt-4.5 [&_h2]:mb-2 [&_h2]:font-reading [&_h2]:text-[20px] [&_h2]:leading-[1.2] [&_h2]:tracking-[-0.015em] [&_h2]:text-text-primary',
                '[&_li]:mb-1 [&_li]:wrap-anywhere [&_ol]:mb-3 [&_ol]:list-decimal [&_ol]:pl-5 [&_ul]:mb-3 [&_ul]:list-disc [&_ul]:pl-5',
                '[&_blockquote]:mb-3 [&_blockquote]:border-l-2 [&_blockquote]:border-border-strong [&_blockquote]:pl-3 [&_blockquote]:text-text-control [&_blockquote]:italic',
                '[&_code]:rounded-[6px] [&_code]:border [&_code]:border-border-default [&_code]:bg-background-soft [&_code]:px-1 [&_code]:py-px [&_code]:font-ui [&_code]:text-[12px]',
                '[&_a]:text-text-primary [&_a]:underline [&_a]:underline-offset-2',
                '[&_img]:mt-2 [&_img]:mb-3 [&_img]:max-w-full [&_img]:rounded-card',
                '[&_pre]:mb-3 [&_pre]:overflow-x-auto [&_pre]:rounded-card [&_pre]:border [&_pre]:border-border-default [&_pre]:bg-background-soft [&_pre]:p-3 [&_pre]:font-ui [&_pre]:text-[12px]',
                '[&_table]:mb-3 [&_table]:block [&_table]:max-w-full [&_table]:overflow-x-auto',
              ])}
            >
              {@render body()}
            </div>
          {/if}

          <button
            type="button"
            class={cn([
              'mt-auto inline-flex shrink-0 cursor-pointer items-center gap-1.25 self-start border-0 bg-transparent p-0 pt-3.5',
              'font-ui text-[12px] font-bold text-text-primary underline underline-offset-2',
              'focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus-ring',
            ])}
            onclick={() => {
              onopenoriginal?.();
            }}
          >
            <Icon name="external" size="small" />
            {$i18n.t('article.openOriginal')}
          </button>
        {/if}
      {/if}
    </div>
  </div>
</section>
