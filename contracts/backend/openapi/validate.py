#!/usr/bin/env python3
"""Validate the OpenAPI document, examples, fixtures, and recorded extension responses."""

from __future__ import annotations

import argparse
import copy
import json
import re
import sys
from pathlib import Path
from typing import Any

from jsonschema import Draft202012Validator, FormatChecker, ValidationError
from openapi_spec_validator import validate as validate_openapi_spec
from ruamel.yaml import YAML
from ruamel.yaml.error import YAMLError

ROOT = Path(__file__).resolve().parent
SPEC_PATH = ROOT / "openapi.yaml"
FIXTURE_PATH = ROOT / "fixtures" / "change-removed-subscription.json"
REQUIRED_FORMATS = ("date-time", "uri", "uri-reference")


def build_format_checker() -> FormatChecker:
    checker = FormatChecker()
    missing = [name for name in REQUIRED_FORMATS if name not in checker.checkers]
    if missing:
        raise SystemExit(
            "OpenAPI schema validation requires format checkers for "
            + ", ".join(missing)
            + "; install contracts/backend/openapi/requirements.txt"
        )
    return checker


FORMAT_CHECKER = build_format_checker()


def load_spec() -> tuple[dict[str, Any] | None, list[str]]:
    """Load the spec with strict YAML parsing and validate it as OpenAPI 3.1."""
    try:
        spec = YAML(typ="safe").load(SPEC_PATH.read_text(encoding="utf-8"))
    except YAMLError as error:
        return None, [
            f"{SPEC_PATH.name}: invalid YAML: {error}. "
            "Fix the YAML syntax or duplicate mapping keys; strict YAML parsers reject them."
        ]
    if not isinstance(spec, dict):
        return None, [f"{SPEC_PATH.name}: document root must be an object."]
    try:
        validate_openapi_spec(spec)
    except ValidationError as error:
        where = ".".join(str(part) for part in getattr(error, "absolute_path", ()))
        location = f" at {where}" if where else ""
        return None, [
            f"{SPEC_PATH.name}: invalid OpenAPI 3.1 document{location}: {error.message}. "
            "Fix the schema to conform to https://spec.openapis.org/oas/v3.1.0."
        ]
    return spec, []


class SchemaResolver:
    def __init__(self, spec: dict[str, Any]) -> None:
        self.spec = spec

    def resolve(self, node: Any) -> Any:
        if isinstance(node, dict):
            if "$ref" in node:
                ref = node["$ref"]
                if not isinstance(ref, str) or not ref.startswith("#/"):
                    raise ValueError(f"unsupported $ref: {ref!r}")
                target: Any = self.spec
                for part in ref[2:].split("/"):
                    part = part.replace("~1", "/").replace("~0", "~")
                    target = target[part]
                merged = copy.deepcopy(target)
                merged.update({key: value for key, value in node.items() if key != "$ref"})
                return self.resolve(merged)
            return {key: self.resolve(value) for key, value in node.items()}
        if isinstance(node, list):
            return [self.resolve(item) for item in node]
        return node


def validate_value(
    resolver: SchemaResolver,
    schema: dict[str, Any],
    value: Any,
    label: str,
) -> list[str]:
    validator = Draft202012Validator(
        resolver.resolve(schema),
        format_checker=FORMAT_CHECKER,
    )
    return [
        f"{label}: {'.'.join(str(part) for part in error.absolute_path) or '<root>'}: {error.message}"
        for error in validator.iter_errors(value)
    ]


def media_type(content_type: str) -> str:
    return content_type.split(";", 1)[0].strip().lower()


def validate_examples(spec: dict[str, Any], resolver: SchemaResolver) -> tuple[int, list[str]]:
    checked = 0
    errors: list[str] = []
    methods = {"get", "put", "post", "delete", "patch", "head", "options", "trace"}
    for path, item in spec["paths"].items():
        for method, operation in item.items():
            if method not in methods:
                continue
            request_body = operation.get("requestBody")
            if isinstance(request_body, dict):
                for content_type, media in request_body.get("content", {}).items():
                    if "schema" in media and "example" in media:
                        checked += 1
                        errors.extend(
                            validate_value(
                                resolver,
                                media["schema"],
                                media["example"],
                                f"{method.upper()} {path} request {content_type}",
                            )
                        )
            for status, response in operation.get("responses", {}).items():
                resolved_response = resolver.resolve(response)
                for content_type, media in resolved_response.get("content", {}).items():
                    if "schema" in media and "example" in media:
                        checked += 1
                        errors.extend(
                            validate_value(
                                resolver,
                                media["schema"],
                                media["example"],
                                f"{method.upper()} {path} {status} {content_type}",
                            )
                        )
    return checked, errors


def validate_fixture(spec: dict[str, Any], resolver: SchemaResolver) -> list[str]:
    if not FIXTURE_PATH.is_file():
        return [f"missing shared fixture: {FIXTURE_PATH}"]
    fixture = json.loads(FIXTURE_PATH.read_text(encoding="utf-8"))
    schema = spec["components"]["schemas"]["ChangePage"]
    return validate_value(resolver, schema, fixture, "fixture change-removed-subscription.json")


