import { literal } from 'zod';
import type { AuthErrorCategory } from './types';

const authErrorCategorySchema = literal([
  'unreachable',
  'networkFailure',
  'invalidCredentials',
  'cancelled',
  'denied',
  'accountUnavailable',
  'unauthorized',
  'mfaTimeout',
  'authOptionsChanged',
  'unsupported',
  'missingServiceExtension',
  'missingAuthExtension',
  'sessionExpired',
  'internal',
]);

const isAuthErrorCategory = (value: unknown): value is AuthErrorCategory =>
  authErrorCategorySchema.safeParse(value).success;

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

export { AuthCallError, authErrorCategorySchema, isAuthErrorCategory, toAuthCallError };
