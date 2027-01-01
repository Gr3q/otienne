# Otium reader app

The native reader app for Otium: a calm, mobile-first feed reader on desktop and mobile. It provides the tooling, typed translations, the design-system UI components and composed blocks with tests, a saved-account auth flow for the GReader, FreshRSS ClientAuth bridge, and local username providers, and a read-only Feed page with virtualized article cards backed by cached/local snapshots. Reader content, article actions, Later, Favourites, and explicit export are not built yet.

## Rules

- **The app is a shell around the core.** Connection, authentication, storage, and network behavior live in the Rust core; the app only presents them.
- **The reader is a native app.** It is not a website or PWA and never depends on server-side rendering or a web server.
- **Components stay reusable.** UI components and blocks take data and callbacks, never reach into platform or navigation layers, and follow the component catalogue and matching design states.
- **Copy is translated.** User-facing copy comes from the typed English translation resource; keys and interpolation values are type-checked. Render translations as text or attributes, never as raw HTML.
- **The design corpus is canonical.** Design tokens and component designs flow from the design corpus into the app; static mocks remain the reference.
- **State and behavior are approved first.** Reader data, capabilities, and sessions follow the approved [Auth](../../docs/foundations/technical/design/auth.md) and [Backend](../../docs/foundations/technical/design/backend.md) docs.
- **Quality is enforced.** The app uses strong typing, strict linting and formatting, and component tests for reusable UI.

## Implementation

