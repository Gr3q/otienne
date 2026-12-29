# Otienne HTTP backend wire contract

Otienne's own HTTP backend wire contract, authored in OpenAPI-compatible form.

It is the wire contract for backends that expose Otienne's HTTP backend, such as the [self-hosted server](../../../backends/implementations/self-hosted/server/README.md) and optionally the [FreshRSS extension](../../../backends/implementations/freshrss/extension/README.md). The app's semantic behavior remains defined by the [Auth](../../../docs/foundations/technical/design/auth.md) and [Backend](../../../docs/foundations/technical/design/backend.md) docs; OpenAPI security schemes describe only the HTTP wire, not the app's auth flow.

Placeholder: no OpenAPI document is authored yet. The API shape and version choices are not authored yet; the provisional implementation stack is recorded in [apps/reader/README.md](../../../apps/reader/README.md).
