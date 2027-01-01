<script lang="ts">
  import { onMount } from 'svelte';
  import { useAuthFlow } from '../../../lib/auth/auth-flow-context';
  import AuthScreen from '../../../lib/components/auth/auth-screen.svelte';
  import { i18n } from '../../../lib/i18n';
  import { authLandingPath } from '../../../lib/navigation/routes';
  import { applyAuthEvent, replaceRoute } from '../../../lib/platform/app-navigation';

  const flow = useAuthFlow();

  onMount(() => {
    const state = flow.redirect;

    if (state === undefined) {
      void replaceRoute(authLandingPath(flow.snapshot.accounts));
      return;
    }

    let mounted = true;

    void (async () => {
      const event = await flow.performRedirect();

      if (!mounted) {
        return;
      }

      await applyAuthEvent(event);
    })();

    return () => {
      mounted = false;

      void (async () => {
        const event = await flow.leaveRedirect(state.attemptId);

        if (event !== undefined) {
          await applyAuthEvent(event);
        }
      })();
    };
  });
</script>

<AuthScreen centered copy={$i18n.t('auth.redirect.copy')} title={$i18n.t('auth.redirect.title')}>
  <div class="flex gap-1" aria-hidden="true">
    <span class="skeleton-pulse size-1.5 rounded-pill bg-border-strong"></span>
    <span class="skeleton-pulse size-1.5 rounded-pill bg-border-strong"></span>
    <span class="skeleton-pulse size-1.5 rounded-pill bg-border-strong"></span>
  </div>
</AuthScreen>
