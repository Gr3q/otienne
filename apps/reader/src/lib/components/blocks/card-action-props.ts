import type { ArticleCardData } from './types';

interface CardActionCallbacks {
  readonly onopen?: ((card: Readonly<ArticleCardData>) => void) | undefined;
  readonly onsource?: ((card: Readonly<ArticleCardData>) => void) | undefined;
  readonly ontoggleStar?: ((card: Readonly<ArticleCardData>) => void) | undefined;
  readonly ontoggleReadLater?: ((card: Readonly<ArticleCardData>) => void) | undefined;
  readonly onmarkRead?: ((card: Readonly<ArticleCardData>) => void) | undefined;
  readonly onmarkUnread?: ((card: Readonly<ArticleCardData>) => void) | undefined;
  readonly ondismiss?: ((card: Readonly<ArticleCardData>) => void) | undefined;
  readonly onrestore?: ((card: Readonly<ArticleCardData>) => void) | undefined;
}

interface CardActionProps {
  onopen?: () => void;
  onsource?: () => void;
  ontoggleStar?: () => void;
  ontoggleReadLater?: () => void;
  onmarkRead?: () => void;
  onmarkUnread?: () => void;
  ondismiss?: () => void;
  onrestore?: () => void;
}

const cardActionProps = (
  callbacks: Readonly<CardActionCallbacks>,
  card: Readonly<ArticleCardData>,
): CardActionProps => ({
  ...(callbacks.onopen === undefined ? {} : { onopen: () => callbacks.onopen?.(card) }),
  ...(callbacks.onsource === undefined ? {} : { onsource: () => callbacks.onsource?.(card) }),
  ...(callbacks.ontoggleStar === undefined
    ? {}
    : { ontoggleStar: () => callbacks.ontoggleStar?.(card) }),
  ...(callbacks.ontoggleReadLater === undefined
    ? {}
    : { ontoggleReadLater: () => callbacks.ontoggleReadLater?.(card) }),
  ...(callbacks.onmarkRead === undefined ? {} : { onmarkRead: () => callbacks.onmarkRead?.(card) }),
  ...(callbacks.onmarkUnread === undefined
    ? {}
    : { onmarkUnread: () => callbacks.onmarkUnread?.(card) }),
  ...(callbacks.ondismiss === undefined ? {} : { ondismiss: () => callbacks.ondismiss?.(card) }),
  ...(callbacks.onrestore === undefined ? {} : { onrestore: () => callbacks.onrestore?.(card) }),
});

export { cardActionProps };
export type { CardActionCallbacks, CardActionProps };
