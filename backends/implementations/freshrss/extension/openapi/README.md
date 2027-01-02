# ClientAuth JSON API contract

OpenAPI 3.1 wire contract for the FreshRSS ClientAuth extension's protocol 3 JSON endpoints: `metadata`, `token`, `userinfo`, and `revoke`.

- [openapi.yaml](openapi.yaml) — standalone API schema with strict known-field request shapes, closed response schemas, documented headers/statuses, and exact inline examples.
- [validate.py](validate.py) — validates the schema with `openapi-spec-validator` 0.9.0, rejects duplicate YAML keys with `ruamel.yaml`, and validates every inline example and shared fixture with JSON Schema Draft 2020-12 via `jsonschema`/`referencing`.
- [fixtures/](fixtures/) — shared wire examples for metadata (Form and OIDC), token and userinfo responses, and error bodies.
- [requirements.txt](requirements.txt) — pinned validation dependencies.

The canonical protocol, browser authorization flow, security model, limits, and test documentation live in the [ClientAuth extension README](../xExtension-ClientAuth/README.md). This schema covers the JSON API endpoints only. The browser sign-in/approval flow uses FreshRSS's HTML session and CSRF behavior at `/i/?c=ClientAuth&a=authorize`, which is not a JSON API and stays in the protocol prose. FreshRSS's own pre-dispatch plain-text responses (missing extension name, disabled API, disabled or unloadable extension) are modeled as `text/plain` responses on each operation.

The schema and validator live beside the extension documentation and tests rather than inside the installed `xExtension-ClientAuth` directory, so FreshRSS installations do not ship validation tooling. Consolidating the schema validation helpers with the repository's backend OpenAPI validation tooling can happen once both contracts are on the main branch.

## Scope and conventions

- Every operation lists its supported method, request content type/schema, success response, and all documented error statuses; `405` responses include `Allow`, and userinfo `401` includes `WWW-Authenticate`.
- Response schemas are closed to current members (`additionalProperties: false`); clients ignore unknown additive response fields and enum values. Requests validate known fields strictly, including required fields, fixed grant values, and parameter formats.
- Token and revocation request bodies are form-encoded. Per RFC 6749 §3.2 and RFC 7009, OAuth form endpoints ignore unrecognized request parameters, so their form schemas permit additional properties instead of rejecting unknown fields. The protocol prose documents this behavior.
- The shared browser authorization flow and FreshRSS-level `400` missing-extension-name response are described in the protocol prose rather than modeled as JSON operations.

## Validation

Install the pinned validator dependencies and run the checks from the repository root:

```sh
python3 -m pip install -r backends/implementations/freshrss/extension/openapi/requirements.txt
python3 backends/implementations/freshrss/extension/openapi/validate.py
```

The validator fails on invalid or duplicate-key YAML, invalid OpenAPI structure, invalid inline request/response examples (including named examples), and invalid shared fixtures.
