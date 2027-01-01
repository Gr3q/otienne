# Engineering and platform research

External sources and observed findings for implementation stack, build and signing, runtime validation, localization, navigation history, and client utilities. Implementation decisions derived from these findings are recorded in [apps/reader/README.md](../../../../apps/reader/README.md); canonical technical direction lives in the [technical ethos](../ethos.md), [technical design](../design/README.md), and [reader implementation rules](../../../../apps/reader/README.md). Design-token and iconography research lives in [visual research](../../visual/research.md). All URLs used across sections are consolidated at [Source links](#source-links).

## Technical ethos and engineering practice

**Sources:** "The Grug Brained Developer" (grugbrain.dev; practitioner essay, not empirical research).

**Observed:** complexity as the primary enemy; saying no; waiting for natural cut points before abstracting; Chesterton's fence; pragmatic testing between unit and end-to-end (integration tests at stable cut points, a small curated end-to-end suite, regression test before bug fix); profiling real workloads before optimising; caller-first layered APIs.

## Implementation stack and tooling

**Sources:** Tauri *What is Tauri?* and *Develop*; Svelte *bind:*, *transition:*, and *svelte/motion* (`prefersReducedMotion`); SvelteKit *Project structure*, *Routing*, *Static site generation*, and *Single-page apps*; npm package metadata (`typescript@7.1.2`, `svelte-check@4.8.2`, `@sveltejs/ts-content-mapper@0.2.2`, `@sveltejs/acorn-typescript@1.0.13`, `acorn@8.19.2`, `@typescript-eslint/parser@8.78.0`); Oxc *Oxlint*, *Type-aware linting*, *Configuration*, *Compatibility*, and *JS plugins*; the maintainer's rust-book Cargo manifests (`[lints.rust] warnings = "deny"`, `[lints.clippy] pedantic = "deny"`).

**Observed:** Tauri describes small binaries for desktop and mobile using each system's native webview, supporting any frontend that compiles to HTML/JavaScript/CSS plus backend logic in Rust, Swift, or Kotlin. Tauri APIs only work inside the Tauri app window, so once used the frontend cannot also run as a normal browser app without a bridge. SvelteKit documents `adapter-static` with a fallback page and `ssr = false` for single-page apps, explicitly noting wrapping in a mobile app as a use case. TypeScript 7.1.2 ships native platform binaries; svelte-check 4.8.2 supports TypeScript 7.1 with `@sveltejs/ts-content-mapper` configured through `contentMappers`; `@typescript-eslint/parser@8.78.0` has a TypeScript peer range of `>=4.8.4 <6.1.0`; Oxlint supports type-aware rules through `tsrs` (TypeScript 7.1 port) and lints Svelte script blocks without template linting. Oxlint's JS plugins are alpha and do not yet support custom file formats or parsers such as Svelte; `@sveltejs/acorn-typescript` parses TypeScript with Acorn (used by Svelte itself). The rust-book manifests deny compiler warnings and Clippy pedantic; Clippy's `all` group is its recommended default set.

## Android build and signing

**Sources:** Tauri 2 *Android Code Signing*; `@tauri-apps/cli@2.13.1` `tauri android build --help`; `rustls-platform-verifier` 0.7.1 docs *Android* and *Gradle setup*; rustls Maven archive `org.rustls:rustls-platform-verifier` metadata.

**Observed:** Tauri's Android build generates release APKs by default, with `--debug`, `--target` (`aarch64`, `armv7`, `i686`, `x86_64`), `--apk`, `--aab`, and `--split-per-abi` options; `--ci` skips prompts. Tauri documents release signing through `src-tauri/gen/android/keystore.properties` (`keyAlias`, `password`, `storeFile`) and a Gradle `signingConfigs` `release` configuration, keeping keystore material out of source control and writing the properties file from CI secrets. `rustls-platform-verifier` requires its JVM support AAR at the version matching `rustls-platform-verifier-android` in `Cargo.lock`, the ProGuard keep rule for `org.rustls.platformverifier.**`, and `init_with_env` before any TLS verification; its documented Gradle setup resolves the version from the lockfile with a Gradle `ValueSource` and uses the published Maven archive.

## Android local network permission

**Sources:** Android Developers *Local network permission* (Android 17 / API level 37).

**Observed:** Starting in Android 17 (API level 37), apps targeting API 37 or higher must declare and request the runtime `ACCESS_LOCAL_NETWORK` permission to discover or communicate with devices on the local network; Android 16 used the temporary opt-in `NEARBY_WIFI_DEVICES` permission, and apps targeting API 36 or lower receive implicit local network access through `INTERNET` until they target API 37. The permission is in the Nearby devices group and can be granted or revoked by the user in system settings; apps must check it before local network access and gracefully handle denial and later revocation. Local network traffic blocked for missing permission typically surfaces as TCP timeouts or UDP `EPERM` errors, and Android's denial guidance notes that repeated denials can stop the system from showing the prompt again, at which point the app can direct the reader to system settings. The Android guidance shows declaring `ACCESS_LOCAL_NETWORK` in the manifest, checking `checkSelfPermission`, requesting it with `ActivityResultContracts.RequestPermission`, and points to the app's permission reset counter strategy and `Settings.ACTION_APPLICATION_DETAILS_SETTINGS` for recovery.

## Client gestures and utilities

**Sources:** `svelte-gestures@5.2.2` README, repository, types, and package source (MIT, zero runtime dependencies, ~3 KB gzipped); `@use-gesture/vanilla@10.3.1` docs and metadata (MIT, vanilla API documented as experimental); `lodash-es@4.18.1` metadata (MIT, ES modules); `es-toolkit@1.54.0` metadata/documentation (MIT, tree-shakable).

**Observed:** `svelte-gestures` 5.2.2 targets Svelte 5 attachments, exposes pointer-event base handlers (`pandown`/`panmove`/`panup`) alongside higher-level `useSwipe` and composition/scroll helpers, applies `touch-action`, and handles pointerup/lostpointercapture/pointerleave. Its `useSwipe` fires only after pointer-up within a distance/time window and exposes direction rather than live drag offset; `usePan` exposes live pointer events but the main recognition event checks element bounds. `@use-gesture/vanilla` is platform-agnostic but its vanilla API is marked experimental and has no Svelte 5 binding. `lodash-es` exports tree-shakable ES modules, including `clamp`; `es-toolkit` is a newer alternative with a smaller bundle but would add another utility dependency for one function.

## Translations and localization

**Sources:** i18next *Introduction*, *Getting started*, *Typed keys*, *Configuration options*, *Methods and events*, *Interpolation*, *Formatting*, *Plurals*, *Best practices*, *Security notes*, and *Migration guide*; i18next *Supported frameworks*; `i18next@27.2.17` npm metadata (MIT, Node.js ≥22); Svelte *Basic markup*; `svelte-i18next` repository, README, and npm metadata (2.2.2, last published 2023).

**Observed:** i18next 27.2.17 supports TypeScript `^5 || ^6 || ^7` and Node.js 22 or newer, and requires `Intl`. With resources passed inline to `init()`, the getting-started example states the instance is ready at once; `fallbackLng` defaults to `false` in v27, so the app must set English as both initial and fallback language. Typed keys come from a declaration file augmenting `CustomTypeOptions` with `defaultNS` and `resources` exported `as const`; v27 enables `strictInterpolationChecks` by default, making missing keys and missing interpolation variables compile-time errors (`defaultVariables` can mark app-wide variables optional). i18next's best practices say to name keys by meaning, keep one key per meaning, keep sentences whole with placeholders only for runtime values, use context rather than sentence fragments for variants, use plural forms via `count`, and format numbers and dates through `Intl`-backed formats. i18next escapes interpolated values by default and warns that `escapeValue: false` is only safe when output is not HTML or another layer escapes it; Svelte docs state that text expressions are stringified and escaped by default, while `{@html}` renders raw HTML and requires caller escaping. The Svelte community wrapper `svelte-i18next` wraps an i18next instance in a Svelte store listening to i18next events, but its last npm release was 2023 and Svelte 5 compatibility is unverified.

## Runtime validation

**Sources:** Zod 4 documentation *Basic usage* and *Defining schemas*; `zod@4.6.7` npm metadata.

**Observed:** Zod 4.6.7 is MIT-licensed with no runtime dependencies and ships ESM, CommonJS, and TypeScript declarations. The documented API supports runtime schemas with inferred output types, discriminated unions, transforms, strict/exact optional properties, and unknown-key stripping on object schemas; `z.toZod<T>()` can enforce exact schema/interface agreement at compile time. Its baked-in validation covers JSON boundary shapes without custom parser helpers for primitives, optionals, arrays, literal unions, or discriminated unions.

## History, back navigation, and overlays

**Sources:** SvelteKit 3 *Routing*, *Page state & shallow routing*, *`$app/navigation`*, *`$app/state`*, *Snapshots*, *State management*, and *Migrating to SvelteKit v3*; installed Tauri 2.13.1 `TauriActivity.kt` and `AppPlugin.kt`; installed Wry 0.58.2 `WryActivity.kt`, `RustWebViewClient.kt`, and changelog; Tauri `@tauri-apps/api/app` `onBackButtonPress` docs.

**Observed:** SvelteKit 3 associates state with history entries through `goto(url, { state, shallow: true })` and exposes reactive `page.state` from `$app/state`; `pushState`/`replaceState` are deprecated in favour of `goto`, and `replace: true` replaces the current entry. The documentation explicitly uses shallow routing so a modal can be dismissed with the browser/device back action or `history.back()`. Shallow navigation preserves scroll position and focused element by default (`reset: false`), fires normal navigation hooks with `shallow: true`, and restores `page.state` on popstate; reload discards state by default and navigates to the shallow URL if one was set. `snapshot()` can additionally preserve component-local DOM state per history entry through `devalue`/`sessionStorage`. SvelteKit 3 also rejects `goto` to unresolvable routes. On Android, Tauri's `TauriActivity` disables Wry's own back callback, while `AppPlugin` enables an `OnBackPressedCallback` only when the WebView has history (`canGoBack()`) or the app listens for the `back-button` event; back calls `webView.goBack()` when history exists and otherwise calls the activity's back action (finishing the app). Wry notifies history changes on pushState/back/forward so that callback updates. Tauri's `onBackButtonPress` listener takes over that default handling entirely and is Android-only.

## Source links

- https://grugbrain.dev/
- https://v2.tauri.app/
- https://v2.tauri.app/start/
- https://v2.tauri.app/develop/
- https://v2.tauri.app/distribute/sign/android/
- https://developer.android.com/privacy-and-security/local-network-permission
- https://developer.android.com/training/permissions/requesting
- https://developer.android.com/reference/android/provider/Settings#ACTION_APPLICATION_DETAILS_SETTINGS
- https://docs.rs/rustls-platform-verifier/latest/rustls_platform_verifier/
- https://svelte.dev/docs/svelte/bind
- https://svelte.dev/docs/svelte/transition
- https://svelte.dev/docs/svelte/svelte-motion
- https://svelte.dev/docs/kit/project-structure
- https://svelte.dev/docs/kit/routing
- https://svelte.dev/docs/kit/adapter-static
- https://svelte.dev/docs/kit/single-page-apps
- https://www.npmjs.com/package/typescript/v/7.1.2
- https://www.npmjs.com/package/svelte-check/v/4.8.2
- https://www.npmjs.com/package/@sveltejs/ts-content-mapper/v/0.2.2
- https://www.npmjs.com/package/@typescript-eslint/parser/v/8.78.0
- https://oxc.rs/docs/guide/usage/linter.html
- https://oxc.rs/docs/guide/usage/linter/type-aware.html
- https://oxc.rs/docs/guide/usage/linter/config.html
- https://oxc.rs/compatibility.html
- https://www.i18next.com/overview/typescript
- https://www.i18next.com/overview/configuration-options
- https://www.i18next.com/overview/api
- https://www.i18next.com/overview/getting-started
- https://www.i18next.com/overview/supported-frameworks
- https://zod.dev/basics
- https://zod.dev/api
- https://www.npmjs.com/package/zod/v/4.6.7
- https://svelte.dev/docs/kit/shallow-routing
- https://svelte.dev/docs/kit/$app-navigation
- https://svelte.dev/docs/kit/$app-state
- https://svelte.dev/docs/kit/snapshots
- https://svelte.dev/docs/kit/state-management
- https://svelte.dev/docs/kit/migrating-to-sveltekit-3
- https://v2.tauri.app/reference/javascript/api/namespaceapp/
- https://www.i18next.com/translation-function/interpolation
- https://www.i18next.com/translation-function/formatting
- https://www.i18next.com/translation-function/plurals
- https://www.i18next.com/principles/best-practices
- https://www.i18next.com/misc/security-notes
- https://www.i18next.com/misc/migration-guide
- https://github.com/NishuGoel/svelte-i18next
- https://svelte.dev/docs/svelte/basic-markup
- https://github.com/Rezi/svelte-gestures
- https://www.npmjs.com/package/svelte-gestures/v/5.2.2
- https://use-gesture.netlify.app/docs/
- https://www.npmjs.com/package/lodash-es/v/4.18.1
- https://www.npmjs.com/package/es-toolkit/v/1.54.0
