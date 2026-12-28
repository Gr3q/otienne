<script lang="ts">
  import Button from '../../lib/components/ui/button.svelte';
  import ChoiceGroup from '../../lib/components/ui/choice-group.svelte';
  import IconButton from '../../lib/components/ui/icon-button.svelte';
  import SearchField from '../../lib/components/ui/search-field.svelte';
  import SelectRow from '../../lib/components/ui/select-row.svelte';
  import Switch from '../../lib/components/ui/switch.svelte';
  import TextField from '../../lib/components/ui/text-field.svelte';
  import TogglePill from '../../lib/components/ui/toggle-pill.svelte';

  const limitOptions = [
      { description: 'Show every article from each source.', label: 'All', value: 'all' },
      { description: 'The newest 5 from each source.', label: 'First 5', value: '5' },
      { description: 'Choose a number from 1 to 100.', label: 'Custom…', value: 'custom' },
    ],
    presetOptions = [
      { label: 'Compact', value: 'compact' },
      { label: 'Open', value: 'open' },
      { label: 'Relaxed', value: 'relaxed' },
    ],
    readingOptions = [
      { description: 'Follows the device setting.', label: 'System', value: 'system' },
      { description: 'Always light.', label: 'Light', value: 'light' },
      { description: 'Always dark.', label: 'Dark', value: 'dark' },
    ];

  let density = $state('open'),
    includeInFeed = $state(true),
    limit = $state('all'),
    readPill = $state(false),
    readingPreset = $state('system'),
    searchQuery = $state(''),
    serverAddress = $state(''),
    showRead = $state(false);
</script>

<section class="flex flex-col gap-3">
  <h2 class="font-reading text-title-topbar text-text-primary">Buttons</h2>
  <div class="flex flex-wrap items-start gap-2">
    <Button>Continue</Button>
    <Button variant="secondary">Cancel</Button>
    <Button variant="ghost">Skip for now</Button>
    <Button variant="soft">Add another feed</Button>
    <Button variant="attention">Add your first feed</Button>
  </div>
  <div class="flex flex-wrap items-center gap-2">
    <Button size="small" variant="secondary">Change</Button>
    <Button disabled>Continue</Button>
    <Button pending>Signing in…</Button>
  </div>
  <div class="flex w-[240px] flex-col gap-2.5">
    <Button fullWidth>Refresh</Button>
    <Button fullWidth variant="ghost">Feed controls</Button>
  </div>
</section>

<section class="flex flex-col gap-3">
  <h2 class="font-reading text-title-topbar text-text-primary">Icon buttons</h2>
  <div class="flex flex-wrap items-center gap-2">
    <IconButton icon="refresh" label="Refresh articles" />
    <IconButton appearance="subtle" icon="sliders" label="Feed controls" />
    <IconButton icon="back" label="Back" />
    <IconButton icon="star" label="Unstar article" selected />
    <IconButton icon="bookmark" label="Remove from Later" selected />
    <IconButton disabled icon="refresh" label="Refresh" />
    <IconButton icon="refresh" label="Refreshing" pending />
  </div>
</section>

<section class="flex flex-col gap-3">
  <h2 class="font-reading text-title-topbar text-text-primary">Inputs</h2>
  <TextField
    bind:value={serverAddress}
    helper="The address you use to open your reader."
    label="Server address"
    placeholder="https://…"
  />
  <TextField
    error="That doesn't look like a web address."
    label="Server address"
    value="reader.example"
  />
  <TextField label="Password" type="password" value="secret" />
  <TextField
    error="Enter a whole number from 1 to 100, or choose All."
    inputmode="numeric"
    label="Articles per source"
    value="150"
  />
  <TextField disabled label="Server address" value="https://reader.example" />
  <SearchField bind:value={searchQuery} label="Find a source" />
  <SelectRow summary="First 5" value="Use default" />
</section>

<section class="flex flex-col gap-3">
  <h2 class="font-reading text-title-topbar text-text-primary">Switches</h2>
  <Switch
    bind:checked={showRead}
    helper="Off hides finished articles. Unread and in-progress articles stay visible."
    label="Show read"
  />
  <Switch
    bind:checked={includeInFeed}
    helper="When off, this source's articles won't appear in Feed."
    label="Include in Feed"
  />
  <div class="flex flex-wrap items-center gap-2">
    <TogglePill bind:checked={readPill} label="Show read" />
    <TogglePill checked label="Show read" disabled />
  </div>
</section>

<section class="flex flex-col gap-4">
  <h2 class="font-reading text-title-topbar text-text-primary">Choices</h2>
  <ChoiceGroup bind:value={limit} label="Newest per feed" options={limitOptions} />
  <ChoiceGroup
    bind:value={density}
    label="Reading density"
    options={presetOptions}
    variant="pill"
  />
  <ChoiceGroup
    bind:value={readingPreset}
    label="Reading preset"
    options={readingOptions}
    variant="radio"
  />
</section>