def relative_path(raw_path: str) -> str | None:
    marker = "/CalmColumn/v1"
    if marker in raw_path:
        suffix = raw_path.split(marker, 1)[1]
        return suffix if suffix.startswith("/") else f"/{suffix}"
    marker = "/v1"
    if marker in raw_path:
        suffix = raw_path.split(marker, 1)[1]
        return suffix if suffix.startswith("/") else f"/{suffix}"
    return None


def find_operation(
    spec: dict[str, Any],
    request_path: str,
    method: str,
) -> tuple[str | None, dict[str, Any] | None]:
    path_item = spec["paths"].get(request_path)
    matched_path = request_path
    if path_item is None:
        for template, candidate in spec["paths"].items():
            if "{" not in template:
                continue
            pattern = re.escape(template)
            pattern = re.sub(r"\\\{[^}]+\\\}", r"[^/]+", pattern)
            if re.fullmatch(pattern, request_path):
                path_item = candidate
                matched_path = template
                break
    if path_item is None:
        return None, None
    operation = path_item.get(method)
    if operation is None:
        return matched_path, None
    return matched_path, operation


def response_schema(
    spec: dict[str, Any],
    resolver: SchemaResolver,
    operation: dict[str, Any] | None,
    status: str,
    content_type: str,
) -> tuple[dict[str, Any] | None, str | None, bool]:
    problem_schema = spec["components"]["schemas"]["Problem"]
    problem_type = media_type(content_type) == "application/problem+json"
    if operation is not None:
        response = operation.get("responses", {}).get(status)
        if response is None:
            response = operation.get("responses", {}).get("default")
        if response is not None:
            resolved = resolver.resolve(response)
            content = resolved.get("content", {})
            if not content:
                return None, None, False
            if problem_type and "application/problem+json" in content:
                return content["application/problem+json"]["schema"], "application/problem+json", True
            if "application/json" in content:
                return content["application/json"]["schema"], "application/json", True
            if problem_type:
                return problem_schema, "fallback Problem", False
            return None, None, False
    if problem_type:
        return problem_schema, "fallback Problem", False
    return None, None, False


def validate_trace(
    spec: dict[str, Any],
    resolver: SchemaResolver,
    trace_path: Path,
) -> tuple[int, int, list[str]]:
    if not trace_path.is_file():
        return 0, 0, [f"missing trace file: {trace_path}"]
    checked = 0
    fallbacks = 0
    errors: list[str] = []
    for line_number, line in enumerate(trace_path.read_text(encoding="utf-8").splitlines(), start=1):
        if not line.strip():
            continue
        try:
            record = json.loads(line)
        except json.JSONDecodeError as error:
            errors.append(f"trace line {line_number}: invalid JSON: {error}")
            continue
        method = str(record.get("method", "")).lower()
        raw_path = str(record.get("path", ""))
        path = relative_path(raw_path)
        if path is None:
            continue
        status = str(record.get("status", ""))
        content_type = str(record.get("contentType", ""))
        body = str(record.get("body", ""))
        base_type = media_type(content_type)
        label = f"trace line {line_number} {method.upper()} {path} {status}"
        if status == "304":
            if body:
                errors.append(f"{label}: 304 response must not have a body")
            checked += 1
            continue
        if base_type not in {"application/json", "application/problem+json"}:
            continue
        matched_path, operation = find_operation(spec, path, method)
        if matched_path is None and base_type != "application/problem+json":
            errors.append(f"{label}: path is not defined in openapi.yaml")
            continue
        schema, schema_source, from_operation = response_schema(
            spec,
            resolver,
            operation,
            status,
            content_type,
        )
        if schema is None:
            errors.append(
                f"{label}: no response schema for status {status} with content type {content_type}"
            )
            continue
        try:
            payload = json.loads(body)
        except json.JSONDecodeError as error:
            errors.append(f"{label}: response body is not valid JSON: {error}")
            continue
        if not from_operation:
            fallbacks += 1
        schema_errors = validate_value(
            resolver,
            schema,
            payload,
            f"{label} ({matched_path or path} {schema_source})",
        )
        errors.extend(schema_errors)
        checked += 1
    if checked == 0:
        errors.append(f"trace file contained no validatable responses: {trace_path}")
    return checked, fallbacks, errors


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--trace", type=Path, help="JSONL response trace from CalmColumnExtensionIntegrationTest.php")
    args = parser.parse_args()

    spec, spec_errors = load_spec()
    if spec_errors:
        for error in spec_errors:
            print(f"Schema validation failed: {error}", file=sys.stderr)
        return 1
    assert spec is not None
    resolver = SchemaResolver(spec)
    examples_checked, errors = validate_examples(spec, resolver)
    errors.extend(validate_fixture(spec, resolver))
    trace_checked = 0
    trace_fallbacks = 0
    if args.trace is not None:
        trace_checked, trace_fallbacks, trace_errors = validate_trace(spec, resolver, args.trace)
        errors.extend(trace_errors)

    if errors:
        for error in errors:
            print(f"Schema validation failed: {error}", file=sys.stderr)
        return 1

    summary = f"Validated {examples_checked} inline examples and 1 shared fixture"
    if args.trace is not None:
        summary += (
            f", plus {trace_checked} traced responses"
            f" ({trace_fallbacks} problem responses without a declared status)"
        )
    print(f"{summary} against {SPEC_PATH.relative_to(ROOT)}.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
