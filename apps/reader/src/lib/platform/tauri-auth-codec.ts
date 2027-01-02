// oxlint-disable eslint/max-lines -- Auth wire schemas keep one boundary codec together.

import { array, boolean, discriminatedUnion, literal, object, string } from 'zod';
import { AuthCallError, authErrorCategorySchema } from '../auth/errors';
import type {
  AccountSelection,
  AuthOption,
  AuthSnapshot,
  AuthStep,
  Connection,
  ConnectionDraft,
  CredentialField,
  PendingRedirect,
  RedirectFailure,
  RedirectResult,
  RemoteSignOut,
  Session,
  SignOutOutcome,
  UserIdentity,
} from '../auth/types';

const credentialFieldSchema = object({
  help: string().nullish(),
  id: string(),
  label: string(),
  secret: boolean(),
})
  .readonly()
  .transform(({ help, id, label, secret }): CredentialField => ({
    ...(help === null || help === undefined ? {} : { help }),
    id,
    label,
    secret,
  }));

const credentialFieldsSchema = array(credentialFieldSchema).readonly();

const authOptionSchema = object({
  credentialFields: credentialFieldsSchema,
  help: string().nullish(),
  id: string(),
  kind: literal(['redirect', 'credentials', 'none']),
  label: string(),
})
  .readonly()
  .transform(({ credentialFields, help, id, kind, label }): AuthOption => ({
    credentialFields,
    ...(help === null || help === undefined ? {} : { help }),
    id,
    kind,
    label,
  }));

const connectionSchema = object({
  authOptions: array(authOptionSchema).readonly(),
  backendKind: string(),
  displayAddress: string(),
  id: string(),
  serviceId: string(),
}).readonly();

const pendingRedirectSchema = object({
  attemptId: string(),
  callbackUrl: string().nullish(),
  connection: connectionSchema,
  handoffUrl: string(),
  optionId: string(),
})
  .readonly()
  .transform(({ attemptId, callbackUrl, connection, handoffUrl, optionId }): PendingRedirect => ({
    attemptId,
    ...(callbackUrl === null || callbackUrl === undefined ? {} : { callbackUrl }),
    connection,
    handoffUrl,
    optionId,
  }));

const redirectFailureSchema = object({
  connection: connectionSchema.nullish(),
  optionId: string().nullish(),
})
  .readonly()
  .transform(({ connection, optionId }): RedirectFailure => ({
    ...(connection === null || connection === undefined ? {} : { connection }),
    ...(optionId === null || optionId === undefined ? {} : { optionId }),
  }));

const userIdentitySchema = object({
  avatar: string().nullish(),
  displayName: string().nullish(),
  userId: string(),
  username: string().nullish(),
})
  .readonly()
  .transform(({ avatar, displayName, userId, username }): UserIdentity => ({
    ...(avatar === null || avatar === undefined ? {} : { avatar }),
    ...(displayName === null || displayName === undefined ? {} : { displayName }),
    userId,
    ...(username === null || username === undefined ? {} : { username }),
  }));

const sessionSchema = object({
  connectionId: string(),
  identity: userIdentitySchema,
  sessionRef: string(),
}).readonly();

const accountRefSchema = object({
  connectionId: string(),
  userId: string(),
}).readonly();

const handoffSchema = object({ url: string() }).readonly();

const authStepSchema = discriminatedUnion('step', [
  object({
    attemptId: string(),
    fields: credentialFieldsSchema,
    step: literal('credentialsRequired'),
  }),
  object({
    attemptId: string(),
    fields: credentialFieldsSchema,
    help: string().nullish(),
    step: literal('challengeRequired'),
  }),
  object({
    attemptId: string(),
    handoff: handoffSchema,
    step: literal('redirectRequired'),
  }),
  object({
    session: sessionSchema,
    step: literal('completed'),
  }),
  object({
    attemptId: string(),
    step: literal('cancelled'),
  }),
])
  .readonly()
  .transform((step): AuthStep => {
    switch (step.step) {
      case 'credentialsRequired': {
        return { attemptId: step.attemptId, fields: step.fields, step: step.step };
      }
      case 'challengeRequired': {
        return {
          attemptId: step.attemptId,
          fields: step.fields,
          ...(step.help === null || step.help === undefined ? {} : { help: step.help }),
          step: step.step,
        };
      }
      case 'redirectRequired': {
        return { attemptId: step.attemptId, handoffUrl: step.handoff.url, step: step.step };
      }
      case 'completed': {
        return { session: step.session, step: step.step };
      }
      case 'cancelled': {
        return { attemptId: step.attemptId, step: step.step };
      }
      default: {
        throw new AuthCallError('internal');
      }
    }
  });

