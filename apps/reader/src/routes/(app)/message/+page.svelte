<script lang="ts">
  import { onMount } from 'svelte';
  import { useAuthFlow } from '../../../lib/auth/auth-flow-context';
  import AuthMessageScreen from '../../../lib/components/auth/auth-message-screen.svelte';
  import { authLandingPath } from '../../../lib/navigation/routes';
  import { applyAuthEvent, replaceRoute } from '../../../lib/platform/app-navigation';

  const flow = useAuthFlow();
  const message = $derived(flow.message);

  const actions = $derived(
    message === undefined
      ? []
      : message.actions.map((action) => {
          const onclick = () => {
            void (async () => {
              const event = await action.run();
              await applyAuthEvent(event);
            })();
          };

          return action.variant === undefined
            ? { label: action.label, onclick }
            : { label: action.label, onclick, variant: action.variant };
        }),
  );

  onMount(() => {
    if (flow.message === undefined) {
      void replaceRoute(authLandingPath(flow.snapshot.accounts));
    }
  });
</script>

{#if message !== undefined}
  <AuthMessageScreen {actions} copy={message.copy} title={message.title} />
{/if}
