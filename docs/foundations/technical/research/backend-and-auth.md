# Backend, auth, and protocol research

Sources, implications, and separation of observed evidence from proposals for backend, authentication, and HTTP wire-contract decisions. Canonical behavior lives in the approved [Auth](../design/auth.md) and [Backend](../design/backend.md) docs and the [contracts](../../../../contracts/README.md); review decisions live in the [technical research index](README.md). Detailed reports: [GReader and FreshRSS](greader-and-freshrss.md), [GReader-compatible services](greader-compatible-services.md), [Reader API survey](reader-api-survey.md), [Feed standards and identity](feed-standards-and-identity.md), [Auth storage and device unlock](auth-storage-and-device-unlock.md), [Native OAuth/OIDC bridge](native-oauth-oidc-bridge.md), [HTTP wire contract](http-wire-contract.md), and [Backend contract architecture](backend-contract-architecture.md). All URLs used across sections are consolidated at [Source links](#source-links).

## Backend authentication and FreshRSS access modes

**Sources:** FreshRSS Admin manual *Access control* (form, HTTP, external/reverse-proxy, OIDC, no authentication); FreshRSS User manual *Mobile access* (API access + per-user API password); FreshRSS Developer manual *Google Reader compatible API implementation* (client login with username + API password); FreshRSS source `p/api/greader.php`, `p/api/.htaccess`, and `Docker/FreshRSS.Apache.conf`; local FreshRSS 1.31.0 Docker prototype observation.

**Observed:** FreshRSS offers three access-control modes: Form authentication (standard HTML form), HTTP Authentication (web-server credentials; reverse proxies can pass `REMOTE_USER`/`Remote-User`/`X-WebAuth-User`, and OIDC runs through HTTP authentication with a trusted proxy), and No Authentication (available but unsafe if the server is reachable). Mobile/native clients use FreshRSS's API access: the user enables API access and sets an API password in Profile; clients sign in with API address, username, and API password, separate from the main password.

**Implications:** connect to a reader by service representation and server address (representations map many-to-one to backend kinds; Version 0 exposes FreshRSS over GReader and the FreshRSS extension); sign-in is backend-directed with three UI modes — redirect (SSO/OIDC/reverse proxy), credentials (backend- or representation-defined fields, typically username/password or API password, with supplied labels/help), and none (no sign-in step). GReader Version 0 reader access maps to GReader API-password credentials through the approved [Auth](../design/auth.md) doc regardless of server web access-control mode; FreshRSS works through its standard GReader API. The FreshRSS extension representation provides native FreshRSS Form and HTTP browser redirects through FreshRSS, direct OIDC/SSO redirect using FreshRSS's OIDC configuration, and no-auth default-user sign-in; its pre-release v1 read-only API (subscriptions, views, delta sync, conditional reads, refresh) and adapter are implemented, while full reader-data/preferences state and migration remain deferred. Redirect is also a first-class option for the future fully self-hosted backend. Future backends use the same approved behavior and may offer multiple options per deployment. No SSO-only or passwordless assumption; account creation and password reset stay with the backend.

**FreshRSS API auth finding (prototype):** FreshRSS authenticates Google Reader API requests only through `Authorization: GoogleLogin auth=<user>/<hash>`, where the hash derives from the per-user API password (`p/api/.htaccess` maps that header to `REMOTE_USER`; the Docker reference config applies HTTP/OIDC auth to `p/i`, not the API directory). In a local FreshRSS 1.31.0 Docker check, a valid web form-login session cookie received `401` on `/api/greader.php/reader/api/0/user-info`; `ClientLogin` with the API password succeeded; a no-auth instance also returned `401` on that API without API auth.

**Implication:** FreshRSS web access-control mode (form, HTTP/OIDC, or none) does not by itself authorize reader API data; the API password remains required for API access, matching the approved Auth doc's GReader API-password reader access.

**FreshRSS extension auth evidence (2026-12-31):** FreshRSS OIDC runs through Apache `mod_auth_openidc` on `/i/` with callback `/i/oidc/` and `OIDC_*` environment configuration (provider metadata URL, client ID/secret, claim, scopes), while `p/api/misc.php` lives outside `/i/`, requires FreshRSS API access enabled, initializes a volatile session, and does not authenticate the user automatically. FreshRSS extension controllers run in the normal front controller flow with FreshRSS auth, allowing an extension to enforce `FreshRSS_Auth::hasAccess()`. A local FreshRSS 1.31.0 Docker prototype verified extension metadata reading the OIDC environment configuration, native Form credential verification through FreshRSS user/password checks, no-auth default-user sessions, and direct OIDC code exchange plus RS256 ID-token validation against a mock identity provider's JWKS. The extension remains responsible for enforcing FreshRSS access rules on its endpoints.

**Implications:** FreshRSS exposes web auth modes, not a general native-client auth API. A generic FreshRSS ClientAuth extension can expose registered clients, allowed redirect URIs, OAuth-style authorization/token/userinfo/revocation endpoints, and PKCE over FreshRSS's own auth rules; Otium's separate FreshRSS extension depends on that bridge's identities and currently implements the pre-release v1 read-only API (subscriptions, views, delta sync, conditional reads, refresh), while full reader-data/preferences state remains deferred. No generic local FreshRSS client-auth extension was found in the official extension directory or FreshRSS docs on 2026-12-31.

## Other self-hosted RSS backends and auth patterns

**Sources:** Miniflux API Reference, Configuration, and How-To's; Tiny Tiny RSS API Reference, Authentication and Authorization, and Global Configuration; CommaFeed README, configuration reference, and API-key authentication source; Nextcloud News API v1-3 and Nextcloud Authentication manual; Yarr documentation.

**Observed:** Miniflux's REST API accepts per-application API keys in `X-Auth-Token` (preferred) or HTTP Basic username/password; configuration supports OAuth2 (Google or generic OIDC), reverse-proxy header authentication (`AUTH_PROXY_HEADER` with trusted proxy networks), and WebAuthn/passkeys; `DISABLE_LOCAL_AUTH` hides the password form and rejects password authentication in the API Basic path, requiring API keys or another method. Tiny Tiny RSS has a stateful API: `login` returns a `session_id`, later JSON POST calls carry `sid`, explicit `logout`/`isLoggedIn` methods exist, API access can be enabled/disabled per user, and session cookie lifetime is configurable; bundled auth plugins are `auth_internal` (database, default) and `auth_remote` (external/remote identity, disabled by default). CommaFeed supports local accounts with encrypted cookie sessions (the cookie encryption key is random per startup unless configured, so sessions are invalidated on restart otherwise), OIDC login, and API keys generated/revoked from the authenticated profile; its API-key authentication mechanism applies `apiKey` query-parameter authentication to GET requests, while its Google Reader mechanism uses the API key as a token; unauthenticated server information reports whether OIDC is enabled. Nextcloud News is stateless per its API docs: clients send HTTP Basic username/password on every request (SSL strongly recommended), while Nextcloud owns accounts and authentication and documents app passwords for client login. Yarr documents Basic auth for remote access on a single-binary self-hosted app; its documentation does not describe a multi-user account model.

**Implications:** the Auth contract must treat credentials as ordered backend-defined fields (including token-only API keys/app passwords), keep session material opaque (cookie jars, session IDs, static credentials, or tokens), allow multiple or changeable auth options, support backend/IdP browser handoffs and redirect exchanges, distinguish session expiry from authorization/API-disabled failures, and report remote sign-out as ended/not supported/failed while always clearing local material. Existing servers are research input to check contract flexibility; they are not additional approved backend variants or planned adapters.

## GReader client library adoption

**Sources:** `greader_api` 0.8.0 crate metadata/README/source; NewsFlash repository; crate license and package dependencies.

**Observed:** `greader_api` 0.8.0 is a GPL-3.0-or-later Rust Google Reader API implementation used by NewsFlash, listing FreshRSS, FeedHQ, Inoreader, and The Old Reader as supported servers. It provides login/auth helpers, subscriptions, stream/items, tags, preferences, and OPML; uses async `reqwest` 0.13 with caller-supplied TLS-enabled client; does not enable a TLS backend itself; MSRV 1.88. Its `GReaderApi` embeds `AuthData::Google` with username/password/auth token/post token and automatically retries rejected requests through a stored-credential relogin. Its API surface also exposes unread-count helpers/models.

**Implications:** adopt `greader_api` for the GReader backend, switch the repository license to GPL-3.0-or-later, keep Auth as a mandatory app-facing boundary, and wrap the library in a private GReader session runtime: auth provider is the only component that logs in/validates/clears sessions; Backend adapter gets a data-only capability; runtime stores a token-only client after login so expiry maps to session expiry instead of silent re-authentication. Adapt the Auth/Backend traits and Tauri commands to async, and never call or surface unread-count helpers. See [research decisions](README.md) and the [GReader auth provider](../../../../backends/implementations/greader/auth/README.md).

## GReader-compatible service landscape

**Sources:** [GReader-compatible services research](greader-compatible-services.md) and its cited server/service docs and client source: FreshRSS, Miniflux, CommaFeed, Stringer, Fusion, RSSMonster, FeedHQ, Ebi Furai, FeedFerret, Konpeito, Near-RSS, TT-RSS FreshAPI, Inoreader, The Old Reader, BazQux, Birchfeed, Castor Feed, Feedmesh, Lion Reader; client evidence from RSS Guard, Read You, Fluent Reader, Newsboat, `greader_api`, and `google-reader-api-tests`.

**Observed:** GReader-compatible servers are a family of overlapping subsets, not one wire contract. Base paths, credential models (API password, integration password, API key, app password, account password, OAuth Bearer), token/CSRF rules, endpoint coverage, feed/item ID forms, pagination, timestamp/cutoff units, mutation limits, folders/labels, content fields, error shapes, and unknown-route behavior vary materially. Some servers return `200 []` for unknown routes or default unknown streams to the reading list; several require profile-specific IDs or timestamp units. Real clients encode server identity explicitly (separate FreshRSS/Inoreader/The Old Reader/etc. service types or settings).

**Implications:** GReader needs a shared transport/normalization core plus an explicit per-service behavior profile. App/core resolves a service representation to backend kind + profile and passes the profile (not the reader-facing service id) to the provider. Profiles carry base path, auth/token policy, ID/stream conventions, timestamp units, endpoint support/limits, and server-specific streams; optional read-only probing is only for safe feature discovery. Version 0 keeps only the FreshRSS-over-GReader profile until other profiles are implemented and tested.

## Auth and HTTP wire contract

**Sources:** FreshRSS Developer manual *Writing extensions* (extension controllers, hooks, and API endpoint support); FreshRSS source `p/api/misc.php` (extension API endpoint); OpenAPI Specification 3.2.1 (latest).

**Observed:** FreshRSS extensions can register controllers and hooks, and can expose an extension-owned API endpoint through the `ApiMisc` hook. `p/api/misc.php` serves `/api/misc.php/<Extension>/...` (or `?ext=`) only when FreshRSS API access and that extension are enabled; it loads system configuration and invokes the extension hook without authenticating the user automatically. OpenAPI is a language-agnostic interface description for HTTP APIs, covering operations, schemas, and HTTP security schemes.

**Implications:** keep authentication in the separate Auth docs rather than tying it to an HTTP API or data contract: auth varies independently by backend/deployment and may offer more than one method, and local or plain-FreshRSS auth is not necessarily HTTP API auth. Otium's own HTTP backend wire contract is OpenAPI-compatible and describes wire operations/security schemes only; it does not define the app's auth flow. A FreshRSS extension serving an Otium HTTP backend must enforce FreshRSS access-control itself and validate every access mode; this remains a risk to prototype before relying on it.

## Source links

- https://www.freshrss.org/
- https://freshrss.github.io/FreshRSS/en/admins/09_AccessControl.html
- https://freshrss.github.io/FreshRSS/en/admins/16_OpenID-Connect.html
- https://freshrss.github.io/FreshRSS/en/users/06_Mobile_access.html
- https://freshrss.github.io/FreshRSS/en/developers/06_GoogleReader_API.html
- https://freshrss.github.io/FreshRSS/en/developers/03_Backend/05_Extensions.html
- https://github.com/FreshRSS/FreshRSS/blob/edge/p/api/misc.php
- https://github.com/FreshRSS/FreshRSS/blob/edge/app/Models/Auth.php
- https://github.com/FreshRSS/FreshRSS/blob/edge/lib/Minz/Session.php
- https://github.com/FreshRSS/FreshRSS/blob/edge/p/api/greader.php
- https://github.com/FreshRSS/FreshRSS/blob/edge/p/api/.htaccess
- https://github.com/FreshRSS/FreshRSS/blob/edge/Docker/FreshRSS.Apache.conf
- https://crates.io/crates/greader_api
- https://gitlab.com/news-flash/greader_api/
- https://miniflux.app/docs/api.html
- https://github.com/miniflux/v2/blob/main/docs/configuration.md
- https://miniflux.app/docs/howto.html
- https://tt-rss.org/docs/API-Reference.html
- https://tt-rss.org/docs/Authentication-and-Authorization.html
- https://tt-rss.org/docs/Global-Config.html
- https://github.com/Athou/commafeed
- https://athou.github.io/commafeed/documentation/
- https://github.com/Athou/commafeed/blob/master/commafeed-server/src/main/java/com/commafeed/security/mechanism/ApiKeyAuthenticationMechanism.java
- https://github.com/Athou/commafeed/blob/master/commafeed-server/src/main/java/com/commafeed/security/mechanism/GoogleReaderAuthenticationMechanism.java
- https://nextcloud.github.io/news/development/api/api-v1-3/
- https://docs.nextcloud.com/server/stable/admin_manual/configuration_user/authentication.html
- https://nkanaev.github.io/yarr/en/
- https://spec.openapis.org/oas/latest.html
