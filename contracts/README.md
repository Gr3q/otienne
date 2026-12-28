# Contracts

Language- and stack-neutral contract sources. Implementation stack and tooling rules live in [apps/reader/README.md](../apps/reader/README.md) and [AGENTS.md](../AGENTS.md).

| Path | Owns |
| --- | --- |
| [`auth/seam/`](auth/seam/README.md) | Approved [Auth seam](../docs/foundations/technical/seams/auth.md) boundaries and conformance cases |
| [`backend/seam/`](backend/seam/README.md) | Approved [Backend seam](../docs/foundations/technical/seams/backend.md) boundaries and conformance cases |
| [`backend/openapi/`](backend/openapi/README.md) | Otienne's own HTTP backend wire contract, OpenAPI-compatible |

Seam semantics stay in `*/seam/`; wire formats stay in `backend/openapi/`. Both are authoritative in terms of behaviour only through the approved seam docs and the design corpus.
