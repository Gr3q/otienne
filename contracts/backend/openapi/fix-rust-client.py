#!/usr/bin/env python3
from __future__ import annotations

import re
import sys
from pathlib import Path

ATTRIBUTE = r'    #\[serde_as\(as = "Option<oas3_gen_support::StringWithCommaSeparator>"\)\]\n    (pub(?:\(crate\))?) (\w+): Option<(.+)>,\n'
PATTERN = re.compile(ATTRIBUTE)
PROBLEM_PARSE = re.compile(
    r"oas3_gen_support::Diagnostics::<\s*Problem\s*,?\s*>\s*::\s*json_with_diagnostics"
    r"\(\s*req,?\s*\)\s*\.\s*await\?"
)


def item_type(collection: str) -> str | None:
    match = re.fullmatch(r"(?:indexmap::IndexSet|Vec)<(.+)>", collection)
    return match.group(1) if match else None


def fix_types(path: Path) -> None:
    text = path.read_text(encoding="utf-8")
    changed = False

    def replacement(match: re.Match[str]) -> str:
        nonlocal changed
        visibility = match.group(1)
        name = match.group(2)
        collection = match.group(3)
        item = item_type(collection)
        if item is None:
            return match.group(0)
        changed = True
        return (
            "    #[serde_as(as = \"Option<serde_with::StringWithSeparator<"
            "serde_with::formats::CommaSeparator, "
            f"{item}>>\")]\n"
            f"    {visibility} {name}: Option<{collection}>,\n"
        )

    updated = PATTERN.sub(replacement, text)
    if changed:
        path.write_text(updated, encoding="utf-8")


def fix_problem_parsing(path: Path) -> None:
    text = path.read_text(encoding="utf-8")
    updated = PROBLEM_PARSE.sub("crate::parse_problem_response(req).await?", text)
    if updated != text:
        path.write_text(updated, encoding="utf-8")


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: fix-rust-client.py <generated-dir>", file=sys.stderr)
        return 2
    types_path = Path(sys.argv[1]) / "types.rs"
    fix_types(types_path)
    fix_problem_parsing(types_path)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
