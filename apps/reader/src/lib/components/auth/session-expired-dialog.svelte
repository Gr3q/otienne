<script lang="ts">
  import type { DialogAction } from '../blocks/types';
  import Dialog from '../blocks/dialog.svelte';
  import { i18n } from '../../i18n';

  interface Props {
    open: boolean;
    busy?: boolean;
    returnFocus?: (() => HTMLElement | undefined) | undefined;
    onnotnow: () => void;
    onsignin: () => void;
  }

  let { open, busy = false, returnFocus, onnotnow, onsignin }: Props = $props();

  const actions = $derived<readonly DialogAction[]>([
    {
      disabled: busy,
      label: $i18n.t('auth.sessionExpired.notNow'),
      onclick: onnotnow,
      variant: 'ghost',
    },
    {
      disabled: busy,
      label: $i18n.t('auth.sessionExpired.signIn'),
      onclick: onsignin,
      pending: busy,
      variant: 'primary',
    },
  ]);
</script>

<Dialog
  {actions}
  {open}
  {returnFocus}
  oncancel={() => {
    if (!busy) {
      onnotnow();
    }
  }}
  title={$i18n.t('auth.errors.sessionExpired.title')}
>
  <p>{$i18n.t('auth.errors.sessionExpired.copy')}</p>
</Dialog>
