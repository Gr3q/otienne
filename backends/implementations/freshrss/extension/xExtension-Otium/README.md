# FreshRSS Otium extension

MIT-licensed; see [LICENSE](LICENSE).

FreshRSS backend extension implementing the pre-release v1 Otium HTTP backend read contract for the `FreshRSS (extension)` service. It relies on the sibling [ClientAuth extension](../xExtension-ClientAuth/README.md) for bearer token validation and enabled-user checks. FreshRSS's misc API enables only the extension being called, so Otium loads ClientAuth's autoloader itself and reports an internal problem when the auth extension is missing. Install both extensions.

The version 0.2.0 API mounts at `/api/misc.php/Otium/v1/...`. Responses send `Cache-Control: no-store` and `X-Content-Type-Options: nosniff`. Errors are RFC 9457 `application/problem+json` with stable type `urn:otium:problem:<kebab>`, a title, status, and closed `code` member. Data routes require a ClientAuth `Authorization: Bearer` token and scope results to that enabled FreshRSS user; user IDs never appear in paths.

## Endpoints

- `GET /v1/service` (unauthenticated) returns service identity `freshrss-extension`, contract `otium-backend` major 1 revision 1, implementation `xExtension-Otium` version 0.2.0, and page limits (default 50, max 200).
- `GET /v1/capabilities` (unauthenticated) returns additive capability flags; `serverPreferences` reports `available: false`.
- `GET /v1/subscriptions` returns `{ "items": [...] }` from FreshRSS feeds. Each source has an opaque stable `sourceId` (`src_` plus a SHA-256 prefix), title, and optional `siteUrl`, `feedUrl`, and `iconUrl`; missing optional fields are omitted and backend numeric IDs are never exposed.
- `GET /v1/articles?view=feed&showRead=true|false&limit=1..200&cursor=opaque` returns newest-first article summaries for the Feed view. `view` defaults to `feed` and any other value is rejected; `showRead` defaults to `false`; `limit` defaults to 50. The opaque cursor is passed through `links.next` as a relative URI. Items carry an opaque `articleId` (`art_` plus a SHA-256 prefix), `sourceId`, title, UTC `publishedAt`, optional plain-text `excerpt` up to 240 characters, optional `originalUrl`, and `state` (`readingState` unread or read, `readLater`, `starred`, `dismissed`; `readLater` and `dismissed` currently report false). No unread, hidden, omitted, or total counts are returned.
- `POST /v1/refresh` with an optional JSON body `{ "sourceIds": [...] }` explicitly runs FreshRSS's own feed actualization for all feeds when `sourceIds` is omitted or for the selected valid source IDs, stores a job record under `data/extensions-data/Otium/jobs`, and returns `202` with `{ "jobId": "..." }`. The current implementation runs actualization before returning, so jobs are normally already `completed`; `running`/`failed` remain in the contract for future background execution. The current implementation runs actualization before returning, so jobs are normally already `completed`; `running`/`failed` remain in the contract for future background execution.
- `GET /v1/refresh/{jobId}` returns the owner-scoped job status `{ "jobId", "status", "failures" }` for `completed`, `running`, or `failed` jobs. Unknown, malformed, or another user's jobs return `404 notFound`.

## Deferred

The v1 API is read-only for feed content plus explicit refresh jobs. Article content, state mutations (read/unread, read later, starred, dismissed), reading progress, server-side preferences, add/edit sources, delta resources, explicit export, and migration of device-local data remain deferred. Until those operations ship, preferences stay device-local and the service reports `serverPreferences` unavailable.
