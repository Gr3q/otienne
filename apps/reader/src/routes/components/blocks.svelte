<script lang="ts">
  import BottomNav from '../../lib/components/blocks/bottom-nav.svelte';
  import Card from '../../lib/components/blocks/card.svelte';
  import CardList from '../../lib/components/blocks/card-list.svelte';
  import Dialog from '../../lib/components/blocks/dialog.svelte';
  import ReaderContent from '../../lib/components/blocks/reader-content.svelte';
  import Sheet from '../../lib/components/blocks/sheet.svelte';
  import TopBar from '../../lib/components/blocks/top-bar.svelte';
  import type {
    ArticleCardData,
    DialogAction,
    ReaderArticleData,
  } from '../../lib/components/blocks/types';

  const unreadCard: ArticleCardData = {
    excerpt: 'What changes when we design a place for attention instead of engagement?',
    id: 'unread',
    publishedLabel: '2h ago',
    readLater: false,
    readingState: 'unread',
    sourceName: 'Field Notes',
    starred: false,
    title: 'The quiet architecture of a reading room',
  };

  const progressCard: ArticleCardData = {
    excerpt: 'Personal archives, webrings, and the slow return of websites that belong to someone.',
    id: 'progress',
    progress: 0.38,
    publishedLabel: '5h ago',
    readLater: false,
    readingMeta: '6 min · 1.2k words',
    readingState: 'in-progress',
    sourceName: 'The Quiet Web',
    starred: true,
    title: 'Small sites, long memories',
  };

  const readCard: ArticleCardData = {
    excerpt:
      'Notes on returning to books at different ages, and finding a different reader waiting.',
    id: 'read',
    publishedLabel: 'Mon',
    readLater: true,
    readingState: 'read',
    sourceName: 'Field Notes',
    starred: false,
    title: 'On rereading',
  };

  const dismissedCard: ArticleCardData = {
    dismissed: true,
    id: 'dismissed',
    publishedLabel: '5h ago',
    readLater: true,
    readingState: 'in-progress',
    sourceName: 'The Quiet Web',
    starred: true,
    title: 'Small sites, long memories',
  };

  const readerArticle: ReaderArticleData = {
    progress: 0.62,
    publishedLabel: '12 March 2026',
    readLater: false,
    readingMeta: '6 min · 1,240 words',
    readingState: 'in-progress',
    resumed: true,
    sourceName: 'Field Notes',
    starred: false,
    title: 'The quiet architecture of a reading room',
  };

  const sessionActions: readonly DialogAction[] = [
    { label: 'Not now', variant: 'ghost' },
    { label: 'Sign in', variant: 'primary' },
  ];

  const signOutActions: readonly DialogAction[] = [
    { label: 'Keep me signed in', variant: 'ghost' },
    { label: 'Sign out anyway', variant: 'primary' },
  ];

  const noop = () => 0;
</script>

<section class="flex flex-col gap-3">
  <h2 class="font-reading text-title-topbar text-text-primary">Cards</h2>
  <div class="flex flex-col gap-2.5">
    <Card card={unreadCard} />
    <Card card={progressCard} />
    <Card card={readCard} />
    <Card card={dismissedCard} />
  </div>
</section>

<section class="flex flex-col gap-3">
  <h2 class="font-reading text-title-topbar text-text-primary">Top bar and bottom nav</h2>
  <div class="overflow-hidden rounded-card border border-border-default">
    <TopBar
      accountInitial="M"
      onaccount={noop}
      oncontrols={noop}
      onrefresh={noop}
      showRead={false}
      title="Feed"
    />
  </div>
  <div class="overflow-hidden rounded-card border border-border-default">
    <TopBar
      controlsLabel="Source controls"
      onback={noop}
      oncontrols={noop}
      onrefresh={noop}
      refreshing
      showRead
      title="The Quiet Web"
    />
  </div>
  <div class="overflow-hidden rounded-card border border-border-default">
    <BottomNav active="later" onnavigate={noop} />
  </div>
</section>

