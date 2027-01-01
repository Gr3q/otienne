<script lang="ts">
  import type { HTMLAttributes } from 'svelte/elements';
  import { startMinuteClock } from '../../utils/minute-clock';
  import { formatExactTimestamp, formatPublishedLabel } from '../../utils/relative-time';

  interface Props extends Omit<HTMLAttributes<HTMLTimeElement>, 'children'> {
    publishedAt: string;
  }

  let { publishedAt, ...rest }: Props = $props();

  let now = $state(Date.now());

  const label = $derived(formatPublishedLabel(publishedAt, now));
  const exact = $derived(formatExactTimestamp(publishedAt));

  $effect(() =>
    startMinuteClock(() => {
      now = Date.now();
    }),
  );
</script>

<time
  {...rest}
  datetime={exact.length > 0 ? publishedAt : undefined}
  title={exact.length > 0 ? exact : undefined}
  aria-label={exact.length > 0 ? exact : undefined}
>
  {label}
</time>
