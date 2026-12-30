import { array, boolean, custom, discriminatedUnion, literal, object, string } from 'zod';
import { AuthCallError, isAuthErrorCategory } from '../auth/errors';
import type {
  AccountRef,
  AccountSelection,
  AuthErrorCategory,
  AuthOption,
  AuthSnapshot,
  AuthStep,
  Connection,
  ConnectionDraft,
  CredentialField,
  RemoteSignOut,
  SavedAccount,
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
  credential_fields: credentialFieldsSchema,
  help: string().nullish(),
  id: string(),
  kind: literal(['redirect', 'credentials', 'none']),
  label: string(),
})
  .readonly()
  .transform(({ credential_fields: credentialFields, help, id, kind, label }): AuthOption => ({
    credentialFields,
    ...(help === null || help === undefined ? {} : { help }),
    id,
    kind,
    label,
  }));

const connectionSchema = object({
  auth_options: array(authOptionSchema).readonly(),
  backend_kind: string(),
  display_address: string(),
  id: string(),
  service_id: string(),
})
  .readonly()
  .transform((value): Connection => ({
    authOptions: value.auth_options,
    backendKind: value.backend_kind,
    displayAddress: value.display_address,
    id: value.id,
    serviceId: value.service_id,
  }));

const userIdentitySchema = object({
  avatar: string().nullish(),
  display_name: string().nullish(),
  user_id: string(),
  username: string().nullish(),
})
  .readonly()
  .transform(({ avatar, display_name: displayName, user_id: userId, username }): UserIdentity => ({
    ...(avatar === null || avatar === undefined ? {} : { avatar }),
    ...(displayName === null || displayName === undefined ? {} : { displayName }),
    userId,
    ...(username === null || username === undefined ? {} : { username }),
  }));

const sessionSchema = object({
  connection_id: string(),
  identity: userIdentitySchema,
  session_ref: string(),
})
  .readonly()
  .transform(({ connection_id: connectionId, identity, session_ref: sessionRef }): Session => ({
    connectionId,
    identity,
    sessionRef,
  }));

const accountRefSchema = object({
  connection_id: string(),
  user_id: string(),
})
  .readonly()
  .transform(({ connection_id: connectionId, user_id: userId }): AccountRef => ({
    connectionId,
    userId,
  }));

const handoffSchema = object({ url: string() }).readonly();

const authStepSchema = discriminatedUnion('step', [
  object({
    attempt_id: string(),
    fields: credentialFieldsSchema,
    step: literal('credentials_required'),
  }),
  object({
    attempt_id: string(),
    fields: credentialFieldsSchema,
    help: string().nullish(),
    step: literal('challenge_required'),
  }),
  object({
    attempt_id: string(),
    handoff: handoffSchema,
    step: literal('redirect_required'),
  }),
  object({
    session: sessionSchema,
    step: literal('completed'),
  }),
  object({
    attempt_id: string(),
    step: literal('cancelled'),
  }),
])
  .readonly()
  .transform((step): AuthStep => {
    switch (step.step) {
      case 'credentials_required': {
        return {
          attemptId: step.attempt_id,
          fields: step.fields,
          step: step.step,
        };
      }
      case 'challenge_required': {
        return {
          attemptId: step.attempt_id,
          fields: step.fields,
          ...(step.help === null || step.help === undefined ? {} : { help: step.help }),
          step: step.step,
        };
      }
      case 'redirect_required': {
        return {
          attemptId: step.attempt_id,
          handoffUrl: step.handoff.url,
          step: step.step,
        };
      }
      case 'completed': {
        return { session: step.session, step: step.step };
      }
      case 'cancelled': {
        return { attemptId: step.attempt_id, step: step.step };
      }
      default: {
        throw new AuthCallError('internal');
      }
    }
  });

const savedAccountSchema = object({
  account: accountRefSchema,
  backend_kind: string(),
  display_address: string(),
  has_stored_access: boolean(),
  identity: userIdentitySchema,
  service_id: string(),
})
  .readonly()
  .transform((value): SavedAccount => ({
    account: value.account,
    backendKind: value.backend_kind,
    displayAddress: value.display_address,
    hasStoredAccess: value.has_stored_access,
    identity: value.identity,
    serviceId: value.service_id,
  }));

const snapshotSchema = object({
  accounts: array(savedAccountSchema).readonly(),
  active_session: sessionSchema.nullish(),
})
  .readonly()
  .transform(({ accounts, active_session: activeSession }): AuthSnapshot => ({
    accounts,
    ...(activeSession === null || activeSession === undefined ? {} : { activeSession }),
  }));

const accountSelectionSchema = discriminatedUnion('result', [
  object({
    result: literal('active'),
    session: sessionSchema,
  }),
  object({
    result: literal('sign_in_required'),
  }),
])
  .readonly()
  .transform((selection): AccountSelection => {
    switch (selection.result) {
      case 'active': {
        return { result: selection.result, session: selection.session };
      }
      case 'sign_in_required': {
        return { result: selection.result };
      }
      default: {
        throw new AuthCallError('internal');
      }
    }
  });

const authErrorCategorySchema = custom<AuthErrorCategory>((value) => isAuthErrorCategory(value));

const remoteSignOutSchema = discriminatedUnion('status', [
  object({
    status: literal('ended'),
  }),
  object({
    status: literal('not_supported'),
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
      case 'not_supported': {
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

const signOutOutcomeSchema = object({ remote: remoteSignOutSchema })
  .readonly()
  .transform(({ remote }): SignOutOutcome => ({ remote }));

const toRawConnectionDraft = (draft: Readonly<ConnectionDraft>) => ({
  ...(draft.serverAddress === undefined ? {} : { serverAddress: draft.serverAddress }),
  serviceId: draft.serviceId,
});

const parseAccountSelection = (value: unknown): AccountSelection =>
  accountSelectionSchema.parse(value);

const parseAuthStep = (value: unknown): AuthStep => authStepSchema.parse(value);

const parseConnection = (value: unknown): Connection => connectionSchema.parse(value);

const parseSession = (value: unknown): Session => sessionSchema.parse(value);

const parseSignOutOutcome = (value: unknown): SignOutOutcome => signOutOutcomeSchema.parse(value);

const parseSnapshot = (value: unknown): AuthSnapshot => snapshotSchema.parse(value);

export {
  parseAccountSelection,
  parseAuthStep,
  parseConnection,
  parseSession,
  parseSignOutOutcome,
  parseSnapshot,
  toRawConnectionDraft,
};
