# FreshRSS ClientAuth JSON API

Protocol 3 JSON API for authenticating clients through the FreshRSS ClientAuth extension. The API covers metadata discovery, token issuance and refresh, userinfo, and token revocation. Browser sign-in and consent use FreshRSS HTML pages and are outside this API.

- [openapi.yaml](openapi.yaml) — OpenAPI 3.1 definition of the protocol 3 JSON API.

## Versioning and compatibility

The wire protocol version is the integer `protocol` member returned by metadata discovery. This document defines protocol 3.

- Breaking or behaviorally incompatible changes to endpoints, request fields, response shapes, grants, redirects, status codes, or error codes increment `protocol`.
- Additive response fields that existing clients can ignore may be added within a protocol version.
- Clients validate required response members, ignore unknown additional JSON members, and reject a `protocol` value they do not support.
- `extension_version` is an informational semantic version for the installed extension and is not a compatibility gate.
- `fresh_rss_version` is an informational FreshRSS version string, or `null` when FreshRSS does not expose it; it is not a compatibility gate.

## Authentication modes and grants

The `auth_type` metadata member is `form`, `http_auth`, or `none`.

- `form` and `http_auth` use the browser authorization flow and the `authorization_code` token grant.
- `none` uses the `urn:freshrss:client-auth:none` token grant without browser credentials.
- `http_auth` with configured OIDC also uses the direct `urn:freshrss:client-auth:oidc` token grant.
- `refresh_token` works with tokens issued by any grant.

All clients are public clients: there is no client secret, client authentication, dynamic client registration, or per-client scope. PKCE `S256` is required for authorization code and direct OIDC flows. Unrecognized OAuth form parameters are ignored, including `scope`.

## Endpoints and routing

| Operation | Method | Path | Request | Success |
| --- | --- | --- | --- | --- |
| Metadata | `GET` | `/api/misc.php/ClientAuth/metadata` | None | `200` metadata JSON |
| Token | `POST` | `/api/misc.php/ClientAuth/token` | Form-encoded body, at most 65,536 bytes | `200` token JSON |
| Userinfo | `GET` | `/api/misc.php/ClientAuth/userinfo` | `Authorization: Bearer <access_token>` | `200` identity JSON |
| Revocation | `POST` | `/api/misc.php/ClientAuth/revoke` | Bearer credential or form-encoded token, at most 65,536 bytes when parsed | `200` empty body |

JSON API endpoints live under `/api/misc.php/ClientAuth/`. The request path must end with exactly `/ClientAuth/<action>` for `metadata`, `token`, `userinfo`, or `revoke`; missing, unknown, or extra path segments return `404` with `{"error":"unsupported"}`. The legacy query `action` parameter is ignored, and requests without the path action return `404` `unsupported`.

Each operation accepts only its listed method. Other methods return `405` with `{"error":"unsupported"}` and an `Allow` header naming the supported method. Routing is evaluated before method checks, so unknown paths return `404`.

Every response produced by the JSON handler carries `Cache-Control: no-store`, `Pragma: no-cache`, and `X-Content-Type-Options: nosniff`. JSON responses use `Content-Type: application/json; charset=UTF-8`; the empty `200` revocation response has no `Content-Type`.

Non-empty token and revocation form bodies require `Content-Type: application/x-www-form-urlencoded`; media-type parameters such as `charset` are accepted. A missing or different content type returns `400` `{"error":"invalid_request"}`. Form bodies larger than 65,536 bytes return `413` with `{"error":"internal"}`; an unreadable raw body returns `400` `internal`.

FreshRSS answers before the extension handler when API access is disabled, the extension is not enabled, or the extension has no available request handler. These responses are plain text, do not use the JSON handler's headers or body shape, and are:

| Condition | Status | Body |
| --- | --- | --- |
| Missing or empty extension name on `/api/misc.php` | `400` | `Bad Request!` |
| FreshRSS API access disabled | `503` | `Service Unavailable!` |
| Extension not enabled | `404` | `Not Found!` |
| Extension enabled but missing or not loadable | `501` | `Not Implemented!` |

