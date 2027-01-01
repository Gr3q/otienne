> **Status:** Research report (2026-12-30) — cited evidence and proposals, not approved design direction. See [README](README.md) for the research index and the approved [Auth](../design/auth.md) / [Backend](../design/backend.md) docs for canonical behavior; implementation profile decisions live in [the GReader backend README](../../../../backends/implementations/greader/README.md).

# GReader-compatible RSS services and backend boundary

- **Date:** 2026-12-30
- **Question:** what existing GReader-compatible RSS servers and services exist, how much do they diverge, and must the backend know the selected service representation?
- **Method:** three parallel source reviews of official docs, maintainer repositories, and client implementations. Findings are documentation/source verified, not live interoperability tests.

## Decision summary

**The backend must be aware of an explicit behavior profile, but not the reader-facing service identity.**

GReader is not one wire contract; it is a family of overlapping subsets of an undocumented protocol. Base paths, credential models, token/CSRF rules, endpoint coverage, IDs, timestamp units, content fields, error shapes, and unknown-route behavior all vary in ways that cannot be safely inferred at runtime.

Recommended boundary:

- **Service representation** is what the reader selects (for example `FreshRSS (GReader)`). App/core owns its display metadata, data-location help, and representation-specific presentation help.
- **Backend kind + backend profile** is what app/core resolves the representation to. The provider receives the resolved profile and backend target, not the reader-facing service id.
- A shared GReader transport core can handle common normalization (ClientLogin header format, `T` form token, opaque continuations/ids, summary/content selection, error categories), while the profile carries the behavior that cannot be universally guessed: base path, credential/auth mode, action-token policy, endpoint support, feed/item ID conventions, timestamp/cutoff units, limits, and server-specific streams/extensions.
- Probes are acceptable only for read-only optional feature discovery, with shape checks; they cannot determine dangerous semantics such as `mark-all-as-read` units or missing endpoints because some servers return `200 []` or silently fall back to the full reading list.
- Adding a GReader-compatible service requires a tested profile (or a separate provider if the profile is too different); an implementation exposes only profiles whose behavior has been implemented and tested.

## Classification

### Native self-hosted GReader implementations

| Server | Notes |
| --- | --- |
| **FreshRSS** | Mature, richest reference; separate API password; deterministic non-expiring token; FreshRSS state streams and labels; OPML; no GReader preferences/search. |
| **Miniflux** | Deliberately partial subset; separate integration credentials; missing `stream/contents`, unread-count, OPML; unknown routes return `200 []`. |
| **CommaFeed** | Native support added in 7.3.0 (2026-08-11); API key auth; base `/rest/googlereader`; narrow endpoint set; unknown streams fall back to reading list. |
| **Stringer** | `/greader` base; per-account app password; folders only; no personal labels. |
| **Fusion** | Single-user; root base; stateless HMAC token; limited subset; no OPML. |
| **RSSMonster** | `/api/greader`; account password; action token required on writes; URL-based feed IDs. |
| **FeedHQ** | Root base; separate user + POST token; XML/JSON/Atom negotiation; detailed docs but legacy source/docs. |
| **Ebi Furai** | Per-app app passwords; `/api/greader.php` alias; summary-only content; no GReader OPML. |
| **FeedFerret** | Versioned HMAC tokens; categories + personal labels; preferences; OPML; docs/source discrepancies on limits/unknown streams. |
| **Konpeito** | Single-user Cloudflare Workers; access token; path-only streams; no OPML/preferences. |
| **Near-RSS** | Experimental, last pushed 2022; minimal endpoints; non-standard `SID`/ID handling. |

### Plugin-only and non-GReader

- **Tiny Tiny RSS** exposes its own JSON API and Fever plugin; GReader support comes only from the third-party **FreshAPI** plugin.
- **Nextcloud News**, **Feedly**, **NewsBlur**, and **Feedbin** expose their own REST APIs, not GReader endpoints.

### Hosted GReader-family services

- **Inoreader:** GReader-shaped API at `/reader/api/0`, but new integrations must use OAuth 2.0 Bearer; legacy ClientLogin is closed to new apps. Scopes, zones, rate limits, active searches, and preference extensions.
- **The Old Reader:** `/reader/api/0`, ClientLogin username/password; BSON ObjectIds for user/item/feed IDs; JSON only; old README.
- **BazQux:** near-copy of Google Reader API at `/reader/api/0`; login token expires after 14 days; paid/trial accounts; 500-item feed truncation; custom login-error header.
- **FeedHQ:** hosted + open-source; ClientLogin + required short-lived POST token; single label per feed.
- **Birchfeed:** FreshRSS-compatible subset; API key as password; arrival-clock timestamps; read/starred only; explicit omissions.
- **Castor Feed / Feedmesh / Lion Reader:** self-reported GReader/FreshRSS-style sync; official pages describe auth and sync behavior but not full endpoint specs; endpoint details unverified.
- **Feedly / NewsBlur / Feedbin:** not GReader-compatible per official APIs.

## Variance that forces an explicit profile

