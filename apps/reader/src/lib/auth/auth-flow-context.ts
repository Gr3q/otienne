import { getContext, setContext } from 'svelte';
import type { AuthFlow } from './auth-flow.svelte';

const AUTH_FLOW_CONTEXT = Symbol('auth-flow');

const provideAuthFlow = (flow: Readonly<AuthFlow>): void => {
  setContext(AUTH_FLOW_CONTEXT, flow);
};

const useAuthFlow = (): Readonly<AuthFlow> => {
  const flow = getContext<Readonly<AuthFlow> | undefined>(AUTH_FLOW_CONTEXT);

  if (flow === undefined) {
    throw new Error('AuthFlow is not available in this route');
  }

  return flow;
};

export { provideAuthFlow, useAuthFlow };
