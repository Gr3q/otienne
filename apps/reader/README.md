# Otium reader app

The native reader app for Otium: a calm, mobile-first feed reader on desktop and mobile. It provides the tooling, typed translations, the design-system UI components and composed blocks with tests, an internal component preview, a saved-account auth flow for the GReader and local username providers, and an authenticated empty shell with top bar, bottom navigation, and account menu. The Rust core persists non-secret saved-account metadata (including stored-access status), active-account selection, and per-user local preferences in SQLite; schema changes use `refinery` embedded SQL migrations recorded in `refinery_schema_history`: the pre-release schema is one initial V1 migration per database, so older pre-refinery databases are refused and must be reset by clearing app data or reinstalling; future migrations refuse divergent or missing history and snapshot existing databases before upgrading. Provider credentials and token-only session material go through an injected secret store backed by platform OS secure storage where available (iOS uses device-only keychain accessibility), with session-only fallback; the local provider keeps non-secret per-user session records in a versioned local SQLite database. The Backend adapter, product feed content, and explicit export come later, following the approved [Auth](../../docs/foundations/technical/design/auth.md) and [Backend](../../docs/foundations/technical/design/backend.md) docs.

## Rules

- **The app is a shell around the core.** Connection, authentication, storage, and network behavior live in the Rust core; the app only presents them.
- **The reader is a native app.** It is not a website or PWA and never depends on server-side rendering or a web server.
- **Components stay reusable.** UI components and blocks take data and callbacks, never reach into platform or navigation layers, and follow the component catalogue and matching design states.
- **Copy is translated.** User-facing copy comes from the typed English translation resource; keys and interpolation values are type-checked. Render translations as text or attributes, never as raw HTML.
- **The design corpus is canonical.** Design tokens and component designs flow from the design corpus into the app; static mocks remain the reference.
- **State and behavior are approved first.** Reader data, capabilities, and sessions follow the approved [Auth](../../docs/foundations/technical/design/auth.md) and [Backend](../../docs/foundations/technical/design/backend.md) docs.
- **Quality is enforced.** The app uses strong typing, strict linting and formatting, and component tests for reusable UI.

## Development

Install the prerequisites in the [root README](../../README.md#development), then from `apps/reader/` (Node 26+, pnpm 12.29):

- `pnpm install` — install dependencies
- `pnpm tauri dev` — run the app in development; starts the frontend dev server on port 1420
- `pnpm dev` — frontend dev server only; the unlinked `/components` route renders the design-system UI components and blocks for inspection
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

Signing follows the [Tauri Android signing guide](https://v2.tauri.app/distribute/sign/android/): `keystore.properties` beside the Android Gradle project sets `keyAlias`, `password`, and `storeFile`. The Android secret store uses Android Keystore-backed SharedPreferences (`android-native-keyring-store`), and its SharedPreferences file is excluded from Auto Backup and device transfer so restored app data cannot outlive its device-bound Keystore key.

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

`src/routes/(app)` holds the shared auth flow and route-level screens: `/connect`, `/accounts`, `/credentials`, and `/message` for auth, and `(tabs)` for the Feed (`/`), Later (`/later`), and Favourites (`/favourites`) shell. SvelteKit file routes own screen navigation and back history; shallow page state handles overlays and the route group keeps future screens outside tab chrome. Show-read preferences load and save per signed-in account. Connect offers the `FreshRSS (GReader)` and `On this device` services; local sign-in asks for one username (provisional, no password; new usernames create a local user, existing usernames return to that user's isolated data) and hides the server address. `src-tauri/` resolves the app data directory and exposes thin auth and preference commands over the Rust core auth coordinator (which routes by registered backend kind), the GReader and local auth providers and GReader runtime, SQLite storage, and the platform secret store selected per target (macOS login Keychain, iOS device-only Keychain, Windows Credential Manager, Android Keystore, Linux Secret Service) with session-only fallback. When the fallback is active, sign-out and account removal still best-effort clear matching OS-store secrets so earlier launches cannot leave access behind. Accounts marked as needing sign-in never restore leftover provider access and clear any matching secrets before opening sign-in. Selecting an account with stored access restores its session locally first, then attempts validation when reachable; offline, unreachable, network, or other inconclusive validation failures keep the restored session active and persist the selected account, while genuine auth rejection clears stored access and requires sign-in. A supported local platform store that fails to open or probe, or a configured store that is temporarily unavailable, preserves stored access, provider secrets, and pending cleanup on launch or selection while the fallback serves the current session and retries opening/probing the store on saved-access reads and sign-in writes to switch to persistent operation once available without clearing current-session secrets; in session-only mode (no secure-store implementation) restart leaves credential-backed saved accounts credential-less and selecting them opens sign-in rather than an error, while local accounts restore from their on-device session records; missing or corrupt/unreadable stored secret material marks sign-in needed and clears provider access. Selection results distinguish validated active sessions from deferred offline validation. Sign-out and account removal complete locally: with no secure-store implementation they clear session secrets without pending cleanup (and resolve existing pending cleanups), while an unavailable supported/configured store queues non-secret pending cleanup retried on later launches, app focus/resume or auth-state refresh, and store recovery; persistent sign-in replacement resolves pending cleanup, whereas fallback sign-in keeps it queued. Removal also scrubs or removes local migration snapshots containing its metadata. The shell restores the persisted active account locally before exposing the auth snapshot, without network validation. Feed content, product data logic, and explicit export are not built yet. The unlinked `/components` route is an internal preview of the design-system UI components and blocks.
