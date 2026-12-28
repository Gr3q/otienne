# Auth seam contract

Language- and stack-neutral contract for the approved [Auth seam](../../../docs/foundations/technical/seams/auth.md). It defines the semantic boundary and conformance cases for connection, sign-in, session lifecycle, and sign-out. It does not define transport, protocols, wire formats, storage schemas, APIs, or UI copy.

- [Model](model.md) — records, operations, lifecycle, errors, ownership, and variant mappings
- [Conformance](conformance.md) — cases every auth provider must satisfy and coverage for the three backend variants

## Boundary

The Auth seam is a boundary of its own. It is **not part of a Backend adapter**.

- **Auth provider** — the implementation of this contract for one backend (the approved seam calls this the *Auth adapter*; “provider” distinguishes it from the Backend adapter). It owns that backend's auth mechanics, secrets, session material, and backend-specific auth details.
- **Backend adapter** — implements the [Backend seam](../../../docs/foundations/technical/seams/backend.md) and consumes the established session reference. It never handles credentials, sign-in, redirects, session cookies, or sign-out.
- **App/core** — chooses the backend kind and server address, orchestrates provider operations, stores non-secret connection/session lifecycle state, partitions per-user data by scope, renders generic auth UI from backend-supplied labels/help, maps error categories to plain-language copy, preserves context across re-authentication, and clears per-user data on sign-out.
- **Platform layer** — only performs the generic handoff/callback plumbing requested by a provider. It contains no backend-specific auth logic.
- **Backend/identity side** — owns accounts, access-control configuration, credential validation, redirect/exchange, sessions, and ending backend sessions where supported.

The three approved backend variants are covered by the same contract: FreshRSS (Version 0), fully local (future), and fully self-hosted (future). Other self-hosted RSS servers were surveyed to check that the contract is flexible enough for future providers; they are not approved backend variants and no adapters for them are planned.

## Status

This contract elaborates the approved seam for implementation. It stays semantic: no wire schema, protocol choice, or stack decision is fixed here. Where a conformance case refers to behaviour from the seam and design corpus, those documents remain authoritative for UX and copy.

### Seam wording review pending

Three wording clarifications are proposed for the approved [Auth seam](../../../docs/foundations/technical/seams/auth.md). The contract is written to be compatible with them, but the seam document and requirements are not edited until they are reviewed:

1. **Credentials are backend-defined credential fields.** The seam currently says “username/password or API password”. Future providers also use token-only credentials, API keys, app passwords, and optional continuation challenges (for example MFA). The required semantics are: ordered, labelled fields with a `secret` flag, supplied by the provider; no fixed field count or names.
2. **Redirect is a generic browser/backend handoff.** The seam says “SSO/OIDC/reverse-proxy handoff”. Future backends also use backend-hosted login pages and passkeys through a browser handoff. The session remains opaque whichever exchange the provider uses.
3. **Auth provider is separate from the Backend adapter.** The seam says “Auth adapter” and the FreshRSS adapter README currently says the data adapter implements both seams. The contract makes explicit that each backend has a separate auth provider; the Backend adapter only consumes its session reference and reports `session_expired`.

### Local users and open question

The fully local backend must support **multiple local users from the start**, with isolated data, preferences, queues, and sessions per user. The contract supports local user-selection/credential options and, where offered, `none` as one specific implicit/default local user scope; `none` never implies the local backend is single-user. Local user provisioning and the sign-in/user-switching UX remain governed by [OQ-34](../../../docs/decisions.md). The seam wording review should make this multiple-user requirement explicit.
