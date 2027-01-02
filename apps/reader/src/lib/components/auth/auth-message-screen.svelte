<script lang="ts">
  import AuthScreen from './auth-screen.svelte';
  import Button from '../ui/button.svelte';

  interface MessageAction {
    label: string;
    variant?: 'primary' | 'ghost' | 'secondary';
    pending?: boolean;
    disabled?: boolean;
    onclick: () => void;
  }

  interface Props {
    title: string;
    titleId?: string | undefined;
    copy: string;
    actions?: readonly MessageAction[];
  }

  let { title, titleId, copy, actions = [] }: Props = $props();
</script>

<AuthScreen {copy} centered {title} {titleId}>
  {#if actions.length > 0}
    <div class="mt-3 flex w-full flex-col gap-2">
      {#each actions as action (action.label)}
        <Button
          disabled={action.disabled === true}
          fullWidth
          pending={action.pending === true}
          variant={action.variant ?? 'primary'}
          onclick={action.onclick}
        >
          {action.label}
        </Button>
      {/each}
    </div>
  {/if}
</AuthScreen>
