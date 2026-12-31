<script lang="ts">
  import { onMount } from 'svelte';
  import { useAuthFlow } from '../../../lib/auth/auth-flow-context';
  import { authLandingPath } from '../../../lib/navigation/routes';
  import { replaceRoute } from '../../../lib/platform/app-navigation';

  let { children } = $props();

  const flow = useAuthFlow();
  const activeSession = $derived(flow.snapshot.activeSession);

  onMount(() => {
    if (flow.snapshot.activeSession === undefined) {
      void replaceRoute(authLandingPath(flow.snapshot.accounts));
    }
  });
</script>

{#if activeSession !== undefined}
  <main class="flex min-h-0 flex-1 flex-col">{@render children()}</main>
{:else}
  <div class="flex-1"></div>
{/if}
