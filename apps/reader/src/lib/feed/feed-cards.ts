import type { ArticleCardData } from '../components/blocks/types';
import type { FeedArticleSummary, FeedSource } from './feed-types';

const toArticleCardData = (
  article: Readonly<FeedArticleSummary>,
  sources: readonly Readonly<FeedSource>[],
): ArticleCardData => {
  const source = sources.find(({ sourceId }) => sourceId === article.sourceId);

  return {
    ...(article.excerpt === undefined ? {} : { excerpt: article.excerpt }),
    id: article.articleId,
    publishedAt: article.publishedAt,
    readLater: article.state.readLater,
    readingState:
      article.state.readingState === 'inProgress' ? 'in-progress' : article.state.readingState,
    sourceName: source?.title ?? article.sourceId,
    starred: article.state.starred,
    title: article.title,
  };
};

export { toArticleCardData };
