<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from '../ui/icon.svelte';
  import { cn } from '../../utils/cn';

  interface Props {
    title: string;
    titleId?: string | undefined;
    copy?: string | undefined;
    centered?: boolean;
    children?: Snippet | undefined;
    class?: string | undefined;
  }

  let { title, titleId, copy, centered = false, children, class: className }: Props = $props();
</script>

<div
  class={cn(
    'flex min-h-full w-full flex-col overflow-y-auto bg-background-screen font-ui text-text-primary',
    className,
  )}
>
  <div
    class={cn(
      'mx-auto flex w-full max-w-107.5 flex-1 flex-col gap-3.5 px-6 pt-7 pb-[max(1.5rem,env(safe-area-inset-bottom))]',
      centered ? 'justify-center' : '',
    )}
  >
    <span class="inline-flex text-text-primary" aria-hidden="true">
      <Icon name="book" class="text-[30px]" />
    </span>
    <div class="flex flex-col gap-1.5">
      <h1 id={titleId} class="font-reading text-title-screen text-text-primary">{title}</h1>
      {#if copy !== undefined && copy.length > 0}
        <p class="font-ui text-body-ui text-text-muted">{copy}</p>
      {/if}
    </div>
    {@render children?.()}
  </div>
</div>