const savedAccountSchema = object({
  account: accountRefSchema,
  backendKind: string(),
  displayAddress: string(),
  hasStoredAccess: boolean(),
  identity: userIdentitySchema,
  serviceId: string(),
}).readonly();

const snapshotSchema = object({
  accounts: array(savedAccountSchema).readonly(),
  activeSession: sessionSchema.nullish(),
})
  .readonly()
  .transform(({ accounts, activeSession }): AuthSnapshot => ({
    accounts,
    ...(activeSession === null || activeSession === undefined ? {} : { activeSession }),
  }));

const accountSelectionSchema = discriminatedUnion('result', [
  object({
    result: literal('active'),
    session: sessionSchema,
    validation: literal(['validated', 'deferred']),
  }),
  object({
    result: literal('signInRequired'),
  }),
])
  .readonly()
  .transform((selection): AccountSelection => {
    switch (selection.result) {
      case 'active': {
        return {
          result: selection.result,
          session: selection.session,
          validation: selection.validation,
        };
      }
      case 'signInRequired': {
        return { result: selection.result };
      }
      default: {
        throw new AuthCallError('internal');
      }
    }
  });

const remoteSignOutSchema = discriminatedUnion('status', [
  object({
    status: literal('ended'),
  }),
  object({
    status: literal('notSupported'),
  }),
  object({
    category: authErrorCategorySchema,
    status: literal('failed'),
  }),
])
  .readonly()
  .transform((remote): RemoteSignOut => {
    switch (remote.status) {
      case 'ended':
      case 'notSupported': {
        return { status: remote.status };
      }
      case 'failed': {
        return { category: remote.category, status: remote.status };
      }
      default: {
        throw new AuthCallError('internal');
      }
    }
  });

const signOutOutcomeSchema = object({ remote: remoteSignOutSchema }).readonly();

const redirectResultSchema = discriminatedUnion('result', [
  object({
    result: literal('callback'),
    url: string(),
  }),
  object({
    result: literal('cancelled'),
  }),
  object({
    category: authErrorCategorySchema,
    result: literal('failed'),
  }),
])
  .readonly()
  .transform((result): RedirectResult => {
    switch (result.result) {
      case 'callback': {
        return { result: result.result, url: result.url };
      }
      case 'cancelled': {
        return { result: result.result };
      }
      case 'failed': {
        return { category: result.category, result: result.result };
      }
      default: {
        throw new AuthCallError('internal');
      }
    }
  });

const toRawConnectionDraft = (draft: Readonly<ConnectionDraft>) => ({
  ...(draft.serverAddress === undefined ? {} : { serverAddress: draft.serverAddress }),
  serviceId: draft.serviceId,
});

const parseAccountSelection = (value: unknown): AccountSelection =>
  accountSelectionSchema.parse(value);

const parseAuthStep = (value: unknown): AuthStep => authStepSchema.parse(value);

const parseConnection = (value: unknown): Connection => connectionSchema.parse(value);

const parsePendingRedirect = (value: unknown): PendingRedirect =>
  pendingRedirectSchema.parse(value);

const parseRedirectFailure = (value: unknown): RedirectFailure =>
  redirectFailureSchema.parse(value);

const parseRedirectResult = (value: unknown): RedirectResult => redirectResultSchema.parse(value);

const parseSession = (value: unknown): Session => sessionSchema.parse(value);

const parseSignOutOutcome = (value: unknown): SignOutOutcome => signOutOutcomeSchema.parse(value);

const parseSnapshot = (value: unknown): AuthSnapshot => snapshotSchema.parse(value);

export {
  parseAccountSelection,
  parseAuthStep,
  parseConnection,
  parsePendingRedirect,
  parseRedirectFailure,
  parseRedirectResult,
  parseSession,
  parseSignOutOutcome,
  parseSnapshot,
  toRawConnectionDraft,
};
