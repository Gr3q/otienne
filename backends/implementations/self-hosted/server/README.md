# Self-hosted server

Standalone CalmColumn server implementing the [Backend](../../../../docs/foundations/technical/design/backend.md) doc and serving the [CalmColumn HTTP wire contract](../../../../contracts/backend/openapi/README.md). It owns accounts, sessions, per-user state, and server-side preferences; authentication follows the [Auth](../../../../docs/foundations/technical/design/auth.md) doc.

The shared feed fetch/parse/merge core is implemented in [`core/`](../core/README.md) and embedded by the local adapter. The server wrapper around it remains a placeholder; no additional stack is chosen.
