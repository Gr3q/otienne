# Auth contract

Language- and stack-neutral contract for the approved [Auth](../../../docs/foundations/technical/design/auth.md). It defines the semantic boundary and conformance cases for connection, sign-in, session lifecycle, and sign-out. It does not define transport, protocols, wire formats, storage schemas, APIs, or UI copy.

- [Model](model.md) — records, operations, lifecycle, errors, ownership, and variant mappings
- [Conformance](conformance.md) — cases every auth provider must satisfy and coverage for the backend variants

## Boundary

Auth is a boundary of its own. It is **not part of a Backend adapter**.

- **Auth provider** — the implementation of this contract for one backend, separate from the Backend adapter. It owns that backend's auth mechanics, secrets, session material, and backend-specific auth details.
- **Backend adapter** — implements the [Backend](../../../docs/foundations/technical/design/backend.md) and consumes the established session reference or a provider-owned opaque data-only capability. It never handles credentials, sign-in, redirects, session cookies, auth operations, or sign-out.
- **App/core** — chooses the service representation (a reader-facing service kind that maps many-to-one to an actual backend kind and behavior profile) and server address when required, resolves it to the matching backend profile/provider, stores the selected representation with connection/saved-account metadata, orchestrates provider operations, stores non-secret connection/saved-account/session lifecycle state and active-account selection, partitions per-user data by scope, renders generic auth UI from provider fields with optional representation-tailored help plus the saved-accounts view, maps error categories to plain-language copy, preserves context across re-authentication, switches saved accounts with isolation, and keeps per-user data isolated on sign-out and clears it only on explicit account removal.
- **Platform layer** — only performs the generic handoff/callback plumbing requested by a provider. It contains no backend-specific auth logic.
- **Backend/identity side** — owns accounts, access-control configuration, credential validation, redirect/exchange, sessions, and ending backend sessions where supported.

The approved backend variants are covered by the same contract: GReader (Version 0; exposes the FreshRSS over GReader representation through FreshRSS's standard API; other GReader-compatible representations are added after testing), FreshRSS extension-only backend (Version 0 auth and pre-release v1 read-only API path through `freshrss-extension` / `FreshRSS (extension)`), fully local (Version 0; `local` / `On this device`, provisional username-only local users), and fully self-hosted (future). Other self-hosted RSS servers were surveyed to check that the contract is flexible enough for future providers; they are not approved backend variants and no adapters for them are planned.

## Status

This contract elaborates the approved Auth doc for implementation. It stays semantic: no wire schema, protocol choice, or stack decision is fixed here. Where a conformance case refers to behaviour from the Auth doc and design corpus, those documents remain authoritative for UX and copy.

### Alignment

The approved [Auth](../../../docs/foundations/technical/design/auth.md) doc matches this contract, including representation/backend-defined credential fields (API passwords, tokens/API keys, app passwords, optional continuation challenges), generic redirect handoff (SSO/OIDC/reverse proxy/passkey), many-to-one service representations (Version 0: `freshrss-greader` → `greader`, `freshrss-extension` → `freshrss`, `local` → `local`), auth provider/Backend adapter separation, multiple local users with provisional username-only sign-in, and GReader API-password credentials regardless of a server's web access-control mode. Stored-access restore/validation, protected-storage fallback, pending cleanup, sign-out/removal, and removal snapshot scrubbing follow the Auth doc; device unlock/biometric gating is deferred until after Version 0. FreshRSS extension auth is Version 0 through the generic ClientAuth bridge, including registered clients/redirect allowlists, native Form and HTTP browser redirects, direct OIDC/SSO redirect with `dev.calmcolumn.reader://auth/callback`, short-lived opaque bearer access tokens with rotating refresh tokens, userinfo/revocation, pending redirect restart recovery, and no-auth; the FreshRSS (extension) service requires both ClientAuth and the CalmColumn FreshRSS extension (currently a pre-release v1 read-only API for paginated sources, view-filtered sparse summaries, bounded delta sync, conditional reads, and refresh), with early missing-extension errors; redirect remains a first-class option for the fully self-hosted backend.

### Local users and open question

The fully local backend must support **multiple local users from the start**, with isolated data, preferences, queues, and sessions per user. In Version 0 the `local` service representation exposes one username **Credentials** option (provisional, no password): an existing username signs in to that local user and a new username creates one on the device; usernames identify local users and saved accounts switch local users offline. The contract still supports local user-selection/credential options and, where offered, `none` as one specific implicit/default local user scope (`none` never implies the local backend is single-user); password protection/encryption and richer local user provisioning remain governed by [OQ-34](../../../docs/decisions.md).
