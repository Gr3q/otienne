<script lang="ts">
  import type { HTMLAttributes } from 'svelte/elements';
  import { i18n } from '../../i18n';
  import { cn } from '../../utils/cn';
  import IconButton from '../ui/icon-button.svelte';
  import TogglePill from '../ui/toggle-pill.svelte';

  interface Props extends Omit<HTMLAttributes<HTMLElement>, 'children' | 'class'> {
    title: string;
    class?: string;
    onback?: (() => void) | undefined;
    showRead?: boolean | undefined;
    onShowReadChange?: ((showRead: boolean) => void) | undefined;
    onrefresh?: (() => void) | undefined;
    refreshing?: boolean | undefined;
    refreshDisabled?: boolean | undefined;
    showReadDisabled?: boolean | undefined;
    oncontrols?: (() => void) | undefined;
    controlsLabel?: string | undefined;
    accountInitial?: string | undefined;
    onaccount?: (() => void) | undefined;
  }

  let {
    title,
    class: className,
    onback,
    showRead,
    onShowReadChange,
    onrefresh,
    refreshing = false,
    refreshDisabled = false,
    showReadDisabled = false,
    oncontrols,
    controlsLabel,
    accountInitial,
    onaccount,
    ...rest
  }: Props = $props();

  const showAccount = $derived(accountInitial !== undefined || onaccount !== undefined);
  const resolvedControlsLabel = $derived(controlsLabel ?? $i18n.t('common.feedControls'));
</script>

<header
  {...rest}
  class={cn(
    [
      'flex min-h-12 flex-wrap items-center gap-x-2 gap-y-1 px-3.5 pt-0.5 pb-2',
      'font-ui text-text-primary',
    ],
    className,
  )}
>
  {#if onback}
    <span class="-ml-1.5 inline-flex shrink-0">
      <IconButton appearance="subtle" icon="back" label={$i18n.t('common.back')} onclick={onback} />
    </span>
  {/if}
  <h1 class="min-w-0 flex-1 truncate font-reading text-title-topbar text-text-primary">
    {title}
  </h1>
  <div class="ml-auto flex shrink-0 flex-wrap items-center justify-end gap-0.75">
    {#if showRead !== undefined && onShowReadChange !== undefined}
      <TogglePill
        checked={showRead}
        disabled={showReadDisabled}
        label={$i18n.t('common.showRead')}
        onchange={onShowReadChange}
      />
    {:else if showRead !== undefined}
      <TogglePill checked={showRead} label={$i18n.t('common.showRead')} />
    {/if}
    {#if onrefresh}
      <IconButton
        appearance="subtle"
        disabled={refreshDisabled}
        icon="refresh"
        label={refreshing ? $i18n.t('topBar.refreshing') : $i18n.t('topBar.refreshArticles')}
        pending={refreshing}
        onclick={onrefresh}
      />
    {/if}
    {#if oncontrols}
      <IconButton
        appearance="subtle"
        icon="sliders"
        label={resolvedControlsLabel}
        onclick={oncontrols}
      />
    {/if}
    {#if showAccount}
      <button
        type="button"
        class={cn([
          'account-button relative inline-grid size-[30px] shrink-0 cursor-pointer place-items-center rounded-full border border-border-strong',
          'bg-background-soft font-ui text-[11.5px] font-bold text-text-primary select-none',
          'focus-visible:outline-none',
          'enabled:hover:border-text-control enabled:hover:bg-border-default',
          'enabled:active:bg-border-strong',
        ])}
        aria-label={$i18n.t('topBar.account')}
        onclick={() => {
          onaccount?.();
        }}
      >
        {accountInitial ?? $i18n.t('topBar.accountInitialFallback')}
      </button>
    {/if}
  </div>
</header>

<style>
  .account-button::before {
    content: '';
    position: absolute;
    inset: -7px;
  }

  .account-button:focus-visible {
    box-shadow:
      inset 0 0 0 var(--focus-ring-width) var(--color-focus-ring),
      inset 0 0 0 calc(var(--focus-ring-width) * 2) var(--color-background-screen);
  }
</style>
