#!/usr/bin/env python3
"""Post-process oas3-gen output for known upstream generator limitations.

Tracking issue: https://github.com/Gr3q/CalmColumn/issues/46
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

ATTRIBUTE = r'    #\[serde_as\(as = "Option<oas3_gen_support::StringWithCommaSeparator>"\)\]\n(?P<between>(?:    #\[[^\n]+\]\n)*)    (?P<visibility>pub(?:\(crate\))?) (?P<name>\w+): Option<(?P<collection>.+)>,\n'
PATTERN = re.compile(ATTRIBUTE)
PROBLEM_PARSE = re.compile(
    r"oas3_gen_support::Diagnostics::<\s*Problem\s*,?\s*>\s*::\s*json_with_diagnostics"
    r"\(\s*req,?\s*\)\s*\.\s*await\?"
)
NESTED_PROGRESS = re.compile(
    r"    #\[validate\(nested\)\]\n    pub progress: Option<ReadingProgress>,\n"
)


def item_type(collection: str) -> str | None:
    match = re.fullmatch(r"(?:indexmap::IndexSet|Vec)<(.+)>", collection)
    return match.group(1) if match else None


def fix_types(path: Path) -> None:
    text = path.read_text(encoding="utf-8")
    changed = False

    def replacement(match: re.Match[str]) -> str:
        nonlocal changed
        visibility = match.group("visibility")
        name = match.group("name")
        collection = match.group("collection")
        item = item_type(collection)
        if item is None:
            return match.group(0)
        changed = True
        return (
            "    #[serde_as(as = \"Option<serde_with::StringWithSeparator<"
            "serde_with::formats::CommaSeparator, "
            f"{item}>>\")]\n"
            + match.group("between")
            + f"    {visibility} {name}: Option<{collection}>,\n"
        )

    updated = PATTERN.sub(replacement, text)
    if changed:
        path.write_text(updated, encoding="utf-8")


def fix_problem_parsing(path: Path) -> None:
    text = path.read_text(encoding="utf-8")
    updated = PROBLEM_PARSE.sub("crate::parse_problem_response(req).await?", text)
    if updated != text:
        path.write_text(updated, encoding="utf-8")


def top_level_items(lines: list[str]) -> list[dict[str, object]]:
    """Return generated top-level structs/enums with their leading attributes."""
    items: list[dict[str, object]] = []
    pending: list[tuple[int, int]] = []
    i = 0
    while i < len(lines):
        line = lines[i]
        if line.startswith("#["):
            start = i
            balance = 0
            while i < len(lines):
                balance += lines[i].count("[") - lines[i].count("]")
                if balance <= 0:
                    break
                i += 1
            pending.append((start, i))
            i += 1
            continue
        match = re.match(r"pub (struct|enum) (\w+)", line)
        if match and pending:
            items.append({
                "kind": match.group(1),
                "name": match.group(2),
                "header": i,
                "attrs": [lines[a : b + 1] for a, b in pending],
                "attr_ranges": pending,
            })
            pending = []
            i += 1
            continue
        if line and not line.startswith(" ") and not line.startswith("#[") and not line.startswith("///"):
            pending = []
        i += 1
    return items


def allow_response_unknown_fields(path: Path) -> None:
    """Generated response/shared models ignore additive fields from newer servers."""
    text = path.read_text(encoding="utf-8")
    lines = text.splitlines(keepends=True)
    removals: set[int] = set()
    replacements: dict[int, str] = {}
    for item in top_level_items(lines):
        if item["kind"] != "struct":
            continue
        for attr in item["attrs"]:
            attr_text = "".join(attr)
            if "Deserialize" not in attr_text:
                continue
            for start, end in item["attr_ranges"]:
                for index in range(start, end + 1):
                    line = lines[index]
                    if "deny_unknown_fields" not in line:
                        continue
                    if re.fullmatch(r"#\[serde\(deny_unknown_fields\)\]\n?", line):
                        removals.add(index)
                    else:
                        replacements[index] = line.replace(
                            "deny_unknown_fields, ", ""
                        ).replace(", deny_unknown_fields", "")
    for index, value in replacements.items():
        lines[index] = value
    result = [line for index, line in enumerate(lines) if index not in removals]
    updated = "".join(result)
    if updated != text:
        path.write_text(updated, encoding="utf-8")


def add_tolerant_enum_variants(path: Path) -> None:
    """Response-capable closed enums keep unknown values instead of failing parse."""
    text = path.read_text(encoding="utf-8")
    lines = text.splitlines(keepends=True)
    items = top_level_items(lines)
    # Work from the bottom so earlier insertions do not shift later indices.
    for item in reversed(items):
        if item["kind"] != "enum":
            continue
        attr_text = "".join("".join(attr) for attr in item["attrs"])
        if "Deserialize" not in attr_text or "#[serde(untagged)]" in attr_text:
            continue
        header = item["header"]
        closing = header
        while closing < len(lines) and lines[closing] != "}\n":
            closing += 1
        if closing >= len(lines):
            continue
        name = item["name"]
        enum_body = "".join(lines[header:closing])
        if "    Unknown,\n" not in enum_body:
            lines[closing:closing] = [
                "    /// Unknown value received from a newer server; clients tolerate it and must not send it in requests.\n",
                "    #[serde(other)]\n",
                "    Unknown,\n",
            ]
        # Rebuild text and update the generated Display/FromStr impls for this enum.
        text = "".join(lines)
        display_start = text.find(f"impl core::fmt::Display for {name} ")
        if display_start != -1:
            display_end = text.find("\n}\n", display_start)
            if display_end != -1:
                block = text[display_start:display_end]
                if "Self::Unknown" not in block:
                    block = re.sub(
                        r"(\n        \}\n    \})$",
                        '\n            Self::Unknown => write!(f, "unknown"),\\1',
                        block,
                    )
                text = text[:display_start] + block + text[display_end:]
        from_str_start = text.find(f"impl core::str::FromStr for {name} ")
        if from_str_start != -1:
            from_str_end = text.find("\n}\n", from_str_start)
            if from_str_end != -1:
                block = text[from_str_start:from_str_end]
                wildcard = block.find("\n            _ =>")
                closing = block.rfind("\n        }\n    }")
                if (
                    wildcard != -1
                    and closing != -1
                    and "Ok(Self::Unknown)" not in block
                ):
                    block = (
                        block[:wildcard]
                        + "\n            _ => Ok(Self::Unknown),"
                        + block[closing:]
                    )
                text = text[:from_str_start] + block + text[from_str_end:]
        lines = text.splitlines(keepends=True)
    path.write_text("".join(lines), encoding="utf-8")


def fix_nullable_progress(path: Path) -> None:
    text = path.read_text(encoding="utf-8")
    replacement = (
        "    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n"
        "    #[validate(nested)]\n"
        "    pub progress: Option<Option<ReadingProgress>>,\n"
    )
    updated = NESTED_PROGRESS.sub(replacement, text, count=1)
    if updated != text:
        path.write_text(updated, encoding="utf-8")


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: fix-rust-client.py <generated-dir>", file=sys.stderr)
        return 2
    types_path = Path(sys.argv[1]) / "types.rs"
    fix_types(types_path)
    fix_problem_parsing(types_path)
    allow_response_unknown_fields(types_path)
    fix_nullable_progress(types_path)
    add_tolerant_enum_variants(types_path)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
