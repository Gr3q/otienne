# Self-hosted backend

Standalone CalmColumn backend service with per-user accounts, sessions, and server-side preferences. The [`server/`](server/README.md) is the future service; the app reaches it through the shared [HTTP adapter](../../http/README.md).

The shared Tauri-free feed engine lives in [`core/`](core/README.md) and is also embedded in the on-device [local adapter](../local/adapter/README.md). The HTTP server, accounts, sessions, and server-side state remain a placeholder.
