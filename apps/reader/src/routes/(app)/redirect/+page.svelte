<script lang="ts">
  import { onMount } from 'svelte';
  import { useAuthFlow } from '../../../lib/auth/auth-flow-context';
  import RedirectScreen from '../../../lib/components/auth/redirect-screen.svelte';
  import { authLandingPath } from '../../../lib/navigation/routes';
  import { listenForBackButton } from '../../../lib/platform/app-back';
  import { applyAuthEvent, replaceRoute } from '../../../lib/platform/app-navigation';

  const flow = useAuthFlow();
  let opening = $state(false);
  let cancelling = $state(false);

  const openBrowser = (): void => {
    if (opening || cancelling) {
      return;
    }

    opening = true;

    void (async () => {
      const event = await flow.openRedirect();
      opening = false;

      if (event !== undefined) {
        await applyAuthEvent(event);
      }
    })();
  };

  const cancel = (): void => {
    const state = flow.redirect;

    if (state === undefined || opening || cancelling) {
      return;
    }

    cancelling = true;

    void (async () => {
      const event = await flow.cancelRedirect(state.attemptId);
      cancelling = false;

      if (event !== undefined) {
        await applyAuthEvent(event);
      }
    })();
  };

  onMount(() => {
    const state = flow.redirect;

    if (state === undefined) {
      void replaceRoute(authLandingPath(flow.snapshot.accounts));
      return;
    }

    let mounted = true;
    const listenerCleanup: { stop?: () => void } = {};

    void (async () => {
      const event = await flow.performRedirect();

      if (!mounted) {
        return;
      }

      await applyAuthEvent(event);
    })();

    void listenForBackButton(cancel).then((cleanup) => {
      if (!mounted) {
        cleanup?.();
        return;
      }

      if (cleanup !== undefined) {
        listenerCleanup.stop = cleanup;
      }
    });

    return () => {
      mounted = false;
      listenerCleanup.stop?.();

      void (async () => {
        const event = await flow.leaveRedirect(state.attemptId);

        if (event !== undefined) {
          await applyAuthEvent(event);
        }
      })();
    };
  });
</script>

<RedirectScreen {cancelling} {opening} oncancel={cancel} onopen={openBrowser} />
