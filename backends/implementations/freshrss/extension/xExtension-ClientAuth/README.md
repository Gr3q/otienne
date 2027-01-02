# FreshRSS ClientAuth extension

MIT-licensed; see [LICENSE](LICENSE).

`xExtension-ClientAuth` is a generic FreshRSS system extension that exposes FreshRSS's configured authentication to trusted third-party clients through an OAuth 2.0-style authorization-code bridge. It supports FreshRSS Form, HTTP/SSO, direct OpenID Connect, and no-auth modes, with admin-registered public clients, exact redirect allowlists, mandatory PKCE S256, a browser approval page, opaque bearer access tokens with rotating refresh tokens, userinfo, and revocation. It also exposes a shared bearer-token validation helper (`Token.php`) that other FreshRSS extensions can use.

The `FreshRSS (extension)` service in CalmColumn requires both this extension and the separate [xExtension-CalmColumn](../xExtension-CalmColumn/README.md) extension (pre-release v1 read-only reader API); protocol and trust details live here, and the extension-set overview is in [the FreshRSS extensions README](../README.md).

## Installation and requirements

1. Copy or mount `xExtension-ClientAuth` into FreshRSS's `extensions/xExtension-ClientAuth` directory.
2. Enable **ClientAuth** in FreshRSS's system extensions (`extensions_enabled`).
3. Enable FreshRSS **API access** (`api_enabled`). The `metadata`, `token`, `userinfo`, and `revoke` endpoints are served through FreshRSS's `ApiMisc` extension API and require API access.
4. Register each trusted client and its allowed redirect URIs in `CLIENT_AUTH_CLIENTS` or `CLIENT_AUTH_CLIENTS_FILE`.
5. When using FreshRSS's OIDC authentication, ensure the existing FreshRSS OIDC client in the identity provider allows each client redirect URI registered with ClientAuth (for example `dev.calmcolumn.reader://auth/callback` for CalmColumn). ClientAuth reuses FreshRSS's `OIDC_*` settings and exchanges the OIDC code server-side; the client secret never leaves the server.

The extension bundles `firebase/php-jwt` v6.11.1 (BSD-3-Clause) for OIDC ID-token verification.

### Client registration

`CLIENT_AUTH_CLIENTS` holds a JSON object, or `CLIENT_AUTH_CLIENTS_FILE` points to a readable file containing that JSON. A direct non-empty `CLIENT_AUTH_CLIENTS` value takes precedence over the file; the file value is read from the process environment and trailing CR/LF is stripped.

```json
{
  "calmcolumn": {
    "name": "CalmColumn",
    "redirectUris": ["dev.calmcolumn.reader://auth/callback"]
  },
  "example-web": {
    "name": "Example Web",
    "redirectUris": ["https://reader.example/auth/callback"]
  }
}
```