<section class="flex flex-col gap-3">
  <h2 class="font-reading text-title-topbar text-text-primary">Card list</h2>
  <div
    class="relative flex h-150 flex-col overflow-hidden rounded-card border border-border-default bg-background-screen"
  >
    <CardList
      activeTab="feed"
      banner={{ variant: 'offline' }}
      cards={[unreadCard, progressCard]}
      context="feed"
      onaccount={noop}
      oncontrols={noop}
      onnavigate={noop}
      onrefresh={noop}
      onshownewarticles={noop}
      showNewArticles
      showRead={false}
      snackbar={{ actionLabel: 'Undo', message: 'Dismissed', onaction: noop }}
    />
  </div>
  <div
    class="relative flex h-150 flex-col overflow-hidden rounded-card border border-border-default bg-background-screen"
  >
    <CardList
      activeTab="later"
      cards={[readCard, progressCard]}
      context="later"
      onaccount={noop}
      oncontrols={noop}
      onnavigate={noop}
      showRead
    />
  </div>
  <div
    class="relative flex h-110 flex-col overflow-hidden rounded-card border border-border-default bg-background-screen"
  >
    <CardList activeTab="feed" context="feed" onShowReadChange={noop} showRead={false} />
  </div>
  <div
    class="relative flex h-150 flex-col overflow-hidden rounded-card border border-border-default bg-background-screen"
  >
    <CardList activeTab="feed" context="feed" status="loading" />
  </div>
</section>

<section class="flex flex-col gap-3">
  <h2 class="font-reading text-title-topbar text-text-primary">Sheets</h2>
  <div
    class="relative h-150 overflow-hidden rounded-card border border-border-default bg-background-screen"
  >
    <Sheet onclose={noop} open title="Feed controls">
      <div class="flex flex-col gap-4 pb-2">
        <div class="flex flex-col gap-1.5">
          <span
            class="font-ui text-[10px] font-extrabold tracking-[0.07em] text-text-muted uppercase"
          >
            Reading
          </span>
          <p class="font-ui text-body-ui text-text-control">Show read</p>
          <p class="font-ui text-meta text-text-muted">
            Off hides finished articles. Unread and in-progress articles stay visible.
          </p>
        </div>
        <div class="flex flex-col gap-1.5">
          <span
            class="font-ui text-[10px] font-extrabold tracking-[0.07em] text-text-muted uppercase"
          >
            Each feed
          </span>
          <p class="font-ui text-body-ui text-text-control">Newest per feed · First 5</p>
          <p class="font-ui text-meta text-text-muted">
            Limits how many of the newest eligible articles each source adds to Feed.
          </p>
        </div>
        <p class="font-ui text-meta font-bold text-accent-caution-text">
          Reset presentation settings
        </p>
      </div>
    </Sheet>
  </div>
</section>

<section class="flex flex-col gap-3">
  <h2 class="font-reading text-title-topbar text-text-primary">Dialogs</h2>
  <div
    class="relative h-80 overflow-hidden rounded-card border border-border-default bg-background-screen"
  >
    <Dialog actions={sessionActions} oncancel={noop} open title="Your session expired">
      Sign in again to continue where you left off. Your current place is saved.
    </Dialog>
  </div>
  <div
    class="relative h-110 overflow-hidden rounded-card border border-border-default bg-background-screen"
  >
    <Dialog actions={signOutActions} oncancel={noop} open title="Sign out?">
      Cached articles, settings, credentials, and this device's connection to your reader will be
      removed. You'll need to connect and sign in again to read.
    </Dialog>
  </div>
</section>

<section class="flex flex-col gap-3">
  <h2 class="font-reading text-title-topbar text-text-primary">Reader content</h2>
  <div
    class="relative flex h-160 flex-col overflow-hidden rounded-card border border-border-default bg-background-screen"
  >
    <ReaderContent article={readerArticle} onopenoriginal={noop} onretry={noop}>
      {#snippet body()}
        <p>
          A reading room does not hurry you. It sets a lamp where you can find it, keeps the chair
          where you left it, and lets the page stay still.
        </p>
        <h2>Light from the side, not above</h2>
        <p>
          The best feeds do the same: quiet surfaces, a clear place for the thing you came for, and
          no scoreboard counting what you missed.
        </p>
      {/snippet}
    </ReaderContent>
  </div>
</section>
