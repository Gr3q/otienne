import type { AuthErrorCategory } from './types';

const isAuthErrorCategory = (value: unknown): value is AuthErrorCategory => {
  switch (value) {
    case 'unreachable':
    case 'network_failure':
    case 'invalid_credentials':
    case 'cancelled':
    case 'denied':
    case 'account_unavailable':
    case 'unauthorized':
    case 'mfa_timeout':
    case 'auth_options_changed':
    case 'unsupported':
    case 'session_expired':
    case 'internal': {
      return true;
    }
    default: {
      return false;
    }
  }
};

class AuthCallError extends Error {
  readonly category: AuthErrorCategory;

  constructor(category: AuthErrorCategory) {
    super(category);
    this.name = 'AuthCallError';
    this.category = category;
  }
}

const toAuthCallError = (error: unknown): AuthCallError => {
  if (error instanceof AuthCallError) {
    return error;
  }

  if (typeof error === 'object' && error !== null && 'category' in error) {
    const { category } = error;

    if (isAuthErrorCategory(category)) {
      return new AuthCallError(category);
    }
  }

  return new AuthCallError('internal');
};

export { AuthCallError, isAuthErrorCategory, toAuthCallError };
