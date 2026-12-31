<script lang="ts">
  import type { HTMLAttributes } from 'svelte/elements';
  import { startMinuteClock } from '../../utils/minute-clock';
  import { formatPublishedLabel } from '../../utils/relative-time';

  interface Props extends Omit<HTMLAttributes<HTMLSpanElement>, 'children'> {
    publishedAt: string;
  }

  let { publishedAt, ...rest }: Props = $props();

  let now = $state(Date.now());

  $effect(() =>
    startMinuteClock(() => {
      now = Date.now();
    }),
  );
</script>

<span {...rest}>{formatPublishedLabel(publishedAt, now)}</span>
