#!/usr/bin/env python3
"""Validate the ClientAuth OpenAPI document, inline examples, and shared fixtures."""

from __future__ import annotations

import json
import sys
from pathlib import Path
from typing import Any

from jsonschema import Draft202012Validator, FormatChecker, ValidationError
from openapi_spec_validator import validate as validate_openapi_spec
from referencing import Registry, Resource
from referencing.jsonschema import DRAFT202012
from ruamel.yaml import YAML
from ruamel.yaml.error import YAMLError

ROOT = Path(__file__).resolve().parent
SPEC_PATH = ROOT / "openapi.yaml"
SPEC_URI = "urn:freshrss:clientauth-json-api"
FIXTURE_SCHEMAS = {
    "metadata-form.json": "/components/schemas/Metadata",
    "metadata-oidc.json": "/components/schemas/Metadata",
    "token-response.json": "/components/schemas/TokenResponse",
    "userinfo-response.json": "/components/schemas/UserInfoResponse",
    "error-invalid-request.json": "/components/schemas/Error",
}
REQUIRED_FORMATS = ("date-time", "uri", "uri-reference")


def build_format_checker() -> FormatChecker:
    checker = FormatChecker()
    missing = [name for name in REQUIRED_FORMATS if name not in checker.checkers]
    if missing:
        raise SystemExit(
            "OpenAPI schema validation requires format checkers for "
            + ", ".join(missing)
            + "; install backends/implementations/freshrss/extension/openapi/requirements.txt"
        )
    return checker


FORMAT_CHECKER = build_format_checker()


def load_spec() -> tuple[dict[str, Any] | None, Registry | None, list[str]]:
    try:
        spec = YAML(typ="safe").load(SPEC_PATH.read_text(encoding="utf-8"))
    except YAMLError as error:
        return None, None, [
            f"{SPEC_PATH.name}: invalid YAML: {error}. "
            "Fix the YAML syntax or duplicate mapping keys; strict YAML parsers reject them."
        ]
    if not isinstance(spec, dict):
        return None, None, [f"{SPEC_PATH.name}: document root must be an object."]
    try:
        validate_openapi_spec(spec)
    except ValidationError as error:
        where = ".".join(str(part) for part in getattr(error, "absolute_path", ()))
        location = f" at {where}" if where else ""
        return None, None, [
            f"{SPEC_PATH.name}: invalid OpenAPI 3.1 document{location}: {error.message}. "
            "Fix the schema to conform to https://spec.openapis.org/oas/v3.1.0."
        ]
    registry = Registry().with_resource(
        SPEC_URI,
        Resource.from_contents(spec, default_specification=DRAFT202012),
    )
    return spec, registry, []


def escape_pointer(token: str) -> str:
    return token.replace("~", "~0").replace("/", "~1")


def resolve_local_ref(
    registry: Registry,
    value: dict[str, Any],
    pointer: str,
) -> tuple[dict[str, Any], str]:
    ref = value.get("$ref")
    if not isinstance(ref, str) or not ref.startswith("#/"):
        return value, pointer
    resolved = registry.resolver(SPEC_URI).lookup(ref).contents
    if not isinstance(resolved, dict):
        raise ValueError(f"$ref {ref!r} does not resolve to an object")
    return resolved, ref[1:]


def validate_value(
    registry: Registry,
    schema_pointer: str,
    value: Any,
    label: str,
) -> list[str]:
    validator = Draft202012Validator(
        {"$ref": f"{SPEC_URI}#{schema_pointer}"},
        registry=registry,
        format_checker=FORMAT_CHECKER,
    )
    return [
        f"{label}: {'.'.join(str(part) for part in error.absolute_path) or '<root>'}: {error.message}"
        for error in validator.iter_errors(value)
    ]


def example_values(media: dict[str, Any]) -> list[tuple[str, Any]]:
    examples: list[tuple[str, Any]] = []
    if "example" in media:
        examples.append(("example", media["example"]))
    named = media.get("examples")
    if isinstance(named, dict):
        for name, entry in named.items():
            if isinstance(entry, dict) and "value" in entry:
                examples.append((f"examples.{name}", entry["value"]))
    return examples


def validate_media_examples(
    registry: Registry,
    media: dict[str, Any],
    schema_pointer: str,
    label: str,
) -> tuple[int, list[str]]:
    if "schema" not in media:
        return 0, []
    checked = 0
    errors: list[str] = []
    for name, value in example_values(media):
        checked += 1
        errors.extend(
            validate_value(
                registry,
                schema_pointer,
                value,
                f"{label} ({name})",
            )
        )
    return checked, errors


def validate_examples(
    spec: dict[str, Any],
    registry: Registry,
) -> tuple[int, list[str]]:
    checked = 0
    errors: list[str] = []
    methods = {"get", "put", "post", "delete", "patch", "head", "options", "trace"}
    for path, item in spec.get("paths", {}).items():
        if not isinstance(item, dict):
            continue
        for method, operation in item.items():
            if method not in methods or not isinstance(operation, dict):
                continue
            operation_pointer = f"/paths/{escape_pointer(path)}/{method}"
            request_body = operation.get("requestBody")
            if isinstance(request_body, dict):
                resolved, base = resolve_local_ref(
                    registry,
                    request_body,
                    f"{operation_pointer}/requestBody",
                )
                for content_type, media in resolved.get("content", {}).items():
                    if not isinstance(media, dict):
                        continue
                    count, media_errors = validate_media_examples(
                        registry,
                        media,
                        f"{base}/content/{escape_pointer(content_type)}/schema",
                        f"{method.upper()} {path} request {content_type}",
                    )
                    checked += count
                    errors.extend(media_errors)
            for status, response in operation.get("responses", {}).items():
                if not isinstance(response, dict):
                    continue
                resolved, base = resolve_local_ref(
                    registry,
                    response,
                    f"{operation_pointer}/responses/{escape_pointer(str(status))}",
                )
                for content_type, media in resolved.get("content", {}).items():
                    if not isinstance(media, dict):
                        continue
                    count, media_errors = validate_media_examples(
                        registry,
                        media,
                        f"{base}/content/{escape_pointer(content_type)}/schema",
                        f"{method.upper()} {path} {status} {content_type}",
                    )
                    checked += count
                    errors.extend(media_errors)
    return checked, errors


def validate_fixtures(registry: Registry) -> tuple[int, list[str]]:
    checked = 0
    errors: list[str] = []
    fixture_dir = ROOT / "fixtures"
    for filename, schema_pointer in FIXTURE_SCHEMAS.items():
        path = fixture_dir / filename
        if not path.is_file():
            errors.append(f"missing shared fixture: {path}")
            continue
        try:
            fixture = json.loads(path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as error:
            errors.append(f"fixture {filename}: invalid JSON: {error}")
            continue
        checked += 1
        errors.extend(validate_value(registry, schema_pointer, fixture, f"fixture {filename}"))
    return checked, errors


def main() -> int:
    spec, registry, spec_errors = load_spec()
    if spec_errors:
        for error in spec_errors:
            print(f"Schema validation failed: {error}", file=sys.stderr)
        return 1
    assert spec is not None
    assert registry is not None
    examples_checked, errors = validate_examples(spec, registry)
    fixtures_checked, fixture_errors = validate_fixtures(registry)
    errors.extend(fixture_errors)
    if errors:
        for error in errors:
            print(f"Schema validation failed: {error}", file=sys.stderr)
        return 1
    print(
        f"Validated {examples_checked} inline examples and {fixtures_checked} shared fixtures "
        f"against {SPEC_PATH.relative_to(ROOT)}."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