| Area | Verified variation |
| --- | --- |
| **Base path** | `/api/greader.php` (FreshRSS), `/rest/googlereader` (CommaFeed), `/greader` (Stringer), `/api/greader` (RSSMonster/FeedFerret), root `/accounts/ClientLogin` + `/reader/api/0` (Fusion, FeedHQ, The Old Reader, BazQux, Near-RSS), custom deployment prefixes. |
| **Credentials** | FreshRSS API password; Miniflux integration username/password; CommaFeed API key; Stringer/Ebi Furai app passwords; The Old Reader/BazQux/FeedHQ account passwords; Fusion single password; Inoreader OAuth Bearer; Castor/Feedmesh/Lion Reader email + sync password/token. |
| **Auth/token mechanics** | `GoogleLogin auth=` exact header; username-prefixed vs unprefixed tokens; deterministic vs random vs session-backed vs versioned HMAC tokens; 14-day expiry (BazQux), 7-day tokens (FeedHQ), OAuth refresh (Inoreader). |
| **Action token `T`** | Required and validated (RSSMonster, FeedHQ); validated-if-supplied with compatibility bypasses (FreshRSS, CommaFeed, FeedFerret); returned but unvalidated (Stringer, TT-RSS FreshAPI, Ebi Furai, Konpeito, Near-RSS); auth token reused (Miniflux, Fusion). |
| **Endpoint coverage** | Miniflux lacks `stream/contents`, unread-count, OPML; CommaFeed lacks quickadd/rename/disable/OPML; Fusion/Ebi Furai/Konpeito lack OPML/preferences; Near-RSS lacks most endpoints. |
| **Unknown routes/streams** | Miniflux/Fusion return `200 []` for unknown API routes; CommaFeed and Konpeito default unknown streams to reading list; Near-RSS falls back to all items. |
| **Feed/item IDs** | FreshRSS numeric/URL feed IDs + microsecond item IDs; The Old Reader 24-hex BSON ObjectIds; CommaFeed numeric streams; RSSMonster URL-encoded feed IDs; long/short hex/decimal item forms differ per endpoint; Miniflux subscribe vs edit feed-ID spelling differs. |
| **Pagination** | Numeric DB ID (FreshRSS, CommaFeed, TT-RSS, Stringer), page token (FeedHQ), opaque cursor (FeedFerret, Konpeito), timestamp:ID (RSSMonster), offsets (some starred/Miniflux). |
| **Timestamps/cutoffs** | `ot`/`nt`/`ts` may mean publication, insertion, arrival, or discovery time; units vary (seconds, ms, µs, sometimes adaptive or docs/code mismatch). `mark-all-as-read` `ts` is µs on several servers, seconds-or-µs on Inoreader, documented as ns with a µs example on The Old Reader. |
| **Mutation/read rules** | Miniflux supports read/kept-unread/starred and rejects conflicts; Birchfeed only read/starred; age limits on marking unread differ (Inoreader, Castor, Feedmesh); BazQux recommends full ID-list sync and truncates feeds to 500; some servers auto-mark old items read, others explicitly do not. |
| **Folders/labels** | Single category per feed on most; FreshRSS/FeedFerret/FreshAPI support personal article labels; shared `user/-/label/` namespace precedence differs; Inoreader distinguishes tags/folders/active searches; Konpeito permits multiple feed tags. |
| **Content/errors** | `summary` only vs `content` + `summary`; FreshRSS compat caps summary and omits `updated`; errors are plain text, JSON `error_message`, `{errors:[...]}`, `Error=...`, XML, plain `OK`; bad-token headers differ (`Google-Bad-Token` vs `X-Reader-Google-Bad-Token`). |

## Client evidence

Real clients encode service identity rather than treating GReader as universal:

- **RSS Guard** enumerates FreshRSS, The Old Reader, BazQux, Reedah, Inoreader, Miniflux, and Other; appends `api/greader.php/` only for FreshRSS; uses OAuth Bearer for Inoreader.
- **Read You** separates FreshRSS from generic Google Reader and branches FreshRSS read-ID sync.
- **Fluent Reader** separates GReader and Inoreader and has a `useInt64` workaround for The Old Reader IDs.
- **greader_api** separates `AuthData::Google` and `AuthData::Inoreader`, but exposes server-only endpoints unconditionally.
- **Newsboat** has separate FreshRSS, The Old Reader, Inoreader, and FeedHQ implementations; Miniflux uses its native API.

## Safe normalization vs profile-specific behavior

Generic GReader core can normalize ClientLogin request/response parsing without assuming `/` in `Auth`, `GoogleLogin auth=` header handling, `T` form submission/retry, `summary`/`content` fallback, date-field mapping, opaque ID/continuation pass-through, 429/503 handling, and closed error-category mapping.

Profile-specific behavior that must be explicit:

- base path and endpoint composition;
- credential model and auth flow (API password, integration password, API key, account password, OAuth/app headers);
- action-token policy and token expiry/renewal rules;
- feed/item ID conventions and accepted ID forms;
- `ot`/`nt`/`ts` units and timestamp semantics;
- endpoint support and limits;
- server-specific streams/states/extensions;
- error/status mappings and unknown-route fallbacks.

