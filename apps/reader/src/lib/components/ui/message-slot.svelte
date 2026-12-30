<script lang="ts">
  import type { HTMLAttributes } from 'svelte/elements';
  import Icon from './icon.svelte';
  import { cn } from '../../utils/cn';

  interface Props extends Omit<HTMLAttributes<HTMLDivElement>, 'children' | 'class'> {
    helper?: string | undefined;
    error?: string | undefined;
    helperId?: string | undefined;
    errorId?: string | undefined;
    reserve?: boolean;
    class?: string;
  }

  let {
    helper,
    error,
    helperId,
    errorId,
    reserve = false,
    class: className,
    ...rest
  }: Props = $props();

  const hasHelper = $derived(helper !== undefined && helper.length > 0);
  const hasError = $derived(error !== undefined && error.length > 0);
</script>

<div {...rest} class={cn('grid', reserve && 'min-h-4', className)}>
  {#if hasHelper}
    <p
      id={helperId}
      class={cn(
        'col-start-1 row-start-1 font-ui text-meta leading-[1.35] text-text-muted',
        hasError && 'invisible',
      )}
      aria-hidden={hasError ? 'true' : undefined}
    >
      {helper}
    </p>
  {/if}
  {#if hasError}
    <p
      id={errorId}
      class="col-start-1 row-start-1 flex items-start gap-1 font-ui text-meta leading-[1.35] font-semibold text-accent-caution-text"
      role="alert"
    >
      <span class="mt-px inline-flex shrink-0" aria-hidden="true">
        <Icon name="close" size="xsmall" />
      </span>
      <span>{error}</span>
    </p>
  {/if}
</div>
