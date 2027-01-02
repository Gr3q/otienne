# HTTP client

Shared Rust wire client for the [CalmColumn HTTP wire contract](../../contracts/backend/openapi/README.md), used by any backend that exposes it (the [self-hosted server](../implementations/self-hosted/server/README.md) and the [FreshRSS extension](../implementations/freshrss/extension/README.md)). Authentication and session state follow the [Auth](../../docs/foundations/technical/design/auth.md) doc.

The `calmcolumn-http` crate provides the generated `CalmColumnWireClient` and wire models from `contracts/backend/openapi/openapi.yaml` plus shared RFC 9457 problem-response parsing. The semantic Backend adapter over this client is not implemented yet; adapters such as `calmcolumn-freshrss-adapter` compose it with their own pagination, error mapping, and storage behavior. Do not edit `src/generated/` by hand.