## Metadata

`GET /api/misc.php/ClientAuth/metadata` is unauthenticated and returns the same metadata for all callers:

- `protocol`: integer wire protocol version, `3` for this protocol.
- `extension_version`: informational extension release version.
- `fresh_rss_version`: informational FreshRSS version string or `null`.
- `auth_type`: configured authentication mode: `form`, `http_auth`, or `none`. Clients reject unknown values.
- `grant_types`: always the four grant types `authorization_code`, `refresh_token`, `urn:freshrss:client-auth:oidc`, and `urn:freshrss:client-auth:none`, in that order. This is the extension's capability list, not a statement that every grant is usable in the configured mode.
- `oidc`: public OpenID Connect authorization settings, or `null` when OIDC is not configured, the authentication mode is not `http_auth`, or metadata discovery fails or yields an invalid authorization endpoint. When present it contains `authorization_endpoint`, `client_id`, and `scopes`, and never exposes the client secret, token endpoint, issuer, or JWKS URI.

A grant that is unavailable in the configured authentication mode returns `409` with `{"error":"auth_options_changed"}`.

## Browser authorization flow

`GET` or `POST /i/?c=ClientAuth&a=authorize` uses the FreshRSS browser session. In `form` and `http_auth` modes, an unauthenticated `GET` enters FreshRSS's login or SSO flow, preserving the authorize request so the browser returns to the approval page after sign-in. The `none` mode uses the `urn:freshrss:client-auth:none` token grant instead.

Required authorize parameters:

| Parameter | Requirement |
| --- | --- |
| `response_type` | Exactly `code`. |
| `client_id` | Registered client ID. |
| `redirect_uri` | Exact registered redirect URI for that client. |
| `state` | `^[A-Za-z0-9_-]{16,128}$`, generated by the client. |
| `code_challenge` | Exactly 43 URL-safe base64 characters (`^[A-Za-z0-9_-]{43}$`), the S256 PKCE challenge. |
| `code_challenge_method` | Exactly `S256`; `plain` and other values are rejected. |

Browser behavior:

- Methods other than `GET` and `POST` return plain `405` `Method Not Allowed!` with `Allow: GET, POST`, `Cache-Control: no-store`, and no layout HTML.
- `POST` requires FreshRSS's CSRF token; a missing or invalid token is rejected before the extension handler.
- An invalid or unregistered `client_id` or `redirect_uri`, or malformed client configuration, returns plain `400` `Bad Request!` with no redirect.
- With a valid client and redirect URI, an invalid or missing `response_type`, `state`, `code_challenge`, or `code_challenge_method` redirects with `302` to the exact registered `redirect_uri` with `error=invalid_request`; `state` is echoed when non-empty and omitted when empty or missing.
- An authenticated session with no username returns plain `403` `Forbidden!`.
- For `POST`, `decision=deny` redirects with `error=access_denied` and the non-empty `state`; `decision=approve` creates an authorization code and redirects with `code` and `state`; any other or missing decision returns plain `400` `Bad Request!`. A code-store failure returns plain `500` `Internal Server Error!`.
- For `GET`, the approval page renders with `Cache-Control: no-store`, names the client and FreshRSS account, and contains hidden CSRF and authorize parameters in a `POST` form.

Redirects use `302`, an empty body, and `Cache-Control: no-store`. Query parameters are appended to the registered redirect URI with `?` when it has no query, with no extra separator when it already ends in `?` or `&`, and otherwise with `&`. Registered redirect URIs cannot contain fragments.

Authorization codes are opaque, single-use, expire after 120 seconds, and are bound to the FreshRSS username, `client_id`, `redirect_uri`, and `code_challenge`.

## Token endpoint and grants

