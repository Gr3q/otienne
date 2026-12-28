# Otienne HTTP backend wire contract

Otienne's own HTTP backend wire contract, authored in OpenAPI-compatible form.

It is the wire contract for backends that expose Otienne's HTTP backend, such as the [self-hosted server](../../../backends/implementations/self-hosted/server/README.md) and optionally the [FreshRSS extension](../../../backends/implementations/freshrss/extension/README.md). The app's semantic boundaries remain the [Auth seam](../../../docs/foundations/technical/seams/auth.md) and [Backend seam](../../../docs/foundations/technical/seams/backend.md); OpenAPI security schemes describe only the HTTP wire, not the app's auth flow.

Placeholder: no OpenAPI document is authored yet. The API shape and version choices are not authored yet; the provisional implementation stack is recorded in [apps/reader/README.md](../../../apps/reader/README.md).
