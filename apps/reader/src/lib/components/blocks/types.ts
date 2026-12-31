import type { IconName } from '../ui/icons';

type ReadingState = 'unread' | 'in-progress' | 'read';

type NavDestination = 'feed' | 'later' | 'favourites';

type CardListContext = 'feed' | 'favourites' | 'later' | 'dismissed' | 'source';

type CardListStatus = 'ready' | 'loading' | 'restoring' | 'error';

type CardListEmptyKind =
  | 'feed-caught-up'
  | 'feed-no-articles'
  | 'feed-no-sources'
  | 'feed-no-sources-included'
  | 'feed-waiting'
  | 'favourites-empty'
  | 'later-empty'
  | 'dismissed-empty'
  | 'source-empty';

type CardListEmptyAction = 'show-read' | 'refresh' | 'feed-controls' | 'go-to-feed' | 'back';

type CardListBanner =
  | { variant: 'offline' }
  | { variant: 'refresh-error'; onretry?: () => void }
  | { variant: 'info'; message: string; actionLabel?: string; onaction?: () => void };

interface CardListSnackbar {
  message: string;
  actionLabel?: string;
  icon?: IconName;
  onaction?: () => void;
  ondismiss?: () => void;
}

interface ArticleCardData {
  id: string;
  sourceName: string;
  sourceInitial?: string;
  faviconUrl?: string;
  publishedLabel: string;
  title: string;
  excerpt?: string;
  readingState: ReadingState;
  progress?: number;
  progressVisible?: boolean;
  readLater: boolean;
  starred: boolean;
  dismissed?: boolean;
  readingMeta?: string;
}

type ReaderContentStatus = 'ready' | 'loading' | 'offline-unavailable' | 'error';

interface ReaderArticleData {
  title: string;
  sourceName: string;
  sourceInitial?: string;
  faviconUrl?: string;
  publishedLabel: string;
  readingMeta?: string;
  readingState: ReadingState;
  progress?: number;
  showProgress?: boolean;
  resumed?: boolean;
  readLater: boolean;
  starred: boolean;
}

interface ActionMenuItem {
  label: string;
  ariaLabel?: string;
  icon?: IconName;
  onselect: () => void;
}

interface DialogAction {
  label: string;
  variant?: 'primary' | 'secondary' | 'ghost' | 'soft' | 'attention';
  pending?: boolean;
  disabled?: boolean;
  onclick?: () => void;
}

export type {
  ActionMenuItem,
  ArticleCardData,
  CardListBanner,
  CardListContext,
  CardListEmptyAction,
  CardListEmptyKind,
  CardListSnackbar,
  CardListStatus,
  DialogAction,
  NavDestination,
  ReaderArticleData,
  ReaderContentStatus,
  ReadingState,
};
