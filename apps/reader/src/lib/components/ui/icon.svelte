<script lang="ts">
  import iconClasses from './icons';

  type IconName = keyof typeof iconClasses;

  interface Props {
    name: IconName;
    size?: 'standard' | 'small' | 'xsmall';
    filled?: boolean;
  }

  let { name, size = 'standard', filled = false }: Props = $props();
</script>

<span
  class={[
    'icon inline-block flex-none',
    filled ? iconClasses[name].filled : iconClasses[name].outline,
    size === 'small' ? 'text-[14px]' : size === 'xsmall' ? 'text-[12px]' : 'text-[18px]',
  ]}
  aria-hidden="true"
></span>
