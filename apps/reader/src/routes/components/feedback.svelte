<script lang="ts">
  import Banner from '../../lib/components/ui/banner.svelte';
  import NewArticlesPill from '../../lib/components/ui/new-articles-pill.svelte';
  import Snackbar from '../../lib/components/ui/snackbar.svelte';
  import StatusNote from '../../lib/components/ui/status-note.svelte';
</script>

<section class="flex flex-col gap-3">
  <h2 class="font-reading text-title-topbar text-text-primary">Banners and status</h2>
  <Banner
    message="Offline — showing saved articles. Changes will sync when you're back online."
    variant="offline"
  />
  <Banner
    actionLabel="Try again"
    message="Couldn't refresh. Showing saved articles."
    variant="error"
  />
  <Banner
    actionLabel="Dismiss"
    message="Swipe left to dismiss, right to read later — or use the buttons and card menu."
    variant="info"
  />
  <div class="flex justify-center pt-2">
    <NewArticlesPill />
  </div>
  <StatusNote message="Refreshing…" />
</section>

<section class="flex flex-col gap-3 pb-8">
  <h2 class="font-reading text-title-topbar text-text-primary">Snackbars</h2>
  <Snackbar
    actionLabel="Undo"
    class="relative bottom-auto left-auto w-full max-w-none translate-x-0"
    icon="restore"
    message="Restored"
  />
  <Snackbar
    class="relative bottom-auto left-auto w-full max-w-none translate-x-0"
    message="Feed limit updated"
  />
</section>
