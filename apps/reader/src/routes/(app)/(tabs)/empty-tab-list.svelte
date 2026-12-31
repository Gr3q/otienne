<script lang="ts">
  import { identityInitial } from '../../../lib/auth/display';
  import CardList from '../../../lib/components/blocks/card-list.svelte';
  import type { CardListEmptyAction } from '../../../lib/components/blocks/types';
  import { useAuthFlow } from '../../../lib/auth/auth-flow-context';
  import { i18n } from '../../../lib/i18n';
  import { applyTabNavigation, openOverlay } from '../../../lib/platform/app-navigation';

  interface Props {
    tab: 'later' | 'favourites';
  }

  let { tab }: Props = $props();

  const flow = useAuthFlow();
  const activeSession = $derived(flow.snapshot.activeSession);

  const accountInitial = $derived(
    activeSession === undefined
      ? undefined
      : identityInitial(activeSession.identity, $i18n.t('topBar.accountInitialFallback')),
  );

  const handleEmptyAction = (action: CardListEmptyAction): void => {
    if (action === 'go-to-feed') {
      void applyTabNavigation(tab, 'feed');
    }
  };
</script>

{#if activeSession !== undefined}
  <CardList
    {accountInitial}
    activeTab={tab}
    context={tab}
    onaccount={() => {
      void openOverlay('account-menu');
    }}
    onemptyaction={handleEmptyAction}
    onnavigate={(destination) => {
      void applyTabNavigation(tab, destination);
    }}
    onShowReadChange={(next) => {
      flow.setShowRead(tab, next);
    }}
    showRead={flow.showReadByTab[tab]}
  />
{/if}
