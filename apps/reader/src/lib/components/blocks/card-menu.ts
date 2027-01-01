import { readingMenuItems } from './reading-menu';
import type { ReadingMenuLabels } from './reading-menu';
import type { ActionMenuItem, ReadingState } from './types';

interface CardMenuLabels extends ReadingMenuLabels {
  readonly dismiss: string;
  readonly dismissWithTitle: string;
  readonly readLater: string;
  readonly readLaterWithTitle: string;
  readonly removeFromLater: string;
  readonly removeFromLaterWithTitle: string;
  readonly restore: string;
  readonly restoreWithTitle: string;
  readonly star: string;
  readonly starWithTitle: string;
  readonly unstar: string;
  readonly unstarWithTitle: string;
}

interface CardMenuOptions {
  readonly readLater: boolean;
  readonly starred: boolean;
  readonly showRestore: boolean;
  readonly readingState: ReadingState;
  readonly labels: CardMenuLabels;
  readonly ontoggleReadLater?: (() => void) | undefined;
  readonly ontoggleStar?: (() => void) | undefined;
  readonly ondismiss?: (() => void) | undefined;
  readonly onrestore?: (() => void) | undefined;
  readonly onmarkRead?: (() => void) | undefined;
  readonly onmarkUnread?: (() => void) | undefined;
}

const readLaterMenuItem = (options: Readonly<CardMenuOptions>): ActionMenuItem | undefined => {
  const { labels, ontoggleReadLater, readLater } = options;

  if (ontoggleReadLater === undefined) {
    return undefined;
  }

  return {
    ariaLabel: readLater ? labels.removeFromLaterWithTitle : labels.readLaterWithTitle,
    icon: 'bookmark',
    label: readLater ? labels.removeFromLater : labels.readLater,
    onselect: () => {
      ontoggleReadLater();
    },
  };
};

const starMenuItem = (options: Readonly<CardMenuOptions>): ActionMenuItem | undefined => {
  const { labels, ontoggleStar, starred } = options;

  if (ontoggleStar === undefined) {
    return undefined;
  }

  return {
    ariaLabel: starred ? labels.unstarWithTitle : labels.starWithTitle,
    icon: 'star',
    label: starred ? labels.unstar : labels.star,
    onselect: () => {
      ontoggleStar();
    },
  };
};

const dismissMenuItem = (options: Readonly<CardMenuOptions>): ActionMenuItem | undefined => {
  const { labels, ondismiss, onrestore, showRestore } = options;

  if (showRestore ? onrestore === undefined : ondismiss === undefined) {
    return undefined;
  }

  return {
    ariaLabel: showRestore ? labels.restoreWithTitle : labels.dismissWithTitle,
    icon: showRestore ? 'restore' : 'dismissed',
    label: showRestore ? labels.restore : labels.dismiss,
    onselect: () => {
      if (showRestore) {
        onrestore?.();
        return;
      }

      ondismiss?.();
    },
  };
};

const cardMenuItems = (options: Readonly<CardMenuOptions>): ActionMenuItem[] => {
  const items: ActionMenuItem[] = [];

  for (const item of [
    readLaterMenuItem(options),
    starMenuItem(options),
    dismissMenuItem(options),
  ]) {
    if (item !== undefined) {
      items.push(item);
    }
  }

  items.push(
    ...readingMenuItems({
      labels: options.labels,
      onmarkRead: options.onmarkRead,
      onmarkUnread: options.onmarkUnread,
      readingState: options.readingState,
    }),
  );

  return items;
};

export { cardMenuItems };
export type { CardMenuLabels, CardMenuOptions };
