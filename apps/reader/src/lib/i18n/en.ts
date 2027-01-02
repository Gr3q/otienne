export const en = {
  accountMenu: {
    preferencesNote: 'Preferences are saved on this device.',
    signOut: 'Sign out',
    signOutDialog: {
      body: 'Your saved sign-in will be removed from this device. Your cached articles, settings, and reader state stay on this device and stay hidden until you sign in again.',
      cancel: 'Cancel',
      confirm: 'Sign out',
      pending: 'Signing out…',
      title: 'Sign out?',
    },
    signedIn: 'Signed in',
    switchAccount: 'Switch account',
    title: 'Account',
  },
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
  auth: {
    actions: {
      allowLocalNetwork: 'Allow local network',
      backToAccounts: 'Back to accounts',
      changeServer: 'Change server',
      openSettings: 'Open settings',
      tryAgain: 'Try again',
    },
    connect: {
      connect: 'Continue',
      connecting: 'Connecting…',
      copy: 'Choose your reader service.',
      dataLocation: {
        local: 'Everything is stored locally on this device.',
        mixed:
          'Feeds, articles, and read state stay on your server. Reading progress, read later, dismissed articles, and settings stay on this device and can be exported. Works without FreshRSS extensions.',
        server: 'Everything is stored on your server.',
      },
      placeholder: 'https://…',
      serverHelp: 'The address you use to open your reader.',
      serverLabel: 'Server address',
      serviceLabel: 'Service',
      servicePlaceholder: 'Select a service',
      serviceValue: 'GReader',
      title: 'Connect to your reader',
    },
    credentials: {
      backToServer: 'Change server',
      copy: 'Enter your reader account details to continue.',
      submit: 'Sign in',
      submitting: 'Signing in…',
      title: 'Sign in to your reader',
    },
    errors: {
      accountUnavailable: {
        copy: "Your sign-in worked, but this account isn't enabled for this reader. Contact your administrator to get access.",
        title: "Access isn't set up for this account",
      },
      cancelled: {
        copy: "You can try again whenever you're ready.",
        title: "Sign-in wasn't completed",
      },
      internal: {
        copy: "Try again. If it keeps happening, check your reader's address.",
        title: 'Something went wrong',
      },
      invalidCredentials:
        "That username or password didn't work. Check your details and try again.",
      invalidLocalUsername: 'Enter a username to continue.',
      mfaTimeout: {
        copy: "Try again whenever you're ready.",
        title: 'Sign-in timed out',
      },
      missingAuthExtension: {
        copy: 'You need the ClientAuth extension to be able to log in to FreshRSS. Install and enable it on your FreshRSS server, then try again.',
        title: 'FreshRSS sign-in extension needed',
      },
      missingServiceExtension: {
        copy: 'You need the CalmColumn FreshRSS extension to use the native FreshRSS service. Install and enable it on your FreshRSS server, then try again.',
        title: 'FreshRSS extension needed',
      },
      networkFailure: {
        copy: 'Check your connection and try again.',
        title: 'Connection interrupted',
      },
      optionsChanged: {
        copy: 'Connect to your reader again to continue.',
        title: 'Sign-in options changed',
      },
      sessionExpired: {
        copy: 'Sign in again to continue where you left off.',
        title: 'Your session expired',
      },
      unauthorized: {
        copy: "This account isn't enabled for this reader. Contact your administrator to get access.",
        title: "Access isn't set up for this account",
      },
      unreachable: {
        copy: 'Check the server address and your connection, then try again.',
        title: "Couldn't reach your reader",
      },
      unsupported: {
        copy: "This version of CalmColumn can't connect to that reader.",
        title: "This reader isn't supported",
      },
    },
    localNetwork: {
      requestCopy:
        'Check the server address and your connection. If your reader is on your local network, allow local network access for CalmColumn.',
      settingsCopy:
        'Check the server address and your connection. If your reader is on your local network, allow local network access for CalmColumn in settings.',
    },
    redirect: {
      cancel: 'Cancel',
      copy: "Taking you to your reader's sign-in. You'll come straight back here.",
      openBrowser: 'Open browser',
      title: 'Signing you in…',
    },
    removeAccount: {
      body: "Your saved sign-in, local articles, settings, reader state, and connection for this account will be removed from this device. Other accounts stay. This can't be undone.",
      cancel: 'Cancel',
      confirm: 'Remove account',
      removing: 'Removing…',
      title: 'Remove account?',
    },
    savedAccounts: {
      addAnother: 'Add another account',
      back: 'Back',
      copy: 'Switch to a saved account or add another.',
      current: 'Current',
      note: 'Saved accounts stay on this device.',
      remove: 'Remove',
      removeWithAccount: 'Remove account: {{name}}',
      selecting: 'Signing in…',
      signInNeeded: 'Sign in needed',
      title: 'Choose an account',
    },
    services: {
      freshrssExtension: {
        label: 'FreshRSS (extension)',
      },
      freshrssGreader: {
        apiPasswordHelp: 'Enable API access in your FreshRSS profile and use its API password.',
        label: 'FreshRSS (GReader)',
      },
      local: {
        label: 'On this device',
      },
    },
    sessionExpired: {
      notNow: 'Not now',
      signIn: 'Sign in',
    },
  },
  card: {
    inProgress: 'In progress',
    read: 'Read',
    unread: 'Unread',
  },
  cardList: {
    actions: {
      goToFeed: 'Go to Feed',
      openFeedControls: 'Open Feed controls',
      viewFeedControls: 'View Feed controls',
    },
    backToTop: 'Back to top',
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
      },
    },
    error: {
      copy: 'Check your connection and try again.',
      heading: "Couldn't load your feed.",
    },
    loadMore: {
      error: "Couldn't load more.",
    },
    pull: {
      pull: 'Pull to refresh',
      release: 'Release to refresh',
    },
    refresh: {
      loading: 'Refreshing…',
      upToDate: 'Up to date',
    },
    sections: {
      readLater: 'Read later',
    },
    title: {
      dismissed: 'Dismissed',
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
    refreshing: 'Refreshing…',
  },
} as const;
