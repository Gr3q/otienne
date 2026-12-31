<script lang="ts">
  import CardList from '../../../lib/components/blocks/card-list.svelte';
  import type { CardListEmptyAction } from '../../../lib/components/blocks/types';
  import { applyTabNavigation } from '../../../lib/platform/app-navigation';

  interface Props {
    tab: 'later' | 'favourites';
  }

  let { tab }: Props = $props();

  const handleEmptyAction = (action: CardListEmptyAction): void => {
    if (action === 'go-to-feed') {
      void applyTabNavigation(tab, 'feed');
    }
  };
</script>

<CardList activeTab={tab} chrome={false} context={tab} onemptyaction={handleEmptyAction} />
