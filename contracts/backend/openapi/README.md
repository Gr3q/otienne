# CalmColumn HTTP backend wire contract

CalmColumn's own HTTP backend wire contract, authored in OpenAPI-compatible form.

It is the wire contract for backends that expose CalmColumn's HTTP backend, such as the [self-hosted server](../../../backends/implementations/self-hosted/server/README.md) and optionally the [FreshRSS extension](../../../backends/implementations/freshrss/extension/README.md). The app's semantic behavior remains defined by the [Auth](../../../docs/foundations/technical/design/auth.md) and [Backend](../../../docs/foundations/technical/design/backend.md) docs; OpenAPI security schemes describe only the HTTP wire, not the app's auth flow.

Placeholder: no OpenAPI document is authored yet. External research and proposed API/sync/error patterns are in the [HTTP wire contract research](../../../docs/foundations/technical/research/http-wire-contract.md); implementation contract notes and status live in [apps/reader/README.md](../../../apps/reader/README.md).
