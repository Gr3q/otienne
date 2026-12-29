# Otienne reader app

The native reader app for Otienne: a calm, mobile-first feed reader on desktop and mobile. It currently provides the tooling, typed translations, the design-system UI components and composed blocks with tests, an internal component preview, and a Rust core Auth contract with a GReader auth provider prototype and thin Tauri auth commands. Authentication UI, product screens, and product logic come later, following the approved [Auth](../../docs/foundations/technical/design/auth.md) and [Backend](../../docs/foundations/technical/design/backend.md) docs.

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

The Tauri CLI is available as `pnpm tauri ...`. Mobile targets are not configured yet.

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

The current `src/routes/+page.svelte` is a blank tooling placeholder, not a product screen. `src-tauri/` exposes the thin auth-prototype commands only; product screens and product logic are not built yet. The unlinked `/components` route is an internal preview of the design-system UI components and blocks.
