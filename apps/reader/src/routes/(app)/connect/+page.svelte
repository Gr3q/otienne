<script lang="ts">
  import { useAuthFlow } from '../../../lib/auth/auth-flow-context';
  import AuthScreen from '../../../lib/components/auth/auth-screen.svelte';
  import ConnectForm from '../../../lib/components/auth/connect-form.svelte';
  import { i18n } from '../../../lib/i18n';
  import { applyAuthEvent } from '../../../lib/platform/app-navigation';

  const flow = useAuthFlow();

  const submit = (serverAddress: string): void => {
    void (async () => {
      const event = await flow.submitConnect(serverAddress);
      await applyAuthEvent(event);
    })();
  };
</script>

<AuthScreen copy={$i18n.t('auth.connect.copy')} title={$i18n.t('auth.connect.title')}>
  {#key flow.connectFormKey}
    <ConnectForm
      busy={flow.connecting}
      initialServerAddress={flow.connectContext.serverAddress}
      onback={flow.connectContext.fromAccounts
        ? () => {
            globalThis.history.back();
          }
        : undefined}
      onsubmit={submit}
    />
  {/key}
</AuthScreen>
