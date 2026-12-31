import { number, object, string } from 'zod';

interface FeedViewState {
  readonly anchorArticleId?: string | undefined;
  readonly loadedCount: number;
  readonly scrollTop: number;
}

const feedViewStateSchema = object({
  anchorArticleId: string().min(1).optional(),
  loadedCount: number().int().min(0),
  scrollTop: number().min(0),
}).readonly();

const DEFAULT_FEED_VIEW_STATE: FeedViewState = {
  loadedCount: 0,
  scrollTop: 0,
};

const parseFeedViewState = (value: unknown): FeedViewState => {
  const parsed = feedViewStateSchema.safeParse(value);

  if (!parsed.success) {
    return DEFAULT_FEED_VIEW_STATE;
  }

  return parsed.data;
};

export { DEFAULT_FEED_VIEW_STATE, parseFeedViewState };

export type { FeedViewState };
