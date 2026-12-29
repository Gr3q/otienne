<script module lang="ts">
  import type { IconName } from '../ui/icons';
  import type { NavDestination } from './types';

  interface Destination {
    id: NavDestination;
    icon: IconName;
    labelKey: 'nav.feed' | 'nav.later' | 'nav.favourites';
  }

  const DESTINATIONS: readonly Destination[] = [
    { icon: 'feed', id: 'feed', labelKey: 'nav.feed' },
    { icon: 'bookmark', id: 'later', labelKey: 'nav.later' },
    { icon: 'star', id: 'favourites', labelKey: 'nav.favourites' },
  ];
</script>

<script lang="ts">
  import type { HTMLAttributes } from 'svelte/elements';
  import Icon from '../ui/icon.svelte';
  import { i18n } from '../../i18n';
  import { cn } from '../../utils/cn';

  interface Props extends Omit<HTMLAttributes<HTMLElement>, 'children' | 'class'> {
    active: NavDestination;
    class?: string;
    onnavigate?: ((destination: NavDestination) => void) | undefined;
  }

  let { active, class: className, onnavigate, ...rest }: Props = $props();

  const items = $derived(
    DESTINATIONS.map((item) => ({
      icon: item.icon,
      id: item.id,
      labelKey: item.labelKey,
      selected: item.id === active,
    })),
  );
</script>

<nav
  {...rest}
  aria-label={$i18n.t('nav.primary')}
  class={cn(
    [
      'bottom-nav flex min-h-15 items-stretch border-t border-border-default bg-background-screen px-3.5 pt-1',
      'pb-[max(6px,env(safe-area-inset-bottom))]',
    ],
    className,
  )}
>
  {#each items as item (item.id)}
    <button
      type="button"
      class={cn([
        'nav-item relative flex min-h-11 flex-1 cursor-pointer flex-col items-center justify-center gap-0.75 border-0 bg-transparent px-0 py-0',
        'font-ui text-[10px] tracking-[0.01em] select-none',
        'focus-visible:outline-none',
        item.selected
          ? 'font-bold text-text-primary'
          : 'font-semibold text-text-muted enabled:hover:text-text-primary enabled:active:text-text-primary',
      ])}
      aria-current={item.selected ? 'page' : undefined}
      onclick={() => {
        onnavigate?.(item.id);
      }}
    >
      <span
        class={cn(
          'nav-icon inline-grid h-6.5 w-10.5 place-items-center rounded-pill',
          item.selected ? 'bg-background-soft' : '',
        )}
        aria-hidden="true"
      >
        <Icon name={item.icon} filled={item.selected} />
      </span>
      {$i18n.t(item.labelKey)}
    </button>
  {/each}
</nav>

<style>
  .nav-item:focus-visible {
    border-radius: 12px;
    box-shadow:
      inset 0 0 0 var(--focus-ring-width) var(--color-focus-ring),
      inset 0 0 0 calc(var(--focus-ring-width) * 2) var(--color-background-screen);
  }
</style>
