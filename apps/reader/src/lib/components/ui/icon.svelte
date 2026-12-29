<script lang="ts">
  import type { HTMLAttributes } from 'svelte/elements';
  import { cn } from '../../utils/cn';
  import { iconClasses } from './icons';
  import type { IconName } from './icons';

  interface Props extends Omit<
    HTMLAttributes<HTMLSpanElement>,
    'aria-hidden' | 'children' | 'class'
  > {
    name: IconName;
    size?: 'standard' | 'small' | 'xsmall';
    filled?: boolean;
    class?: string;
  }

  let { name, size = 'standard', filled = false, class: className, ...rest }: Props = $props();
</script>

<span
  {...rest}
  class={cn(
    [
      'icon inline-block flex-none',
      filled ? iconClasses[name].filled : iconClasses[name].outline,
      size === 'small' ? 'text-[14px]' : size === 'xsmall' ? 'text-[12px]' : 'text-[18px]',
    ],
    className,
  )}
  aria-hidden="true"
></span>
