import { get } from 'svelte/store';
import { i18n } from '../i18n';
import type { AuthErrorCategory } from './types';

const ERROR_KEYS = {
  accountUnavailable: {
    copy: 'auth.errors.accountUnavailable.copy',
    title: 'auth.errors.accountUnavailable.title',
  },
  authOptionsChanged: {
    copy: 'auth.errors.optionsChanged.copy',
    title: 'auth.errors.optionsChanged.title',
  },
  cancelled: {
    copy: 'auth.errors.cancelled.copy',
    title: 'auth.errors.cancelled.title',
  },
  denied: {
    copy: 'auth.errors.cancelled.copy',
    title: 'auth.errors.cancelled.title',
  },
  internal: {
    copy: 'auth.errors.internal.copy',
    title: 'auth.errors.internal.title',
  },
  invalidCredentials: {
    copy: 'auth.errors.invalidCredentials',
    title: 'auth.errors.cancelled.title',
  },
  mfaTimeout: {
    copy: 'auth.errors.mfaTimeout.copy',
    title: 'auth.errors.mfaTimeout.title',
  },
  missingAuthExtension: {
    copy: 'auth.errors.missingAuthExtension.copy',
    title: 'auth.errors.missingAuthExtension.title',
  },
  missingServiceExtension: {
    copy: 'auth.errors.missingServiceExtension.copy',
    title: 'auth.errors.missingServiceExtension.title',
  },
  networkFailure: {
    copy: 'auth.errors.networkFailure.copy',
    title: 'auth.errors.networkFailure.title',
  },
  sessionExpired: {
    copy: 'auth.errors.sessionExpired.copy',
    title: 'auth.errors.sessionExpired.title',
  },
  unauthorized: {
    copy: 'auth.errors.unauthorized.copy',
    title: 'auth.errors.unauthorized.title',
  },
  unreachable: {
    copy: 'auth.errors.unreachable.copy',
    title: 'auth.errors.unreachable.title',
  },
  unsupported: {
    copy: 'auth.errors.unsupported.copy',
    title: 'auth.errors.unsupported.title',
  },
} as const satisfies Record<AuthErrorCategory, { copy: string; title: string }>;

interface ErrorCopy {
  copy: string;
  title: string;
}

const errorCopy = (category: AuthErrorCategory): ErrorCopy => {
  const instance = get(i18n);
  const keys = ERROR_KEYS[category];

  return {
    copy: instance.t(keys.copy),
    title: instance.t(keys.title),
  };
};

export { errorCopy };
