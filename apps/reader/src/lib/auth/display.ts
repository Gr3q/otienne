import type { AccountRef, UserIdentity } from './types';

const accountKey = (account: Readonly<AccountRef>): string =>
  `${account.connectionId}\u0000${account.userId}`;

const sameAccount = (left: Readonly<AccountRef>, right: Readonly<AccountRef>): boolean =>
  left.connectionId === right.connectionId && left.userId === right.userId;

const identityDisplayName = (identity: Readonly<UserIdentity>): string =>
  identity.displayName ?? identity.username ?? identity.userId;

const identityUsername = (identity: Readonly<UserIdentity>): string =>
  identity.username ?? identity.userId;

const segmenter = new Intl.Segmenter();

const identityInitial = (identity: Readonly<UserIdentity>, fallback: string): string => {
  const first = segmenter.segment(identityDisplayName(identity).trim())[Symbol.iterator]().next();

  return first.done === true ? fallback : first.value.segment.toUpperCase();
};

export { accountKey, identityDisplayName, identityInitial, identityUsername, sameAccount };
