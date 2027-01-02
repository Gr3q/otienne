<script lang="ts">
  import { onMount } from 'svelte';
  import { useAuthFlow } from '../../../lib/auth/auth-flow-context';
  import type { MessageState } from '../../../lib/auth/auth-flow-types';
  import AuthMessageScreen from '../../../lib/components/auth/auth-message-screen.svelte';
  import { authLandingPath } from '../../../lib/navigation/routes';
  import { applyAuthEvent, replaceRoute } from '../../../lib/platform/app-navigation';

  const flow = useAuthFlow();
  // Keep the last rendered message while retry clears flow state so the transition captures it.
  let lastMessage = $state<MessageState>();
  const message = $derived(flow.message ?? lastMessage);

  $effect(() => {
    if (flow.message !== undefined) {
      lastMessage = flow.message;
    }
  });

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
