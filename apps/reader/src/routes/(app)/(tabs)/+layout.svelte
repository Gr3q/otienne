<script lang="ts">
  import { page } from '$app/state';
  import { onMount } from 'svelte';
  import { useAuthFlow } from '../../../lib/auth/auth-flow-context';
  import { identityInitial } from '../../../lib/auth/display';
  import BottomNav from '../../../lib/components/blocks/bottom-nav.svelte';
  import TopBar from '../../../lib/components/blocks/top-bar.svelte';
  import { i18n } from '../../../lib/i18n';
  import { authLandingPath, readerTabForPath } from '../../../lib/navigation/routes';
  import { provideTabToolbar, TabToolbar } from '../../../lib/navigation/tab-toolbar.svelte';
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
  const toolbar = new TabToolbar();
  provideTabToolbar(toolbar);

  const activeSession = $derived(flow.snapshot.activeSession);
  const tab = $derived(readerTabForPath(page.url.pathname) ?? 'feed');
  const controls = $derived(toolbar.controls);

  onMount(() => {
    if (flow.snapshot.activeSession === undefined) {
      void replaceRoute(authLandingPath(flow.snapshot.accounts));
    }
  });
</script>

{#if activeSession !== undefined}
  <TopBar
    accountInitial={identityInitial(
      activeSession.identity,
      $i18n.t('topBar.accountInitialFallback'),
    )}
    onaccount={() => {
      void openOverlay('account-menu');
    }}
    onrefresh={tab === 'feed'
      ? () => {
          controls?.onrefresh?.();
        }
      : undefined}
    onShowReadChange={(next) => {
      if (tab === 'feed' && controls?.onShowReadChange !== undefined) {
        controls.onShowReadChange(next);
        return;
      }

      flow.setShowRead(tab, next);
    }}
    refreshDisabled={tab === 'feed' ? (controls?.refreshDisabled ?? true) : false}
    refreshing={tab === 'feed' ? (controls?.refreshing ?? false) : false}
    showRead={flow.showReadByTab[tab]}
    showReadDisabled={tab === 'feed' ? (controls?.showReadDisabled ?? true) : false}
    title={$i18n.t(TAB_TITLE_KEYS[tab])}
  />
  <main class="flex min-h-0 flex-1 flex-col">{@render children()}</main>
  <BottomNav
    active={tab}
    onnavigate={(destination) => {
      void applyTabNavigation(tab, destination);
    }}
  />
{:else}
  <div class="flex-1"></div>
{/if}
