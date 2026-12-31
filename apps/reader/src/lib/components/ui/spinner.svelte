<script lang="ts">
  import type { HTMLAttributes } from 'svelte/elements';
  import { cn } from '../../utils/cn';

  interface Props extends Omit<HTMLAttributes<HTMLSpanElement>, 'children' | 'class'> {
    class?: string;
  }

  let { class: className, ...rest }: Props = $props();
</script>

<span
  {...rest}
  class={cn('spinner animate-spin motion-reduce:animate-none', className)}
  aria-hidden="true"
></span>

<style>
  .spinner {
    display: inline-block;
    flex: 0 0 auto;
    width: 14px;
    height: 14px;
    border: 2px solid currentColor;
    border-right-color: transparent;
    border-radius: 999px;
    opacity: 0.8;
  }
</style>
