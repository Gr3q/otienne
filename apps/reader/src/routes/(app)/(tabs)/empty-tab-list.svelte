<script lang="ts">
  import CardListContent from '../../../lib/components/blocks/card-list-content.svelte';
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

<CardListContent context={tab} onemptyaction={handleEmptyAction} />
