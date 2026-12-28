<script lang="ts">
  import iconMarkup from './icon-paths';

  type IconName = keyof typeof iconMarkup;

  interface Props {
    name: IconName;
    size?: 'standard' | 'small' | 'xsmall';
    filled?: boolean;
  }

  let { name, size = 'standard', filled = false }: Props = $props();
</script>

<svg
  class={[
    'flex-none',
    size === 'small' ? 'size-[14px]' : size === 'xsmall' ? 'size-[12px]' : 'size-[18px]',
  ]}
  viewBox="0 0 24 24"
  fill={filled ? 'currentColor' : 'none'}
  stroke="currentColor"
  stroke-width="1.8"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
  focusable="false"
>
  {@html iconMarkup[name]}
</svg>