`POST /api/misc.php/ClientAuth/token` requires a form-encoded body; an empty body is treated as missing fields. Validation order is method, form body size, content type and parsing, required non-empty string `grant_type`, required non-empty string `client_id`, registered client, then grant-specific fields and rules. Unknown grants are answered after client lookup, so an unknown client with an unsupported grant returns `invalid_client`. An unknown `client_id` returns `400` `{"error":"invalid_client"}`; an unknown `grant_type` returns `400` `{"error":"unsupported_grant_type"}`; a missing, empty, or non-string required field returns `400` `{"error":"invalid_request"}`.

A successful token response has exactly `access_token`, `token_type` (`Bearer`), `expires_in`, and `refresh_token`. Access tokens expire after 1 hour (`expires_in: 3600`), refresh tokens expire after 30 days, and refresh rotates the token pair. Access and refresh tokens are opaque bearer credentials. No `scope`, `id_token`, `expires_at`, or refresh-expiry field is returned.

### Authorization code

Fields: `grant_type=authorization_code`, `client_id`, `code`, `redirect_uri`, and `code_verifier`.

- `redirect_uri` must exactly match a registered redirect URI for the client; otherwise `400 invalid_request` before code lookup.
- `code` must be 32–128 URL-safe characters and `code_verifier` 43–128 URL-safe characters; otherwise `400 invalid_request`.
- The code must exist, be unexpired, belong to the same client, have been issued for the same `redirect_uri`, and match `SHA-256(code_verifier)` encoded as base64url (S256).
- A successful exchange, expiry, or mismatch against the stored record consumes and deletes the code, with failures returning `400 invalid_grant`. Requests rejected before lookup do not consume a valid code.
- After the code is consumed, the FreshRSS account must exist and be enabled; otherwise the response is `403 account_unavailable`.

### Refresh token

Fields: `grant_type=refresh_token`, `client_id`, and `refresh_token`.

The refresh token must exist, be unexpired, and belong to `client_id`; otherwise `400 invalid_grant`. A wrong-client attempt returns `invalid_grant` without invalidating the token; an expired token removes its stored pair. Successful refresh rotates the pair: the previous access and refresh tokens become invalid. If the FreshRSS user is missing or disabled, the newly issued pair is revoked and the response is `403 account_unavailable`.

### Direct OpenID Connect

Fields: `grant_type=urn:freshrss:client-auth:oidc`, `client_id`, `code`, `redirect_uri`, `code_verifier`, and `nonce`.

This grant requires `auth_type=http_auth` and FreshRSS OIDC configuration; otherwise the response is `409 auth_options_changed`. `redirect_uri` must be registered for the client. The client obtains the provider authorization code by redirecting the browser to the metadata `authorization_endpoint` with `response_type=code`, `client_id`, registered `redirect_uri`, `scope`, `state`, `nonce`, `code_challenge`, and `code_challenge_method=S256`, verifies `state` itself, and submits the matching `nonce` to the token endpoint.

The extension exchanges the code server-side with the FreshRSS OIDC client, fetches provider metadata and JWKS, and validates the ID token signature, issuer, audience and authorized party, nonce, subject, and expiry. FreshRSS user resolution accepts an existing enabled user, or creates one only when FreshRSS `http_auth_auto_register` is enabled.

Provider and ID-token failures map to:

| Condition | Status | Error |
| --- | --- | --- |
| Provider token endpoint `4xx` JSON with `error` `invalid_grant` or `access_denied` | `400` | `invalid_grant` |
| Provider token endpoint `4xx` JSON with any other non-empty `error` | `400` | `unsupported` |
| Provider token endpoint `4xx` without JSON error, or `5xx` | `502` | `network_failure` |
| Provider metadata/JWKS HTTP, JSON, missing-field, invalid-`keys`, or URL failure; token response not JSON or missing `id_token` | `502` | `network_failure` |
| Invalid ID token format, algorithm, key or signature, key lookup, issuer, audience or authorized party, nonce, subject, or expiry | `400` | `invalid_grant` |
| OIDC mode or configuration changed or unavailable during exchange | `409` | `auth_options_changed` |
| Missing or invalid claim, or FreshRSS user resolution failure | `403` | `account_unavailable` |

