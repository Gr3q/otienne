# GReader session runtime

Internal component shared by the [GReader auth provider](../auth/README.md) and the [GReader Backend adapter](../adapter/README.md). It is not an app-facing contract.

It wraps `greader_api` 0.8 without a fork:

- Owns each session's `GReaderApi` instance and its opaque token-only auth state.
- Auth provider is the only caller allowed to log in, validate, export/import session material, and clear sessions.
- Exports and imports token-only session material (base URL, username, auth token, optional cached post token) locally without network access; the API password is never exported.
- Backend adapter receives a `DataClient` capability exposing only GReader data calls; it cannot access tokens, credentials, login, or auth state changes.
- Login uses the provided username + API password once; the stored runtime client keeps the resulting auth token with an empty password so expired sessions surface as `SessionExpired` instead of silently re-authenticating.
- GReader data calls map auth failures to session expiry for the Auth provider to handle; validation keeps unreachable, network, and availability failures distinct from session expiry.

The crate is GPL-3.0-or-later like the workspace and `greader_api`.
