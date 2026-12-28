# Otienne reader app

Provisional client stack: **Tauri 2** desktop/mobile shell with a **Rust** core, and a **SvelteKit 3** client-only SPA using **Svelte 5** (runes) and **TypeScript 7.1 or newer** (minimum 7.1; currently resolved `7.1.2`), built with Vite and managed with pnpm. The [Auth seam](../../docs/foundations/technical/seams/auth.md) contract and FreshRSS auth provider prototype exist; the app shell remains blank with no product screens yet.

## Rules

- **Tauri is a shell, not the home of logic.** Auth, backend adapters, storage, and native HTTP/cookies live in Rust crates without Tauri types. `core/` holds the Auth seam boundary; backend auth providers are separate from Backend adapters. The Tauri command layer only bridges those crates to the client.
- **SvelteKit is a static client-only SPA.** `adapter-static` emits an `index.html` fallback, `src/routes/+layout.ts` disables SSR, and the app uses no server routes, form actions, endpoints, or service worker. The reader is a native app, not a PWA/web target.
- **Components take props and callbacks.** Reusable components in `src/lib/` do not import `@tauri-apps/*` or `$app/*` navigation. Route files and a thin client platform layer wire Tauri commands and navigation.
- **TypeScript 7.1 or newer.** Minimum 7.1; `typescript` is declared `^7.1.2` and `pnpm-workspace.yaml` overrides reject older versions (the lockfile currently resolves `7.1.2`). `svelte-check` uses `@sveltejs/ts-content-mapper` for TypeScript 7 content mapping. No TypeScript 6 or earlier.
- **Strong linting.** Oxlint runs correctness, suspicious, pedantic, performance, and style categories as errors, with type-aware rules from `tsrs` (TypeScript 7.1 port). Prettier formats TypeScript, Svelte, JSON, HTML, CSS, and Markdown. Rust workspace lints deny compiler warnings and Clippy `all` + `pedantic`; `rustfmt` checks formatting.
- **Design corpus stays canonical.** DTCG tokens flow to app CSS through a build step tracked in [OQ-43](../../docs/decisions.md); static mocks remain hand-authored and openable from disk.

## Development

Install the prerequisites in the [root README](../../README.md#development), then from `apps/reader/` (Node 22.17+, pnpm 12.29):

- `pnpm install` — install frontend dependencies
- `pnpm tauri dev` — run the Tauri app in development; starts the SvelteKit dev server on port 1420
- `pnpm dev` — SvelteKit/Vite frontend dev server only
- `pnpm tauri build` — build the release desktop app bundle

The Tauri CLI is available as `pnpm tauri ...`. Mobile targets are not configured yet.

## Checks

From `apps/reader/`:

- `pnpm run lint` — Oxlint with type-aware `tsrs`
- `pnpm run check` — `svelte-check` with the TypeScript 7 content mapper and `tsc --noEmit`
- `pnpm run format:check` — Prettier
- `pnpm run format` — fix Prettier formatting
- `pnpm run build` — SvelteKit static SPA build

From the repository root:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`

The current `src/routes/+page.svelte` is a blank tooling placeholder; `src-tauri/` exposes thin auth-prototype commands only, with no product screens.
