import { invoke } from '@tauri-apps/api/core';
import type { FeedListQuery, FeedPlatform } from '../feed/feed-types';
import { toFeedCallError } from '../feed/feed-errors';
import { parsePage, parseRefreshOutcome, parseSources } from './tauri-feed-codec';

const call = async <Parsed>(
  operation: () => Promise<unknown>,
  parse: (value: unknown) => Parsed,
): Promise<Parsed> => {
  try {
    return parse(await operation());
  } catch (error) {
    throw toFeedCallError(error);
  }
};

const createTauriFeedPlatform = (): FeedPlatform => ({
  ensureInitialSnapshot: () =>
    call(() => invoke<unknown>('feed_ensure_initial_snapshot'), parseRefreshOutcome),
  getArticles: (query: Readonly<FeedListQuery>) =>
    call(
      () =>
        invoke<unknown>('feed_list', {
          showRead: query.showRead,
          ...(query.cursor === undefined ? {} : { cursor: query.cursor }),
          ...(query.limit === undefined ? {} : { limit: query.limit }),
        }),
      parsePage,
    ),
  getSources: () => call(() => invoke<unknown>('feed_list_sources'), parseSources),
  refresh: () => call(() => invoke<unknown>('feed_refresh'), parseRefreshOutcome),
});

export { createTauriFeedPlatform };