Runtime probes must be read-only and shape-checked. A `200 []` cannot prove endpoint support and a returned token endpoint cannot prove `T` is validated. Mutation probes are destructive.

## Unresolved / unverified

- The Old Reader `mark-all-as-read` `ts` units: docs say nanoseconds, example is microseconds — needs live test.
- FreshRSS `ts` source comment says nanoseconds while SQL/clients use microseconds — needs live conformance pin.
- Inoreader legacy ClientLogin behavior and live token/expiry details.
- Feedly legacy/undocumented GReader compatibility: current official docs describe its own v3 API only; absence is not proof of no hidden endpoint.
- CommaFeed real-world client interoperability (routes/auth source verified, live clients not tested).
- Castor Feed, Feedmesh, Lion Reader endpoint-level behavior (service pages only).
- FeedFerret docs/source disagreements on limits, unknown streams, and OPML endpoints; RSSMonster fixtures are source-derived, not live captures.

## Sources

### Self-hosted

- FreshRSS: [GReader API docs](https://freshrss.github.io/FreshRSS/en/developers/06_GoogleReader_API.html), [mobile access](https://freshrss.github.io/FreshRSS/en/users/06_Mobile_access.html), [source](https://github.com/FreshRSS/FreshRSS/blob/edge/p/api/greader.php)
- Miniflux: [GReader docs](https://miniflux.app/docs/google_reader.html), [maintainer reference](https://github.com/miniflux/v2/blob/main/internal/googlereader/README.md), [handler](https://github.com/miniflux/v2/blob/main/internal/googlereader/handler.go)
- CommaFeed: [README](https://github.com/Athou/commafeed/blob/master/README.md), [auth mechanism](https://github.com/Athou/commafeed/blob/master/commafeed-server/src/main/java/com/commafeed/frontend/security/mechanism/GoogleReaderAuthenticationMechanism.java), [GReader resource](https://github.com/Athou/commafeed/blob/master/commafeed-server/src/main/java/com/commafeed/frontend/resource/googlereader/GoogleReaderREST.java)
- Stringer: [repository](https://github.com/stringer-rss/stringer)
- Fusion: [repository](https://github.com/0x2E/fusion), [GReader handler](https://github.com/0x2E/fusion/blob/main/backend/internal/handler/greader.go)
- RSSMonster: [API docs](https://github.com/pietheinstrengholt/rssmonster/blob/master/docs/google-reader-api.md)
- FeedHQ: [API docs](https://feedhq.readthedocs.io/en/latest/api/reference.html), [repository](https://github.com/feedhq/feedhq)
- Ebi Furai: [repository](https://github.com/trapassati/ebi-furai)
- FeedFerret: [compatibility doc](https://github.com/moby3012/feedferret/blob/main/docs/google-reader-api.md), [repository](https://github.com/moby3012/feedferret)
- Konpeito: [repository](https://github.com/shikakun/konpeito)
- Near-RSS: [repository](https://github.com/nearsyh/near-rss)
- Tiny Tiny RSS FreshAPI: [plugin list](https://github.com/tt-rss/tt-rss/wiki/Plugins), [FreshAPI](https://github.com/eric-pierce/freshapi)
- Nextcloud News: [API docs](https://nextcloud.github.io/news/development/api/api-v1-3/), [routes](https://github.com/nextcloud/news/blob/master/appinfo/routes.php)

### Hosted

- Inoreader: [developer portal](https://www.inoreader.com/developers), [OAuth](https://www.inoreader.com/developers/oauth), [stream contents](https://www.inoreader.com/developers/stream-contents), [item IDs](https://www.inoreader.com/developers/stream-items-ids)
- The Old Reader: [API README](https://github.com/theoldreader/api)
- BazQux: [API README](https://github.com/bazqux/bazqux-api)
- Birchfeed: [developer page](https://birchfeed.app/developers)
- Castor Feed: [sync help](https://castorfeed.com/help/sync)
- Feedmesh: [reader apps page](https://feedmesh.com/developers/reader-apps)
- Lion Reader: [integrations page](https://lionreader.com/demo/subscription/integrations?entry=google-reader-api)
- Feedly: [API introduction](https://developers.feedly.com/reference/introduction)
- NewsBlur: [API docs](https://www.newsblur.com/api)
- Feedbin: [API repository](https://github.com/feedbin/feedbin-api)

### Client evidence

- [greader_api](https://gitlab.com/news-flash/greader_api/) and local crate 0.8.0 source
- [RSS Guard GReader source](https://github.com/martinrotter/rssguard/tree/master/src/librssguard-greader)
- [Read You GoogleReader service](https://github.com/ReadYouApp/ReadYou/blob/main/app/src/main/java/me/ash/reader/domain/service/GoogleReaderRssService.kt)
- [Fluent Reader GReader service](https://github.com/yang991178/fluent-reader/blob/master/src/scripts/models/services/greader.ts)
- [google-reader-api-tests](https://github.com/VaclavSynacek/google-reader-api-tests)
