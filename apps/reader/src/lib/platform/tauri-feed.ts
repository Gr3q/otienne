import { invoke } from '@tauri-apps/api/core';
import type { FeedListQuery, FeedPlatform } from '../feed/feed-types';
import { toFeedCallError } from '../feed/feed-errors';
import { parseFeedError, parsePage, parseSources } from './tauri-feed-codec';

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

const callVoid = async (command: () => Promise<unknown>): Promise<void> => {
  try {
    await command();
  } catch (error) {
    throw parseFeedError(error);
  }
};

const createTauriFeedPlatform = (): FeedPlatform => ({
  ensureInitialSnapshot: () => callVoid(() => invoke<unknown>('feed_ensure_initial_snapshot')),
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
  refresh: () => callVoid(() => invoke<unknown>('feed_refresh')),
});

export { createTauriFeedPlatform };
