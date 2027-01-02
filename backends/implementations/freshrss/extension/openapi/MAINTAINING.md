# Maintaining the FreshRSS ClientAuth JSON API contract

Repository-specific guidance for maintaining [openapi.yaml](openapi.yaml), [README.md](README.md), shared fixtures, and validation tooling. The API-facing documents are standalone API documentation; this file holds the repository constructs, tooling, and checks.

## Authoring rules

Keep repository-specific language out of both `openapi.yaml` and `README.md`. Both are standalone API documentation. Referring to FreshRSS or ClientAuth and high-level concepts is fine; repository constructs, process references, internal document links, and client-screen instructions are not.

- **Let the schema describe itself.** Express fields, types, required members, enums, fixed values, formats, security, headers, and status codes through OpenAPI structure. Do not restate them in prose; a description must add information the schema cannot express.
- **Describe observable API behavior only.** State routing, content-type and body-size rules, token issuance and rotation, userinfo checks, revocation idempotence, headers, error codes, and FreshRSS pre-dispatch behavior. Write concise semantic prose: avoid inline code, literal paths, headers, status codes, or field identifiers unless meaningfully necessary. No implementation instructions, design rationale, product or client-app behavior, or reassuring policy copy; if there is no observable wire consequence, delete the text.
- **Keep `info.description` short.** Limit it to protocol scope, the browser-flow boundary, and pre-release versioning. Put the full guide and behavior in `README.md`.
- **Use HTTP and OAuth API language only.** Do not mention repository documents, design contracts, version slices, or app features in the API-facing documents. Wire identifiers defined by the API, such as grant type URNs and error codes, remain as defined.
- **Keep the schema strict on known request fields and closed on current responses.** Requests validate required fields, fixed grant values, and parameter formats strictly. Token and revocation form schemas deliberately allow additional properties because RFC 6749 §3.2 and RFC 7009 require ignoring unrecognized form parameters. Response schemas use `additionalProperties: false`; clients ignore unknown additive response fields and enum values. Use realistic, schema-valid examples and keep shared fixtures in sync.
- **Keep standard semantics and FreshRSS-specific extensions explicit.** Follow RFC 6749 token error defaults, RFC 6750 bearer challenges, RFC 7009 revocation success, RFC 7636 PKCE S256, and OpenID Connect direct-flow validation. Document FreshRSS-specific choices such as the protocol integer, path-routed endpoints, custom grant URNs, minimal `{"error":"<code>"}` body without `error_description`, FreshRSS-level plain-text responses, and browser authorize behavior. Do not force the HTML browser authorization flow into the JSON API schema.
- **Organize for navigation.** Tag every operation. Do not rename `operationId`s or paths for documentation-only edits.
- **Update all artifacts together.** Behavior changes update `openapi.yaml`, the standalone `README.md`, the [ClientAuth extension README](../xExtension-ClientAuth/README.md), shared fixtures and inline examples, validator expectations, PHP implementation and tests, and the FreshRSS auth provider when the wire shape changes. Keep the protocol version and prose contract aligned with the code.

## Location and consolidation

The schema and validator live in this directory beside the extension documentation and tests rather than inside the installed `xExtension-ClientAuth` directory, so FreshRSS installations do not ship validation tooling. Consolidating the schema validation helpers with the repository's backend OpenAPI validation tooling can happen once both contracts are on the main branch.

## Schema validation

[validate.py](validate.py) validates the OpenAPI 3.1 document with `openapi-spec-validator` 0.9.0, loads it with `ruamel.yaml` strict duplicate-key rejection, and validates every inline request and response example in `openapi.yaml` (including named examples) plus the shared fixtures listed in `FIXTURE_SCHEMAS`. Example and fixture validation use JSON Schema Draft 2020-12 through the standard Python `jsonschema`/`referencing` packages against the OpenAPI document's schemas, enforce the contract's `uri` format, and pin all validator dependencies in [requirements.txt](requirements.txt). Run it from the repository root:

```sh
python3 -m pip install -r backends/implementations/freshrss/extension/openapi/requirements.txt
python3 backends/implementations/freshrss/extension/openapi/validate.py
```

CI runs the `clientauth-schema` workflow job, which installs the pinned requirements and runs `validate.py`. The PHP extension job lints and runs the unit tests; integration tests run against the pinned FreshRSS image.

## Shared fixtures

[fixtures/](fixtures/) contains shared wire examples for metadata (Form and OIDC), token and userinfo responses, and error bodies. They are validated against the named schemas in `validate.py` and are kept consistent with the inline examples and protocol behavior. Add a schema mapping in `validate.py` when adding a fixture.
