<script lang="ts">
  import { i18n } from '../../i18n';
  import Button from '../ui/button.svelte';
  import AuthScreen from './auth-screen.svelte';

  interface Props {
    titleId?: string | undefined;
    opening?: boolean | undefined;
    cancelling?: boolean | undefined;
    onopen: () => void;
    oncancel: () => void;
  }

  let { titleId, opening = false, cancelling = false, onopen, oncancel }: Props = $props();
</script>

<AuthScreen
  centered
  copy={$i18n.t('auth.redirect.copy')}
  title={$i18n.t('auth.redirect.title')}
  {titleId}
>
  <div class="flex gap-1" aria-hidden="true">
    <span class="skeleton-pulse size-1.5 rounded-pill bg-border-strong"></span>
    <span class="skeleton-pulse size-1.5 rounded-pill bg-border-strong"></span>
    <span class="skeleton-pulse size-1.5 rounded-pill bg-border-strong"></span>
  </div>
  <div class="mt-3 flex w-full flex-col gap-2">
    <Button disabled={cancelling} fullWidth pending={opening} variant="primary" onclick={onopen}>
      {$i18n.t('auth.redirect.openBrowser')}
    </Button>
    <Button disabled={opening} fullWidth pending={cancelling} variant="ghost" onclick={oncancel}>
      {$i18n.t('auth.redirect.cancel')}
    </Button>
  </div>
</AuthScreen>
