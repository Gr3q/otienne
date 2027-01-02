const CONTEXT_TITLE_KEYS = {
  dismissed: 'cardList.title.dismissed',
  favourites: 'nav.favourites',
  feed: 'nav.feed',
  later: 'nav.later',
  source: 'cardList.title.source',
} as const;

const EMPTY_KIND_BY_CONTEXT = {
  dismissed: 'dismissed-empty',
  favourites: 'favourites-empty',
  feed: 'feed-caught-up',
  later: 'later-empty',
  source: 'source-empty',
} as const;

const EMPTY_STATES = {
  'dismissed-empty': {
    actions: [{ action: 'go-to-feed', labelKey: 'cardList.actions.goToFeed', variant: 'primary' }],
    copyKey: 'cardList.empty.dismissed.copy',
    headingKey: 'cardList.empty.dismissed.heading',
    icon: 'dismissed',
  },
  'favourites-empty': {
    actions: [{ action: 'go-to-feed', labelKey: 'cardList.actions.goToFeed', variant: 'primary' }],
    copyKey: 'cardList.empty.favourites.copy',
    headingKey: 'cardList.empty.favourites.heading',
    icon: 'star',
  },
  'feed-caught-up': {
    actions: [{ action: 'show-read', labelKey: 'common.showRead', variant: 'primary' }],
    copyKey: 'cardList.empty.feedCaughtUp.copy',
    headingKey: 'cardList.empty.feedCaughtUp.heading',
    icon: 'book',
  },
  'feed-no-articles': {
    actions: [{ action: 'refresh', labelKey: 'common.refresh', variant: 'primary' }],
    copyKey: 'cardList.empty.feedNoArticles.copy',
    headingKey: 'cardList.empty.feedNoArticles.heading',
    icon: 'feed',
  },
  'feed-no-sources': {
    actions: [
      { action: 'refresh', labelKey: 'common.refresh', variant: 'primary' },
      { action: 'feed-controls', labelKey: 'common.feedControls', variant: 'ghost' },
    ],
    copyKey: 'cardList.empty.feedNoSources.copy',
    headingKey: 'cardList.empty.feedNoSources.heading',
    icon: 'feed',
  },
  'feed-no-sources-included': {
    actions: [
      {
        action: 'feed-controls',
        labelKey: 'cardList.actions.openFeedControls',
        variant: 'primary',
      },
    ],
    copyKey: 'cardList.empty.feedNoSourcesIncluded.copy',
    headingKey: 'cardList.empty.feedNoSourcesIncluded.heading',
    icon: 'sliders',
  },
  'feed-waiting': {
    actions: [
      { action: 'refresh', labelKey: 'common.refresh', variant: 'primary' },
      { action: 'feed-controls', labelKey: 'cardList.actions.viewFeedControls', variant: 'ghost' },
    ],
    copyKey: 'cardList.empty.feedWaiting.copy',
    headingKey: 'cardList.empty.feedWaiting.heading',
    icon: 'book',
  },
  'later-empty': {
    actions: [{ action: 'go-to-feed', labelKey: 'cardList.actions.goToFeed', variant: 'primary' }],
    copyKey: 'cardList.empty.later.copy',
    headingKey: 'cardList.empty.later.heading',
    icon: 'bookmark',
  },
  'source-empty': {
    actions: [
      { action: 'show-read', labelKey: 'common.showRead', variant: 'primary' },
      { action: 'back', labelKey: 'common.back', variant: 'ghost' },
    ],
    copyKey: 'cardList.empty.source.copy',
    headingKey: 'cardList.title.source',
    icon: 'feed',
  },
} as const;

const ESTIMATED_CARD_HEIGHT_PX = 148;
const SKELETON_CARD_COUNT = 3;

const arrivalViewportHeight = (measuredHeight: number | undefined): number => {
  if (measuredHeight !== undefined && measuredHeight > 0) {
    return measuredHeight;
  }

  return globalThis.innerHeight;
};

const cardArrivalMode = (
  newArticleIds: readonly string[],
  viewportHeight: number,
): 'crossfade' | 'none' | 'slide' => {
  if (newArticleIds.length === 0) {
    return 'none';
  }

  const visibleCards = Math.max(1, Math.floor(viewportHeight / ESTIMATED_CARD_HEIGHT_PX));
  return newArticleIds.length >= visibleCards ? 'crossfade' : 'slide';
};

const SKELETON_CARDS = Array.from({ length: SKELETON_CARD_COUNT }, (_value, index) => index);

export {
  arrivalViewportHeight,
  CONTEXT_TITLE_KEYS,
  EMPTY_KIND_BY_CONTEXT,
  EMPTY_STATES,
  ESTIMATED_CARD_HEIGHT_PX,
  SKELETON_CARDS,
  cardArrivalMode,
};
