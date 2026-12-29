<script lang="ts">
  import cn from '../../utils/cn';

  interface Props {
    message: string;
    class?: string;
  }

  let { message, class: className }: Props = $props();
</script>

<p
  role="status"
  class={cn(
    'text-center font-ui text-meta leading-[1.35] font-semibold text-text-muted',
    className,
  )}
>
  {message}
</p>