### No-authentication

Fields: `grant_type=urn:freshrss:client-auth:none`, `client_id`.

This grant requires `auth_type=none`; otherwise the response is `409 auth_options_changed`. It signs in as FreshRSS's configured default user without credentials. A missing, invalid, or disabled default user returns `403 account_unavailable`. No password grant or implicit flow is exposed.

## Userinfo

`GET /api/misc.php/ClientAuth/userinfo` requires `Authorization: Bearer <access_token>`. On success it returns `sub`, `preferred_username`, and `name`, each containing the FreshRSS username.

The FreshRSS user is rechecked on every request. Missing, malformed, URL-invalid, non-Bearer, unknown, expired, or revoked tokens, and tokens whose FreshRSS user is missing or disabled, return `401` with `{"error":"session_expired"}` and `WWW-Authenticate: Bearer`. A stored token for a missing or disabled user is deleted. Other methods return `405` `{"error":"unsupported"}` with `Allow: GET`.

## Revocation

`POST /api/misc.php/ClientAuth/revoke` takes the token from `Authorization: Bearer <token>` or, when no bearer credential is present, from the form-encoded `token` parameter.

- When the `Authorization` header contains a `Bearer` credential, including a malformed or URL-invalid token, that credential is treated as the submitted token and the form body is not consulted; malformed, URL-invalid, and unknown tokens are a successful no-op.
- Without a bearer credential, the form `token` parameter must be a non-empty string; missing, empty, or non-string values return `400` `{"error":"invalid_request"}`.
- Revoking an access token deletes it and its linked refresh token; revoking a refresh token deletes it and its linked access token. Stored records are removed whether or not the token is expired.
- Unknown, malformed, already-revoked, or repeated tokens return `200` with an empty body and no `Content-Type`; revocation is idempotent and does not disclose token validity. Unrecognized form parameters, including `token_type_hint`, are ignored.
- Other methods return `405` `{"error":"unsupported"}` with `Allow: POST`.

## Error responses

JSON API errors have the body `{"error":"<code>"}` with one stable error code and no `error_description`. All JSON handler error responses carry the JSON handler headers described above; only `401` adds `WWW-Authenticate: Bearer`, and only `405` adds `Allow`.

| Status | Error | Conditions |
| --- | --- | --- |
| `400` | `invalid_request` | Missing, empty, or malformed required field; unregistered redirect URI; wrong or missing form content type; missing revocation token |
| `400` | `invalid_client` | Unknown client ID |
| `400` | `invalid_grant` | Invalid, expired, replayed, or mismatched authorization code or refresh token; invalid OIDC ID token or provider `invalid_grant`/`access_denied` |
| `400` | `unsupported_grant_type` | Unknown grant type after client lookup |
| `400` | `unsupported` | OIDC provider returned another OAuth error |
| `401` | `session_expired` | Userinfo bearer credential is missing, malformed, unknown, expired, revoked, or its FreshRSS account is unavailable |
| `403` | `account_unavailable` | FreshRSS account is missing, disabled, or unavailable |
| `404` | `unsupported` | Missing, unknown, or extra path route |
| `405` | `unsupported` | Method not allowed for the operation |
| `409` | `auth_options_changed` | Grant is unavailable in the configured authentication mode, or OIDC configuration changed during exchange |
| `413` | `internal` | Form body exceeds the size limit |
| `500` | `internal` | Unexpected server failure, unreadable form body, or malformed client configuration |
| `502` | `network_failure` | OIDC provider metadata, JWKS, or token exchange failed |

The FreshRSS-level plain-text responses before the extension handler are listed under [Endpoints and routing](#endpoints-and-routing).
