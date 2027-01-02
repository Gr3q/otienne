<script lang="ts">
  import ChoiceGroup from '../../lib/components/ui/choice-group.svelte';
  import Blocks from './blocks.svelte';
  import Controls from './controls.svelte';
  import Feedback from './feedback.svelte';

  const themeOptions = [
    { label: 'System', value: 'system' },
    { label: 'Light', value: 'light' },
    { label: 'Dark', value: 'dark' },
  ];

  let theme = $state('system');

  $effect(() => {
    const root = document.documentElement;

    if (theme === 'system') {
      delete root.dataset.theme;
    } else {
      root.dataset.theme = theme;
    }

    return () => {
      delete root.dataset.theme;
    };
  });
</script>

<svelte:head>
  <title>Components — CalmColumn</title>
</svelte:head>

<main
  class="mx-auto flex min-h-dvh w-full max-w-107.5 flex-col gap-10 bg-background-screen px-4 py-6 font-ui text-text-primary"
>
  <header class="flex flex-col gap-5 border-b border-border-default pb-5">
    <div class="flex flex-col gap-1.5">
      <p class="font-ui text-meta font-[650] tracking-[0.08em] text-text-muted uppercase">
        Internal preview
      </p>
      <h1 class="font-reading text-title-topbar text-text-primary">Components</h1>
      <p class="font-ui text-meta text-text-muted">
        Design-system controls from the component catalogue. This route is not linked from the app.
      </p>
    </div>
    <ChoiceGroup
      label="Preview theme"
      onchange={(value) => {
        theme = value;
      }}
      options={themeOptions}
      value={theme}
      variant="pill"
    />
  </header>

  <Controls />
  <Feedback />
  <Blocks />
</main>
