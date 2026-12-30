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

  const markReadItem: ActionMenuItem = {
    ariaLabel: labels.markReadWithTitle,
    icon: 'check',
    label: labels.markRead,
    onselect: () => {
      onmarkRead?.();
    },
  };

  const markUnreadItem: ActionMenuItem = {
    ariaLabel: labels.markUnreadWithTitle,
    icon: 'check',
    label: labels.markUnread,
    onselect: () => {
      onmarkUnread?.();
    },
  };

  if (readingState === 'read') {
    return [markUnreadItem];
  }

  if (readingState === 'in-progress') {
    return [markReadItem, markUnreadItem];
  }

  return [markReadItem];
};

export { readingMenuItems };
export type { ReadingMenuLabels, ReadingMenuOptions };
