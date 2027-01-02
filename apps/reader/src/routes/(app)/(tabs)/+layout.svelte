<script lang="ts">
  import { page } from '$app/state';
  import { onMount } from 'svelte';
  import { useAuthFlow } from '../../../lib/auth/auth-flow-context';
  import { identityInitial } from '../../../lib/auth/display';
  import type { Session } from '../../../lib/auth/types';
  import BottomNav from '../../../lib/components/blocks/bottom-nav.svelte';
  import TopBar from '../../../lib/components/blocks/top-bar.svelte';
  import { i18n } from '../../../lib/i18n';
  import { authLandingPath, readerTabForPath } from '../../../lib/navigation/routes';
  import {
    applyTabNavigation,
    openOverlay,
    replaceRoute,
  } from '../../../lib/platform/app-navigation';

  const TAB_TITLE_KEYS = {
    favourites: 'nav.favourites',
    feed: 'nav.feed',
    later: 'nav.later',
  } as const;

  let { children } = $props();

  const flow = useAuthFlow();
  const activeSession = $derived(flow.snapshot.activeSession);
  // Keep the last rendered reader shell while sign-out clears the session so the transition captures it.
  let lastSession = $state<Session>();
  const session = $derived(activeSession ?? lastSession);
  const tab = $derived(readerTabForPath(page.url.pathname) ?? 'feed');

  $effect(() => {
    if (activeSession !== undefined) {
      lastSession = activeSession;
    }
  });

  onMount(() => {
    if (flow.snapshot.activeSession === undefined) {
      void replaceRoute(authLandingPath(flow.snapshot.accounts));
    }
  });
</script>

{#if session !== undefined}
  <TopBar
    accountInitial={identityInitial(session.identity, $i18n.t('topBar.accountInitialFallback'))}
    onaccount={() => {
      void openOverlay('account-menu');
    }}
    onShowReadChange={(next) => {
      flow.setShowRead(tab, next);
    }}
    showRead={flow.showReadByTab[tab]}
    title={$i18n.t(TAB_TITLE_KEYS[tab])}
  />
  <main
    class="flex-1 focus:outline-none focus-visible:shadow-[inset_0_0_0_var(--focus-ring-width)_var(--color-focus-ring)]"
    tabindex="-1"
  >
    {@render children()}
  </main>
  <BottomNav
    active={tab}
    onnavigate={(destination) => {
      void applyTabNavigation(tab, destination);
    }}
  />
{:else}
  <div class="flex-1"></div>
{/if}
