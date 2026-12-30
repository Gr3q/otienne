# Auth contract

Language- and stack-neutral contract for the approved [Auth](../../../docs/foundations/technical/design/auth.md). It defines the semantic boundary and conformance cases for connection, sign-in, session lifecycle, and sign-out. It does not define transport, protocols, wire formats, storage schemas, APIs, or UI copy.

- [Model](model.md) — records, operations, lifecycle, errors, ownership, and variant mappings
- [Conformance](conformance.md) — cases every auth provider must satisfy and coverage for the backend variants

## Boundary

Auth is a boundary of its own. It is **not part of a Backend adapter**.

- **Auth provider** — the implementation of this contract for one backend, separate from the Backend adapter. It owns that backend's auth mechanics, secrets, session material, and backend-specific auth details.
- **Backend adapter** — implements the [Backend](../../../docs/foundations/technical/design/backend.md) and consumes the established session reference or a provider-owned opaque data-only capability. It never handles credentials, sign-in, redirects, session cookies, auth operations, or sign-out.
- **App/core** — chooses the service representation (a reader-facing service kind that maps many-to-one to an actual backend kind and behavior profile) and server address, resolves it to the matching backend profile/provider, stores the selected representation with connection/saved-account metadata, orchestrates provider operations, stores non-secret connection/saved-account/session lifecycle state and active-account selection, partitions per-user data by scope, renders generic auth UI from provider fields with optional representation-tailored help plus the saved-accounts view, maps error categories to plain-language copy, preserves context across re-authentication, switches saved accounts with isolation, and keeps per-user data isolated on sign-out and clears it only on explicit account removal.
- **Platform layer** — only performs the generic handoff/callback plumbing requested by a provider. It contains no backend-specific auth logic.
- **Backend/identity side** — owns accounts, access-control configuration, credential validation, redirect/exchange, sessions, and ending backend sessions where supported.

The approved backend variants are covered by the same contract: GReader (Version 0; exposes the FreshRSS over GReader representation through FreshRSS's standard API; other GReader-compatible representations are added after testing), FreshRSS extension-only backend (Post-Version 0, unimplemented), fully local (future), and fully self-hosted (future). Other self-hosted RSS servers were surveyed to check that the contract is flexible enough for future providers; they are not approved backend variants and no adapters for them are planned.

## Status

This contract elaborates the approved Auth doc for implementation. It stays semantic: no wire schema, protocol choice, or stack decision is fixed here. Where a conformance case refers to behaviour from the Auth doc and design corpus, those documents remain authoritative for UX and copy.

### Alignment

The approved [Auth](../../../docs/foundations/technical/design/auth.md) now matches this contract: credentials are representation/backend-defined fields (including API passwords, tokens/API keys, app passwords, and optional continuation challenges), redirect is a generic browser/backend handoff (SSO/OIDC/reverse proxy/passkey), service representations map many-to-one to backend kinds (Version 0: `freshrss-greader` → `greader`), the auth provider is separate from the Backend adapter, the fully local backend supports multiple local users, and the GReader backend (Version 0) uses GReader API-password credentials regardless of a server's web access-control mode. Saved accounts with stored access restore/activate locally for launch and switching—including offline or when validation cannot connect, times out, or is inconclusive—with cached content and the offline indicator, opening sign-in only for missing stored access, genuine backend rejection/expiry, or required interactive sign-in; a supported local platform store that fails to open/probe or a configured store that is temporarily unavailable preserves stored access, secrets, and pending cleanup while missing or corrupt/unreadable stored secret material requires sign-in and clears provider access; selection distinguishes validated active from deferred-validation active; with no secure-store implementation available, secrets are session-only, restart yields credential-less sign-in-needed accounts, and sign-out/removal complete without impossible pending cleanup while existing pending cleanups resolve; sign-out and removal complete locally even when a configured protected store is temporarily unreachable, pending cleanup retries on later launches, app resume/window focus or auth-state refresh, or when storage becomes available (resolved by persistent sign-in replacement or successful cleanup), and removal scrubs/removes local migration snapshots containing its metadata; provider-held protected credentials support switching, silent re-authentication, credential-less sign-out retention of local data, and explicit account removal; device unlock/biometric gating is deferred until after Version 0. FreshRSS extension-only auth (including SSO/redirect) remains a Post-Version 0 path, and redirect is a first-class option for the fully self-hosted backend.

### Local users and open question

The fully local backend must support **multiple local users from the start**, with isolated data, preferences, queues, and sessions per user. The contract supports local user-selection/credential options and, where offered, `none` as one specific implicit/default local user scope; `none` never implies the local backend is single-user. Local user provisioning and the sign-in/user-switching UX remain governed by [OQ-34](../../../docs/decisions.md).
