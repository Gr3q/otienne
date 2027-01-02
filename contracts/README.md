# Contracts

Language- and stack-neutral contract sources. Implementation stack and tooling rules live in [apps/reader/README.md](../apps/reader/README.md) and [AGENTS.md](../AGENTS.md).

| Path | Owns |
| --- | --- |
| [`auth/design/`](auth/design/README.md) | Approved [Auth](../docs/foundations/technical/design/auth.md) conformance cases |
| [`backend/design/`](backend/design/README.md) | Approved [Backend](../docs/foundations/technical/design/backend.md) conformance cases |
| [`backend/openapi/`](backend/openapi/README.md) | CalmColumn's own HTTP backend wire contract (OpenAPI, wire conformance, HTTP behavior) |

OpenAPI contract authoring rules, Rust client generation, and schema validation live in [`backend/openapi/MAINTAINING.md`](backend/openapi/MAINTAINING.md). Conformance material stays in `auth/design/README.md` and `backend/design/README.md`; wire formats stay in `backend/openapi/`. Both are authoritative in terms of behaviour only through the approved Auth and Backend docs and the design corpus.
