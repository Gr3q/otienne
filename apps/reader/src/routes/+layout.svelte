<script lang="ts">
  import '../app.css';
  import { i18n } from '../lib/i18n';

  let { children } = $props();

  $effect(() => {
    document.documentElement.lang = $i18n.resolvedLanguage ?? 'en';
    document.documentElement.dir = $i18n.dir();
  });
</script>

{@render children()}