- `src/routes/(app)` holds the shared auth flow and route-level screens: `/connect`, `/accounts`, `/credentials`, `/redirect`, and `/message` for auth, and `(tabs)` for the Feed (`/`), Later (`/later`), and Favourites (`/favourites`) shell. The Feed route reads per-account sources and cursor-paged article summaries from the active backend, maps them to read-only cards without interactive card controls until actions ship, uses a virtualized list (`@tanstack/svelte-virtual`) with load-more, Show read filtering, and bottom load-more retry, restores loaded pages and scroll position from per-account preferences (leaving a fixed 32px sliver of the previous card above the saved top card), runs one initial snapshot ensure when no saved view exists, and supports pull-to-refresh at the list top (touch and pen) and a labelled Back to top floating control after scrolling about three screens, shows calm refresh feedback where cached cards stay in place while newly arrived cards fewer than a screenful fade/settle in while existing cards shift smoothly, a screenful or more crossfade the list (instant under reduced motion), gives scrolled readers a text-only "New articles" pill when new items arrive, shows a transient "Up to date" notice when nothing is new, and shows the refresh-error banner instead of "Up to date" when some sources fail while successful updates still apply. The named list scroll region is keyboard-focusable and scrollable; desktop `r` triggers explicit Feed refresh. The FreshRSS extension adapter negotiates `/capabilities`, uses bounded `/changes` delta refresh with stored sync tokens when `deltaSync` is available (falling back to a full snapshot on expiration or unavailable capability), sends an `Idempotency-Key` on refresh (persisted in per-account adapter sync state while pending and reused across explicit retries), retries explicit user refreshes for `429`/`503` delays only within a bounded sub-5-second total budget without a countdown, conditionally validates single-page subscriptions with `ETag`/`If-None-Match`, and uses 10-second connect and 30-second request timeouts. Shared snapshots store only sources and articles; the FreshRSS sync token, subscriptions validator, and pending refresh key live in per-account adapter state. Shared core list queries support all reader views with query-bound cursors while the Feed UI still requests the Feed view. Card relative timestamps render through a standalone `RelativeTime` component that updates each minute while visible and on returning to the app without fetching content. No unread counts appear. SvelteKit file routes own screen navigation and back history; shallow page state handles overlays and the route group keeps future screens outside tab chrome. Show-read preferences load and save per signed-in account. Connect offers `FreshRSS (GReader)`, `FreshRSS (extension)`, and `On this device`; the local service asks for one username (provisional, no password; new usernames create a local user, existing usernames return to that user's isolated data) and hides the server address. Redirect sign-in opens the handoff URL in the system browser and resumes from the `dev.otium.reader://auth/callback` deep link. When a Feed operation detects genuine session expiry, a session-expired dialog opens over the preserved screen; **Sign in** opens the saved account's sign-in flow in a focused modal over the inert preserved screen, while **Not now** keeps the cached Feed visible read-only and the next sync action prompts again. The reauth modal traps focus; Escape and Android Back return to the session-expired dialog, and completing or dismissing reauthentication restores focus to the preserved screen or named list region. Interrupted initial load, explicit Refresh, Show read reload, and load-more resume after re-authentication completes (including concurrent Refresh and Show read failures), dismissing the session-expired prompt discards those pending resumes, and toggling Show read during an explicit Refresh preserves the in-flight refresh result.
- `src/lib/feed/` maps typed backend summaries to card data; `src/lib/components/blocks/virtual-card-list.svelte` virtualizes variable-height cards while preserving focus and swipe structure. Debug local builds seed an empty local account with the six source records from the bundled feed fixture in `backends/implementations/local/adapter/fixtures/feed.json`, and the first Feed load fetches live articles through the shared self-hosted feed core; release builds do not seed and local accounts start empty.
- `src-tauri/` resolves the app data directory and exposes thin auth, preference, and feed commands over the Rust core auth and backend coordinators (which route by registered backend kind), the GReader, FreshRSS bridge, and local auth providers, the GReader/FreshRSS/local Feed adapters, the GReader runtime, SQLite storage, and the platform secret store selected per target (macOS login Keychain, iOS device-only Keychain, Windows Credential Manager, Android Keystore, Linux Secret Service) with session-only fallback. Redirect handoff uses Tauri's opener and deep-link plugins (single-instance forwarding on desktop). The shell restores the persisted active account locally before exposing the auth snapshot, without network validation. Accounts marked as needing sign-in clear matching provider secrets before opening sign-in; when the fallback is active, sign-out/removal still best-effort clear matching OS-store secrets.
- Non-secret saved-account metadata (including stored-access status), active-account selection, per-user local preferences, per-account feed snapshots, per-account adapter sync state, per-account source fetch state, and pending secret-cleanup entries persist in local SQLite with `refinery` embedded SQL migrations recorded in `refinery_schema_history`: the pre-release schema is one initial V1 migration per database (including the account `feed_snapshot`, `adapter_state`, and `source_fetch_state` tables), so databases from earlier pre-release builds without those tables must be reset by clearing app data or reinstalling; future migrations refuse divergent or missing history and snapshot existing databases before upgrading. The local provider keeps non-secret per-user session records in a versioned local SQLite database. Provider credentials and token-only session material use the injected `SecretStore`; restore/validation, session-only fallback, temporary store unavailability, pending cleanup, and removal snapshot scrubbing follow the approved [Auth](../../docs/foundations/technical/design/auth.md) doc. Selection results distinguish validated active sessions from deferred offline validation.

## Development

Install the prerequisites in the [root README](../../README.md#development), then from `apps/reader/` (Node 26+, pnpm 12.29):

- `pnpm install` — install dependencies
- `pnpm tauri dev` — run the app in development; starts the frontend dev server on port 1420
- `pnpm dev` — frontend dev server only
- `pnpm tokens` — regenerate the app theme from the design corpus tokens
- `pnpm test` — run component tests once
- `pnpm test:watch` — run component tests in watch mode
- `pnpm tauri build` — build the release desktop app bundle

The Tauri CLI is available as `pnpm tauri ...`.

### Android

The Android project lives in `src-tauri/gen/android`. With the [Tauri Android prerequisites](https://v2.tauri.app/start/prerequisites/#android) installed, these scripts build and run it from `apps/reader/`:

- `pnpm android:dev` — run on a connected device or emulator
- `pnpm android:apk:debug` — build a debug APK for `aarch64` and `x86_64`
- `pnpm android:apk:release` — build a release APK for `aarch64`; signed when `src-tauri/gen/android/keystore.properties` exists, unsigned otherwise

Signing follows the [Tauri Android signing guide](https://v2.tauri.app/distribute/sign/android/): `keystore.properties` beside the Android Gradle project sets `keyAlias`, `password`, and `storeFile`. Android 17+ declares `ACCESS_LOCAL_NETWORK` and requests it at runtime once on first launch so local FreshRSS servers on the LAN are reachable without a manual `adb` grant. The Android secret store uses Android Keystore-backed SharedPreferences (`android-native-keyring-store`), and its SharedPreferences file and the local-network prompt flag are excluded from Auto Backup and device transfer so restored app data cannot outlive its device-bound Keystore key or skip the prompt on a new device.

The [Android workflow](../../.github/workflows/android.yml) builds the debug APK on pull requests and `main` pushes that change the app, backend, or Android build, and uploads it as `otium-android-debug`. Manual dispatch chooses `debug` or `release`; the signed release build reads repository secrets `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`, and `ANDROID_KEY_BASE64` (base64-encoded keystore).

## Checks

From `apps/reader/`:

- `pnpm run lint` — type-aware linting and the blank-line convention check
- `pnpm run check` — type checking
- `pnpm run format:check` — formatting check
- `pnpm run format` — fix formatting
- `pnpm test` — component tests
- `pnpm run build` — static app build

From the repository root:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`