- Object keys are client IDs. Each must be a non-numeric string matching `^[A-Za-z0-9._-]{1,128}$` (numeric-only JSON object keys are rejected). Client IDs are public identifiers, not secrets.
- `name` is the admin-supplied display name shown on the approval page. It defaults to the client ID when omitted, is trimmed, must be 1–120 bytes, and must not contain ASCII control characters.
- `redirectUris` must be a JSON array of valid redirect URI strings. Matching is **exact and case-sensitive**: scheme, host, path, port, and query are compared as registered. There are no wildcards, prefixes, subpaths, or fragment allowances. A client whose list is empty after validation is omitted (and behaves as unregistered).
- Redirect URI validation rejects an empty string, whitespace or control characters, unparseable URIs, missing/invalid scheme syntax, fragments, user-info (`user:pass@`), `http`/`https` without a host, and custom schemes without either a host or a non-empty path. `http://` and custom-scheme redirects are accepted as configured; see [Security and trust model](#security-and-trust-model).
- Invalid JSON, non-string/non-array entries, invalid client IDs/names/redirect URIs, or non-array `redirectUris` invalidate the entire client configuration: API requests return `500` with `{"error":"internal"}`, and an authenticated authorize request reaching the extension returns a plain `400` `Bad Request!`.

The admin owns the trust decision: only registered clients can use the bridge, and only exactly registered redirect URIs receive authorization codes or error redirects.

## Protocol contract

### Versioning and compatibility

The extension's HTTP wire contract is versioned by the integer `protocol` field returned by the metadata endpoint. This document defines **protocol 2**.

- `protocol` identifies the contract, not the release. Breaking or behaviorally incompatible changes to endpoints, request fields, response shapes, grants, redirects, status codes, or error codes increment `protocol`.
- Additive response fields that existing clients can ignore may be added within a protocol version. Clients **must** validate all fields listed below, ignore unknown additional JSON fields, and reject a `protocol` value they do not support.
- Clients must check `protocol === 2` (or an explicitly supported set) and reject unsupported values as an incompatible server rather than attempting to continue.
- `extension_version` is an informational semver string for the installed extension build and must not be used to gate protocol behavior.
- `fresh_rss_version` is an informational FreshRSS version string, or `null` when FreshRSS does not expose the constant. It is not a compatibility gate.

### Standards baseline and FreshRSS-specific choices

Standard OAuth 2.0/OIDC semantics used here:

- OAuth 2.0 Authorization Code flow with PKCE (`S256` only, RFC 7636), authorization codes bound to client/redirect/PKCE/state, single-use codes, and refresh-token rotation.
- Bearer access tokens presented in `Authorization: Bearer <token>` (RFC 6750 style), userinfo identity fields in OIDC style (`sub`, `preferred_username`, `name`), and token revocation semantics (RFC 7009-like).
- Direct OpenID Connect Authorization Code + PKCE flow against the configured identity provider, server-side code exchange, and ID-token validation of signature, issuer, audience/authorized party, nonce, subject, and expiry.

FreshRSS-specific parts of this contract:

- Endpoints live under FreshRSS paths: `/api/misc.php?ext=ClientAuth&action=...` for JSON actions and `/i/?c=ClientAuth&a=authorize` for the browser approval flow.
- The `protocol` integer, metadata action, and custom grant type URNs (`urn:freshrss:client-auth:oidc`, `urn:freshrss:client-auth:none`).
- Fixed request-parameter formats (`state` must match `^[A-Za-z0-9_-]{16,128}$`; `code_challenge` must be exactly 43 URL-safe characters; `code_challenge_method` must be `S256`).
- The approval page and FreshRSS CSRF protection, `decision=approve|deny`, and `access_denied` denial redirects.
- Public clients only: there is no client secret, no client authentication at the token endpoint, no dynamic client registration, no per-client scopes or grants, and `scope` is not issued or enforced.
- FreshRSS-specific error body shape `{"error":"<code>"}` with no `error_description`, custom HTTP status mappings, plain-text errors for the authorize endpoint, and `204 No Content` revocation responses. See [Error and status matrix](#error-and-status-matrix).

### Endpoints and methods

All `/api/misc.php?ext=ClientAuth` responses use `Content-Type: application/json; charset=UTF-8`, `Cache-Control: no-store`, and `X-Content-Type-Options: nosniff`, including JSON errors. `revoke` success is `204` with an empty body (no JSON content-type). Any JSON error body is `{"error":"<code>"}`.

| Action | Method | Request | Success |
| --- | --- | --- | --- |
| `metadata` | `GET` (other methods are not rejected by the handler; clients use `GET`) | None | `200` metadata JSON |
| `authorize` | `GET` (approval/login) and `POST` (decision with CSRF) | Query/form parameters in the table below; POST adds `_csrf` and `decision` | `200` HTML approval/login page, or `302` redirect to client |
| `token` | `POST` | `application/x-www-form-urlencoded` body, at most 65,536 bytes | `200` token JSON |
| `userinfo` | `GET` | `Authorization: Bearer <access_token>` | `200` identity JSON |
| `revoke` | `POST` | `Authorization: Bearer <token>` or form-encoded `token` parameter, at most 65,536 bytes when form-parsed | `204 No Content` empty body |

Installed extension, unknown or missing `action`: `404` JSON `{"error":"unsupported"}`. Wrong method on a method-restricted action: `405` JSON `{"error":"unsupported"}`. Oversized token/revoke form bodies: `413` JSON `{"error":"internal"}`. Unexpected failures: `500` JSON `{"error":"internal"}`.

FreshRSS itself answers before the extension handler when API access is disabled or the extension is unavailable: `503` plain `Service Unavailable!`, `404` plain `Not Found!` when not enabled, or `501` plain `Not Implemented!` when enabled but not loadable. See the [error matrix](#error-and-status-matrix).

### Metadata

`GET /api/misc.php?ext=ClientAuth&action=metadata` returns:

```json
{
  "protocol": 2,
  "extension_version": "0.1.0",
  "fresh_rss_version": "1.31.0",
  "auth_type": "form",
  "grant_types": [
    "authorization_code",
    "refresh_token",
    "urn:freshrss:client-auth:oidc",
    "urn:freshrss:client-auth:none"
  ],
  "oidc": null
}
```

- `protocol` (integer): wire contract version, `2` for this contract.
- `extension_version` (string): informational extension release version.
- `fresh_rss_version` (string or `null`): informational FreshRSS version.
- `auth_type` (string): FreshRSS's configured authentication mode. The defined values are `form`, `http_auth`, and `none`; clients must reject unknown values.
- `grant_types` (array of strings): grant types the extension supports, always the four entries above in that order. This is a capability list, not a statement that every grant is usable in the configured mode:
  - `authorization_code` is used after the browser authorize flow (Form and HTTP authentication).
  - `refresh_token` is usable with tokens issued by any grant.
  - `urn:freshrss:client-auth:oidc` is usable only when `auth_type` is `http_auth` and OIDC is configured (`oidc` may still be `null` when discovery fails; the grant then answers based on configuration/discovery).
  - `urn:freshrss:client-auth:none` is usable only when `auth_type` is `none`.
  - Mode-incompatible grants answer `409 {"error":"auth_options_changed"}`.
- `oidc` (`object` or `null`): public OIDC authorization settings, present only when `auth_type` is `http_auth` and OIDC is enabled with usable `OIDC_*` settings and a successful discovery fetch.

Clients must check `protocol`, `auth_type`, the presence/shape of `oidc`, and the needed entries in `grant_types`. When present, `oidc` has exactly:

```json
{
  "authorization_endpoint": "https://idp.example/authorize",
  "client_id": "freshrss-web-client",
  "scopes": ["openid", "profile"]
}
```

`oidc` is `null` when OIDC is not configured, when FreshRSS is not in `http_auth` mode, or when metadata discovery fails or returns an invalid `authorization_endpoint`. It never exposes the client secret, token endpoint, issuer, or JWKS URI.

### Authorize browser flow

`GET` or `POST /i/?c=ClientAuth&a=authorize` uses FreshRSS's browser session. In Form and HTTP/SSO modes, an unauthenticated `GET` enters FreshRSS's normal login/SSO flow, preserving the authorize request so the browser returns to the approval page after sign-in. No-auth deployments use the `urn:freshrss:client-auth:none` token grant instead of the browser flow.

Required authorize parameters:

| Parameter | Requirement |
| --- | --- |
| `response_type` | Exactly `code`. |
| `client_id` | Registered client ID. |
| `redirect_uri` | Exact registered redirect URI for that client. |
| `state` | `^[A-Za-z0-9_-]{16,128}$`; generated by the client. |
| `code_challenge` | Exactly 43 URL-safe base64 characters (`^[A-Za-z0-9_-]{43}$`), the S256 PKCE challenge. |
| `code_challenge_method` | Exactly `S256`. `plain` and all other values are rejected. |

Validation and browser behavior:

1. `client_id` and `redirect_uri` are checked first. An unregistered/missing client, an unregistered/missing redirect URI, or malformed client configuration returns a plain `400` `Bad Request!` response (text/plain, no-store, no redirect and no layout HTML).
2. With a valid client/redirect, invalid or missing `response_type`, `state`, `code_challenge`, or `code_challenge_method` redirects (`302`, empty body, no-store) to the exact `redirect_uri` with `error=invalid_request`. `state` is echoed when it is non-empty (even if malformed or outside the allowed length) and omitted when empty/missing.
3. An authenticated FreshRSS session is required; a missing username rejects with plain `403` `Forbidden!`.
4. `GET` renders the approval page, naming the configured client display name and the FreshRSS account. The page contains hidden fields `_csrf`, `response_type`, `client_id`, `redirect_uri`, `state`, `code_challenge`, and `code_challenge_method` and a POST form to `./?c=ClientAuth&a=authorize`.
5. `POST` submits those hidden fields plus `decision=approve` or `decision=deny` and requires FreshRSS's CSRF token (`_csrf`):
   - FreshRSS validates CSRF for every POST before dispatching to the extension. Missing or wrong `_csrf` is rejected with a `302` to FreshRSS's error route (`/i/?c=error&code=403&rid=...`), empty body, and no code; the controller's own repeated check would return plain `403` `Bad Request!` if reached.
   - `decision=deny` redirects (`302`, empty body, no-store) to `redirect_uri` with `error=access_denied` and the non-empty `state`.
   - `decision=approve` creates a single-use authorization code and redirects (`302`, empty body, no-store) to `redirect_uri` with `code=<opaque code>` and `state=<state>`.
   - Any other or missing decision returns plain `400` `Bad Request!`.
   - A code-store failure returns plain `500` `Internal Server Error!`.
6. Redirect query construction uses `?` when the registered URI has no query and `&` when it already contains one. Registered redirect URIs cannot contain fragments.
7. Other HTTP methods are not part of the protocol; if one reaches the controller it returns plain `405` `Method Not Allowed!`, though FreshRSS may reject unusual methods earlier.

Authorization codes are opaque, single-use, expire after 120 seconds, and are bound to the FreshRSS username, `client_id`, `redirect_uri`, and `code_challenge`. Codes are stored hashed under `data/extensions-data/ClientAuth`.

### Token endpoint and grants

`POST /api/misc.php?ext=ClientAuth&action=token` accepts an `application/x-www-form-urlencoded` body; the handler parses the raw body as form-encoded and enforces a 65,536-byte limit. No client authentication/secret is used.

Validation order is method (`POST`), form body size/parsing, required `grant_type`, required `client_id`, registered client, then grant-specific fields and rules. Unknown grants are answered after client lookup, so an unknown client with an unsupported grant returns `invalid_client`.

A successful token response is exactly:

```json
{
  "access_token": "<opaque token>",
  "token_type": "Bearer",
  "expires_in": 3600,
  "refresh_token": "<opaque token>"
}
```

- Access tokens expire after 1 hour (`expires_in: 3600`); refresh tokens expire after 30 days. No refresh-expiry field, `scope`, `id_token`, or `expires_at` is returned.
- Access and refresh tokens are random opaque URL-safe values stored hashed with `0600` files in a `0700` directory. Clients must store them as secrets and treat them as opaque.
- A missing, empty, or non-string required field returns `400` `invalid_request`.
- An unknown `client_id` returns `401` `invalid_client`.
- An unknown `grant_type` returns `400` `unsupported_grant_type`.

#### `authorization_code`

Fields: `grant_type=authorization_code`, `client_id`, `code`, `redirect_uri`, `code_verifier`.

- `redirect_uri` must be an exact registered redirect for the client; otherwise `400` `invalid_request` before code lookup.
- `code` and `code_verifier` must have valid server formats (`code`: 32–128 URL-safe characters; `code_verifier`: 43–128 URL-safe characters, RFC 7636 verification).
- The code must exist, be unexpired, belong to the same client, have been issued for the same `redirect_uri`, and match `SHA-256(code_verifier)` encoded as base64url (S256).
- A successful exchange, expiry, or mismatch against the stored record consumes/deletes the code and returns `401` `invalid_grant` on failure (`consumeCode` failures map to `invalid_grant`). Requests rejected before lookup—missing fields, unregistered redirect, or malformed code/verifier format—do not consume a valid code.
- After the code is consumed, the FreshRSS user must exist and be enabled; otherwise the request returns `403` `account_unavailable`.
- Success returns the token response. Replaying the same code returns `401` `invalid_grant`.

#### `refresh_token`

Fields: `grant_type=refresh_token`, `client_id`, `refresh_token`.

- The refresh token must exist, be unexpired, and belong to `client_id`; otherwise `401` `invalid_grant`. A wrong-client attempt returns `invalid_grant` without invalidating the token; an expired token removes its stored pair.
- Successful refresh rotates the pair: the previous access token and refresh token become invalid, and a new access/refresh pair is returned. Reusing the old pair returns `401` `invalid_grant` or `401` `session_expired` (userinfo) as appropriate.
- If the user is missing or disabled, the newly issued pair is revoked and the request returns `403` `account_unavailable`.

#### `urn:freshrss:client-auth:oidc`

Fields: `grant_type=urn:freshrss:client-auth:oidc`, `client_id`, `code`, `redirect_uri`, `code_verifier`, `nonce`.

Precondition: `auth_type` must be `http_auth` and FreshRSS OIDC configuration must be present; otherwise `409` `auth_options_changed`. `redirect_uri` must be registered for the client (`400` `invalid_request` otherwise). The client obtains the OIDC authorization code by redirecting the browser directly to the `authorization_endpoint` from metadata with `response_type=code`, `client_id`, registered `redirect_uri`, `scope`, `state`, `nonce`, `code_challenge`, and `code_challenge_method=S256`. The client verifies `state` itself; the extension requires the `nonce` submitted to the token endpoint to match the ID token's `nonce`.

Configuration is read from FreshRSS's OIDC environment settings (each supports a `<NAME>_FILE` fallback via the process environment): `OIDC_ENABLED` (truthy: `1`, `true`, `yes`, `on`), `OIDC_PROVIDER_METADATA_URL`, `OIDC_CLIENT_ID`, `OIDC_CLIENT_SECRET`, `OIDC_SCOPES` (default `openid`; colons become spaces; scopes exposed in metadata), and `OIDC_REMOTE_USER_CLAIM` (default `preferred_username`).

The extension fetches provider metadata (`issuer`, `token_endpoint`, `jwks_uri` are required; metadata URLs must be HTTPS except loopback HTTP), exchanges the code server-side using the FreshRSS client ID/secret (`client_secret_basic`, or `client_secret_post` only when the provider lists `client_secret_post` and not `client_secret_basic`), fetches JWKS, and validates the ID token: signature with allowed algorithms `RS256`, `RS384`, `RS512`, `ES256`, `ES384`, `EdDSA`; `iss`, `aud` containing the client ID, `azp` when multiple audiences, `nonce`, `sub`, and expiry with 60-second leeway.

The configured remote-user claim must be a non-empty string. FreshRSS user resolution accepts an existing enabled user, or creates one only when FreshRSS's `http_auth_auto_register` is enabled; invalid usernames, disabled users, failed auto-registration, or missing claims return `403` `account_unavailable`.

Provider and ID-token failures map as follows:

| Condition | Status | Error |
| --- | --- | --- |
| Provider token endpoint `4xx` JSON with `error` `invalid_grant` or `access_denied` | `401` | `invalid_grant` |
| Provider token endpoint `4xx` JSON with any other non-empty `error` | `400` | `unsupported` |
| Provider token endpoint `4xx` without JSON error, or `5xx` | `502` | `network_failure` |
| Provider metadata/JWKS HTTP, JSON, missing-field, or URL failure; token response not JSON or missing `id_token` | `502` | `network_failure` |
| Invalid ID token format, algorithm, key/signature, issuer, audience/`azp`, nonce, subject, or expiry | `401` | `invalid_grant` |
| OIDC mode/config changed or unavailable during exchange | `409` | `auth_options_changed` |
| Missing/invalid claim or FreshRSS user resolution failure | `403` | `account_unavailable` |

#### `urn:freshrss:client-auth:none`

Fields: `grant_type=urn:freshrss:client-auth:none`, `client_id`.

Requires `auth_type` to be `none`; otherwise `409` `auth_options_changed`. It signs in as FreshRSS's configured `default_user` without credentials. A missing, invalid, or disabled default user returns `403` `account_unavailable`. No password grant or implicit flow is exposed.

### Userinfo

`GET /api/misc.php?ext=ClientAuth&action=userinfo` requires `Authorization: Bearer <access_token>` (case-insensitive `Bearer`, spaces/tabs after it, token of URL-safe characters). On success:

```json
{
  "sub": "<FreshRSS username>",
  "preferred_username": "<FreshRSS username>",
  "name": "<FreshRSS username>"
}
```

The FreshRSS user is rechecked on each request. Missing, malformed, unknown, expired, or revoked tokens, and tokens whose FreshRSS user is missing or disabled, return `401` `{"error":"session_expired"}`. A disabled/missing user's stored token is deleted. `POST` or other non-`GET` methods return `405` `{"error":"unsupported"}`. Userinfo returns the FreshRSS username identity, not identity-provider claims.

### Revocation

`POST /api/misc.php?ext=ClientAuth&action=revoke` takes a token either from `Authorization: Bearer <token>` or, when no bearer token is present, from the form-encoded `token` parameter. No token returns `400` `{"error":"invalid_request"}`.

- Revoking a valid access token deletes it and its linked refresh token; revoking a valid refresh token deletes it and its linked access token. Stored records are removed whether or not the token is expired.
- Unknown, malformed, already-revoked, or repeated tokens still return `204 No Content` with an empty body; revocation is idempotent and does not disclose token validity. Malformed tokens (outside 32–128 URL-safe characters) are a no-op.
- Non-`POST` methods return `405` `{"error":"unsupported"}`. Form bodies larger than 65,536 bytes when parsed return `413` `{"error":"internal"}`.

## Error and status matrix

### FreshRSS-level responses before the extension

| Condition on `/api/misc.php?ext=ClientAuth...` | Status | Content-Type | Body |
| --- | --- | --- | --- |
| Missing/empty `ext` query (FreshRSS API router) | `400` | `text/plain; charset=UTF-8` | `Bad Request!` |
| `api_enabled` is false | `503` | `text/plain; charset=UTF-8` | `Service Unavailable!` |
| Extension not enabled in `extensions_enabled` | `404` | `text/plain; charset=UTF-8` | `Not Found!` |
| Extension enabled in configuration but missing/not loadable (no `ApiMisc` hook) | `501` | `text/plain; charset=UTF-8` | `Not Implemented!` |

### JSON API handler (metadata, token, userinfo, revoke)

| Condition | Status | Body |
| --- | --- | --- |
| Missing or unknown `action` | `404` | `{"error":"unsupported"}` |
| Wrong method on `token`, `userinfo`, or `revoke` | `405` | `{"error":"unsupported"}` |
| Token/revoke parsed form body over 65,536 bytes | `413` | `{"error":"internal"}` |
| Unreadable/invalid raw body during form parsing | `400` | `{"error":"internal"}` |
| Malformed `CLIENT_AUTH_CLIENTS` configuration encountered | `500` | `{"error":"internal"}` |
| Unexpected exception/internal failure | `500` | `{"error":"internal"}` |
| `metadata` success | `200` | metadata JSON |
| `userinfo` success | `200` | identity JSON |
| `revoke` success (including unknown/idempotent token) | `204` | empty |

### Token endpoint errors

| Condition | Status | Error |
| --- | --- | --- |
| Missing/empty/non-string `grant_type` | `400` | `invalid_request` |
| Missing/empty/non-string `client_id` | `400` | `invalid_request` |
| Unknown `client_id` | `401` | `invalid_client` |
| Unsupported `grant_type` after client lookup | `400` | `unsupported_grant_type` |
| Missing/empty/non-string `code`, `redirect_uri`, or `code_verifier` (`authorization_code`) | `400` | `invalid_request` |
| `authorization_code` `redirect_uri` not registered for client | `400` | `invalid_request` |
| `authorization_code` invalid/unknown/expired/mismatched code, client, redirect, or PKCE verifier | `401` | `invalid_grant` |
| Missing/empty/non-string `refresh_token` | `400` | `invalid_request` |
| `refresh_token` invalid/unknown/expired or wrong client | `401` | `invalid_grant` |
| OIDC grant when not `http_auth` or OIDC configuration absent | `409` | `auth_options_changed` |
| OIDC grant missing/empty/non-string `code`, `redirect_uri`, `code_verifier`, or `nonce` | `400` | `invalid_request` |
| OIDC grant `redirect_uri` not registered for client | `400` | `invalid_request` |
| OIDC provider/ID-token failures | `400`/`401`/`502` | `unsupported` / `invalid_grant` / `network_failure` per the OIDC table above |
| None grant when not `auth_type=none` | `409` | `auth_options_changed` |
| Missing/disabled/missing-username user or failed OIDC user resolution | `403` | `account_unavailable` |
| Success | `200` | token response JSON |

### Authorize browser endpoint

| Condition | Status | Body / Location |
| --- | --- | --- |
| Unauthenticated `GET` (Form/HTTP auth) | FreshRSS login/SSO flow | FreshRSS login/SSO page or redirect preserving original request |
| Unregistered/missing `client_id`, unregistered/missing `redirect_uri`, malformed client config | `400` | `text/plain` `Bad Request!` (no redirect) |
| Missing/invalid `response_type`, `state`, `code_challenge`, or `code_challenge_method` after valid client/redirect | `302` | `Location: <redirect_uri>?error=invalid_request[&state=<state>]`, empty body, `Cache-Control: no-store` |
| Missing FreshRSS username after access check | `403` | `text/plain` `Forbidden!` |
| Approval `GET` | `200` | HTML approval page with hidden params and `_csrf` |
| Approval `POST` missing/wrong `_csrf` | `302` (FreshRSS global CSRF guard; controller fallback `403`) | `Location: /i/?c=error&code=403&rid=...`, empty body; fallback plain `Bad Request!` |
| Approval `POST` `decision=deny` with valid CSRF | `302` | `Location: <redirect_uri>?error=access_denied&state=<state>`, empty body, `Cache-Control: no-store` |
| Approval `POST` `decision=approve` with valid CSRF | `302` | `Location: <redirect_uri>?code=<code>&state=<state>`, empty body, `Cache-Control: no-store` |
| Approval `POST` invalid authorize params after valid client/redirect (with valid CSRF) | `302` | `Location: <redirect_uri>?error=invalid_request[&state=<state>]`, empty body |
| Approval `POST` missing/other `decision` with valid CSRF | `400` | `text/plain` `Bad Request!` |
| Authorization code store failure | `500` | `text/plain` `Internal Server Error!` |
| Other method reaching the controller | `405` | `text/plain` `Method Not Allowed!` (FreshRSS may reject earlier) |

### Userinfo and revocation

| Condition | Status | Body |
| --- | --- | --- |
| `userinfo` non-`GET` | `405` | `{"error":"unsupported"}` |
| `userinfo` missing/malformed/unknown/expired/revoked token or unavailable user | `401` | `{"error":"session_expired"}` |
| `userinfo` valid bearer | `200` | `{"sub","preferred_username","name"}` |
| `revoke` non-`POST` | `405` | `{"error":"unsupported"}` |
| `revoke` no bearer and missing/empty form `token` | `400` | `{"error":"invalid_request"}` |
| `revoke` unknown/malformed/repeated token, or successful revocation | `204` | empty body |

## Security and trust model

- **Admin-registered trusted clients.** Client IDs are public identifiers configured by the FreshRSS administrator. The administrator decides which applications may authenticate through the bridge and which exact redirect URIs are acceptable. There is no self-service or dynamic client registration.
- **Public clients and PKCE.** No client secret or client authentication exists, so every client is a public client. Authorization codes are bound to an exact redirect URI, client ID, and mandatory S256 PKCE challenge; the token exchange requires the matching `code_verifier`. The approval page shows the admin-supplied client display name and the signed-in FreshRSS user, and the CSRF-protected POST requires explicit approval.
- **Exact redirect allowlist.** Only exact registered redirect URIs receive authorization codes or error redirects. Invalid client/redirect combinations fail with a plain `400` on the FreshRSS origin instead of redirecting, preventing open-redirect and code-leakage via unregistered callbacks. The permit-list must be curated by the administrator; the implementation accepts non-loopback `http://` redirects and custom schemes without a dot (see limits).
- **Custom schemes and loopback callbacks.** Native apps commonly use a private-use URI scheme (for example `dev.calmcolumn.reader://auth/callback`). OS scheme registration can be claimed by multiple applications on some platforms, and shared/custom schemes are not proof of app identity; the approval page and exact allowlist are the trust boundary. Loopback callbacks must also be registered exactly, including port and path; a client cannot register an arbitrary ephemeral port at runtime. HTTPS redirect URIs are the preferred choice where available. Loopback HTTP is suitable for local testing; deploy the FreshRSS site and token endpoints over HTTPS outside local testing, since bearer tokens, authorization codes, and refresh tokens are bearer credentials.
- **Approval and CSRF.** The approval page is only shown inside an authenticated FreshRSS browser session. FreshRSS's global CSRF validation protects every POST, and the extension checks it again before creating a code. Denial never creates a code and returns `access_denied` with the client's state. Redirect and plain error responses exit before FreshRSS renders its layout, keeping bodies clean.
- **Token handling.** Authorization codes, access tokens, and refresh tokens are generated from 256 bits of randomness, are opaque to clients, and are stored only as SHA-256 hashes under `data/extensions-data/ClientAuth` with `0700` directory and `0600` file permissions. Codes expire after 120 seconds and are single-use; access tokens last 1 hour; refresh tokens last 30 days. Refresh rotates and invalidates the prior pair; revocation removes the linked access and refresh tokens. Raw tokens are not part of stored records.
- **FreshRSS access rules.** The authorize endpoint requires an authenticated FreshRSS browser session and rejects a missing username. Token issuance, refresh, none-grant issuance, OIDC resolution, and userinfo check that the FreshRSS user exists and is enabled (`FreshRSS_user_Controller::checkUsername` and the user configuration's `enabled` flag). Disabled or removed users are rejected on the next token/refresh/userinfo use; userinfo deletes a stored token when its user is no longer enabled. OIDC auto-registers only when FreshRSS's `http_auth_auto_register` is enabled. The bridge does not add an authorization layer beyond FreshRSS's user/account checks and the configured client allowlist.
- **FreshRSS API access.** FreshRSS `api_enabled` must be enabled for the JSON endpoints; disabling it returns FreshRSS's plain `503` and prevents metadata/token/userinfo/revocation use. The extension must also be present and enabled in FreshRSS system extensions.
- **OIDC credential boundary.** Direct OIDC sign-in reuses FreshRSS's existing web OIDC client. The administrator must add each client redirect URI to that IdP client's allowed redirect list. The client secret stays on the server, never appears in metadata or tokens, and code exchange happens server-side. Provider metadata and JWKS are fetched per flow. ID tokens are validated against the provider's JWKS and the expected issuer, audience/authorized party, nonce, subject, and expiry.
- **Token confidentiality.** Access and refresh tokens are bearer credentials. Any holder can use them until expiry or revocation (subject to the FreshRSS enabled-user check). Clients must store them in platform secure storage or equivalent, and deployments should use HTTPS and protect FreshRSS configuration/`_FILE` secrets from untrusted users. No built-in rate limiting exists; deployers and the web server/reverse proxy are responsible for request throttling, abuse protection, and login protections.

## Limits and future hardening

- **Client management:** no dynamic client registration, admin UI, or API for clients; configuration is static environment/file JSON. No per-client scopes, grants, permissions, or user allowlists; every registered client can request any enabled grant for the FreshRSS user who approves it.
- **Client authentication:** no confidential-client secret, mTLS, or signed client assertions; all clients are public and PKCE plus the approval page protect authorization. Future hardening could add optional confidential clients and per-client policy.
- **Redirect URI policy:** exact allowlist matching is the only check; non-loopback `http://` redirects and custom schemes without a dot are accepted. Future hardening can require HTTPS for non-loopback redirects, allow loopback HTTP for local testing, enforce reverse-DNS/dot schemes or claimed HTTPS/App Links, and support stronger client identity.
- **Custom-scheme/loopback limitations:** custom schemes rely on OS scheme exclusivity/ownership and can collide; loopback callbacks require the exact registered port/path rather than a dynamic port. Claimed HTTPS links or app-link verification are not supported.
- **Rate limiting and abuse controls:** the extension has no built-in rate limiter for authorize, token, userinfo, or revoke requests; deployers/web servers are responsible. Future work could add optional throttling/backoff.
- **Error/status compatibility:** the JSON error body contains only `error` (no `error_description`), status codes include extension-specific `401 invalid_grant`/`invalid_client`, `403 account_unavailable`, `409 auth_options_changed`, `502 network_failure`, and `405 unsupported`, and revocation returns `204` for unknown tokens. These choices are part of protocol 2 and differ from RFC 6749/7009 in places; future hardening should align standard OAuth error codes/statuses where applicable while versioning any breaking change.
- **OIDC configuration and caching:** OIDC reuses FreshRSS web OIDC settings and requires adding client redirect URIs to the FreshRSS IdP client. Provider metadata and JWKS are fetched per flow without caching; discovery failure makes metadata `oidc` null instead of distinguishing unconfigured from unreachable; `code_challenge_methods_supported` is not checked for S256; token-endpoint auth supports only `client_secret_basic`/`client_secret_post` selection. Future work can cache/refresh discovery and JWKS, distinguish unconfigured/unreachable provider state, validate provider capabilities, and offer dedicated `CLIENT_AUTH_OIDC_*` settings.
- **Revocation and user changes:** revocation is best effort with no remote retry (there is no upstream token to revoke for FreshRSS sessions/OIDC ID tokens); disabled users or password changes stop access at the next token/refresh/userinfo use rather than bulk-revoking stored tokens. Future work can retry failed cleanup and add bulk invalidation on user changes.
- **Storage and bodies:** token/code state is file-based under the FreshRSS data directory; token/revoke form bodies are capped at 65,536 bytes. No cleanup job is defined for expired records; expired records are ignored on use/deleted on rotation/revocation.
- **Protocol implementation scope:** the OAuth layer is bespoke and small; if grants, scopes, or dynamic registration grow, evaluate a maintained OAuth server library while keeping `firebase/php-jwt` or an equivalent ID-token library. Shared client-side OAuth mechanics across backends (PKCE/state generation, callback parsing, refresh rotation, revocation) can live behind a common boundary rather than being duplicated.

## Tests and verification

The extension has PHP unit tests under `../tests/unit/`, isolated fixtures under `../tests/fixtures/`, and black-box integration tests under `../tests/integration/`. CI runs lint for all non-vendor PHP/PHTML files, every `tests/unit/*Test.php`, and every `tests/integration/*Test.php`.

Unit and fixture coverage:

- `../tests/unit/ConfigTest.php` — client/redirect parsing and validation, OIDC URL validation.
- `../tests/unit/StoreTest.php` — token issuance/lookup, refresh rotation and old-pair rejection, code single-use.
- `../tests/unit/ApprovalFlowTest.php` — isolated controller fixture: login preservation, approval page escaping/CSRF, denial/approval redirects, unregistered redirect rejection.
- `../tests/unit/OidcTest.php` — mock IdP server: discovery/JWKS/token exchange, Basic versus `client_secret_post`, nonce validation, provider error classification.

Integration coverage against the pinned FreshRSS 1.31.0 Docker image (`freshrss/freshrss@sha256:31b0acfcb8e11600aa6ce697ff8d9d7ea620c85d766e5e764f487b433d20d066`):

- `../tests/integration/FreshRSSExtensionIntegrationTest.php` — install/API-enabled metadata shape for Form mode, CalmColumn metadata endpoint, end-to-end Form login → approval → code exchange → userinfo → refresh rotation → revocation, and error shapes.
- `../tests/integration/ClientAuthAuthorizeProtocolIntegrationTest.php` — authorize validation/error redirects, PKCE/state/response_type/method rejection, unregistered client/redirect plain errors, approval page fields/CSRF requirement, denial/approval redirects and clean bodies, redirect query handling.
- `../tests/integration/ClientAuthTokenProtocolIntegrationTest.php` — token endpoint method/body/field errors, unsupported grant, replay/single-use, wrong verifier/redirect/client, refresh rotation and wrong-client behavior, userinfo valid/missing/malformed/unknown/revoked, bearer and form revocation, idempotent/unknown revocation, linked pair invalidation, mode-incompatible grants.
- `../tests/integration/ClientAuthAuthModesIntegrationTest.php` — live no-auth mode metadata (`auth_type: none`, all grants listed, `oidc: null`) and `urn:freshrss:client-auth:none` token issuance/refresh/userinfo.
- `../tests/integration/ClientAuthInstallationIntegrationTest.php` — FreshRSS-level API-disabled `503`, disabled/uninstalled extension `404`, and enabled-but-missing extension `501` plain status/body checks.
- `../tests/integration/FreshRSSFixture.php` — shared container fixture, Form login/approval/token helpers, cleanup, and PHP log check.

Live external OIDC providers and live reverse-proxy HTTP-auth browser login are not automated in this repository; OIDC exchange/ID-token validation is covered with the local mock IdP in unit tests, and the shared authorize/approval/CSRF path is covered against real FreshRSS in Form mode. Verify live HTTP-auth SSO and external OIDC deployments manually.
