# Otienne reader app

Provisional client stack: **Tauri 2** desktop/mobile shell with a **Rust** core, and a **SvelteKit 3** client-only SPA using **Svelte 5** (runes) and **TypeScript 7.1 or newer** (minimum 7.1; currently resolved `7.1.2`), built with Vite and managed with pnpm. Tooling and a blank Tauri/SvelteKit shell exist; no authentication, screens, or product logic are written until the [Auth seam](../../docs/foundations/technical/seams/auth.md) and sign-in/session lifecycle are established.

## Rules

- **Tauri is a shell, not the home of logic.** Auth, backend adapters, storage, and native HTTP/cookies live in Rust crates without Tauri types. The Tauri command layer only bridges those crates to the client.
- **SvelteKit is a static client-only SPA.** `adapter-static` emits an `index.html` fallback, `src/routes/+layout.ts` disables SSR, and the app uses no server routes, form actions, endpoints, or service worker. The reader is a native app, not a PWA/web target.
- **Components take props and callbacks.** Reusable components in `src/lib/` do not import `@tauri-apps/*` or `$app/*` navigation. Route files and a thin client platform layer wire Tauri commands and navigation.
- **TypeScript 7.1 or newer.** Minimum 7.1; `typescript` is declared `^7.1.2` and `pnpm-workspace.yaml` overrides reject older versions (the lockfile currently resolves `7.1.2`). `svelte-check` uses `@sveltejs/ts-content-mapper` for TypeScript 7 content mapping. No TypeScript 6 or earlier.
- **Strong linting.** Oxlint runs correctness, suspicious, pedantic, performance, and style categories as errors, with type-aware rules from `tsrs` (TypeScript 7.1 port). Prettier formats TypeScript, Svelte, JSON, HTML, CSS, and Markdown. Rust workspace lints deny compiler warnings and Clippy `all` + `pedantic`; `rustfmt` checks formatting.
- **Design corpus stays canonical.** DTCG tokens flow to app CSS through a build step tracked in [OQ-43](../../docs/decisions.md); static mocks remain hand-authored and openable from disk.

## Checks

From `apps/reader/` (pnpm 12.29, Node 22.17+):

- `pnpm install`
- `pnpm run lint` — Oxlint with type-aware `tsrs`
- `pnpm run check` — `svelte-check` with the TypeScript 7 content mapper and `tsc --noEmit`
- `pnpm run format:check` — Prettier
- `pnpm run build` — SvelteKit static SPA build
- `pnpm run tauri ...` — Tauri CLI for the blank `src-tauri/` shell

From the repository root:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`

The current `src/routes/+page.svelte` and `src-tauri/` shell are blank tooling placeholders, not product screens or commands.
