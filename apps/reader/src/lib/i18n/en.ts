export const en = {
  article: {
    dismiss: 'Dismiss',
    dismissWithTitle: 'Dismiss article: {{title}}',
    markRead: 'Mark as read',
    markReadWithTitle: 'Mark as read: {{title}}',
    markUnread: 'Mark as unread',
    markUnreadWithTitle: 'Mark as unread: {{title}}',
    more: 'More actions',
    openOriginal: 'Open original',
    openOriginalWithTitle: 'Open original: {{title}}',
    openSource: 'Open source view: {{source}}',
    readLater: 'Read later',
    readLaterWithTitle: 'Read later: {{title}}',
    removeFromLater: 'Remove from Later',
    removeFromLaterWithTitle: 'Remove from Later: {{title}}',
    restore: 'Restore',
    restoreWithTitle: 'Restore article: {{title}}',
    star: 'Star article',
    starMenu: 'Star',
    starWithTitle: 'Star article: {{title}}',
    unstar: 'Unstar article',
    unstarMenu: 'Unstar',
    unstarWithTitle: 'Unstar article: {{title}}',
  },
  card: {
    inProgress: 'In progress',
    read: 'Read',
    unread: 'Unread',
  },
  cardList: {
    actions: {
      back: 'Back',
      feedControls: 'Feed controls',
      goToFeed: 'Go to Feed',
      openFeedControls: 'Open Feed controls',
      refresh: 'Refresh',
      showRead: 'Show read',
      viewFeedControls: 'View Feed controls',
    },
    banner: {
      offline: "Offline — showing saved articles. Changes will sync when you're back online.",
      refreshError: "Couldn't refresh. Showing saved articles.",
    },
    empty: {
      dismissed: {
        copy: "Swipe left on a card you don't want to see again. You can always find it here.",
        heading: 'Nothing dismissed',
      },
      favourites: {
        copy: 'Tap the star on any card to keep something here.',
        heading: 'No favourites yet',
      },
      feedCaughtUp: {
        copy: "Nothing new right now. Take a break, or look back at what you've read.",
        heading: "You're all caught up",
      },
      feedNoArticles: {
        copy: 'When your feeds publish something, it will show up here.',
        heading: 'No articles yet',
      },
      feedNoSources: {
        copy: 'Feeds available to your account will appear here after you refresh.',
        heading: 'No sources yet',
      },
      feedNoSourcesIncluded: {
        copy: 'Turn a source back on in Feed controls to see its articles here.',
        heading: 'No sources are included in Feed',
      },
      feedWaiting: {
        copy: 'Nothing has arrived yet. New articles will show up here after you refresh.',
        heading: 'Your feed is ready',
      },
      later: {
        copy: 'Open an article to start it, or swipe right on a card to save it for later.',
        heading: 'Nothing in Later yet',
      },
      source: {
        copy: 'No articles from this source right now.',
        heading: 'Source',
      },
    },
    error: {
      copy: 'Check your connection and try again.',
      heading: "Couldn't load your feed.",
    },
    sections: {
      inProgress: 'In progress',
      readLater: 'Read later',
    },
    title: {
      dismissed: 'Dismissed',
      favourites: 'Favourites',
      feed: 'Feed',
      later: 'Later',
      source: 'Source',
    },
  },
  common: {
    back: 'Back',
    close: 'Close',
    feedControls: 'Feed controls',
    refresh: 'Refresh',
    retry: 'Retry',
    showRead: 'Show read',
    tryAgain: 'Try again',
  },
  nav: {
    favourites: 'Favourites',
    feed: 'Feed',
    later: 'Later',
    primary: 'Primary',
  },
  newArticlesPill: {
    label: 'New articles',
  },
  reader: {
    backWithTitle: 'Back from {{title}}',
    loadError: "This article couldn't be loaded.",
    offlineCached: "Offline — showing saved article. Changes will sync when you're back online.",
    resume: 'Resumed where you left off',
    showControls: 'Show reader controls',
    unavailable: "This article isn't available offline. Try again when you're connected.",
  },
  search: {
    placeholder: 'Find a source',
  },
  textField: {
    hidePassword: 'Hide password',
    showPassword: 'Show password',
  },
  topBar: {
    account: 'Account',
    accountInitialFallback: 'A',
    refreshArticles: 'Refresh articles',
    refreshing: 'Refreshing',
  },
} as const;
