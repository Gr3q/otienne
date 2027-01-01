<script lang="ts">
  import { useAuthFlow } from '../../../lib/auth/auth-flow-context';
  import type { ConnectionDraft } from '../../../lib/auth/types';
  import AuthScreen from '../../../lib/components/auth/auth-screen.svelte';
  import ConnectForm from '../../../lib/components/auth/connect-form.svelte';
  import { i18n } from '../../../lib/i18n';
  import { AUTH_PATHS } from '../../../lib/navigation/routes';
  import { applyAuthEvent, goBackOrReplace } from '../../../lib/platform/app-navigation';

  const flow = useAuthFlow();

  const submit = (draft: ConnectionDraft): void => {
    void (async () => {
      const event = await flow.submitConnect(draft);
      await applyAuthEvent(event);
    })();
  };
</script>

<AuthScreen copy={$i18n.t('auth.connect.copy')} title={$i18n.t('auth.connect.title')}>
  {#key flow.connectFormKey}
    <ConnectForm
      busy={flow.connecting}
      initialServerAddress={flow.connectContext.serverAddress}
      initialServiceId={flow.connectContext.serviceId}
      onback={flow.connectContext.fromAccounts
        ? () => {
            void goBackOrReplace(AUTH_PATHS.accounts);
          }
        : undefined}
      onsubmit={submit}
    />
  {/key}
</AuthScreen>
