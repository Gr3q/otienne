<script lang="ts">
  import type { HTMLAttributes } from 'svelte/elements';
  import { cn } from '../../utils/cn';

  interface Props extends Omit<
    HTMLAttributes<HTMLParagraphElement>,
    'children' | 'class' | 'role'
  > {
    message: string;
    class?: string;
  }

  let { message, class: className, ...rest }: Props = $props();
</script>

<p
  {...rest}
  role="status"
  class={cn(
    'text-center font-ui text-meta leading-[1.35] font-semibold text-text-muted',
    className,
  )}
>
  {message}
</p>
