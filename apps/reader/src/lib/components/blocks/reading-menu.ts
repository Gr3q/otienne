import type { ActionMenuItem, ReadingState } from './types';

interface ReadingMenuLabels {
  readonly markRead: string;
  readonly markReadWithTitle: string;
  readonly markUnread: string;
  readonly markUnreadWithTitle: string;
}

interface ReadingMenuOptions {
  readonly readingState: ReadingState;
  readonly labels: ReadingMenuLabels;
  readonly onmarkRead?: (() => void) | undefined;
  readonly onmarkUnread?: (() => void) | undefined;
}

const readingMenuItems = (options: ReadingMenuOptions): ActionMenuItem[] => {
  const { readingState, labels, onmarkRead, onmarkUnread } = options;
  const items: ActionMenuItem[] = [];

  if (readingState !== 'read' && onmarkRead !== undefined) {
    items.push({
      ariaLabel: labels.markReadWithTitle,
      icon: 'check',
      label: labels.markRead,
      onselect: () => {
        onmarkRead();
      },
    });
  }

  if (readingState !== 'unread' && onmarkUnread !== undefined) {
    items.push({
      ariaLabel: labels.markUnreadWithTitle,
      icon: 'check',
      label: labels.markUnread,
      onselect: () => {
        onmarkUnread();
      },
    });
  }

  return items;
};

export { readingMenuItems };
export type { ReadingMenuLabels, ReadingMenuOptions };
