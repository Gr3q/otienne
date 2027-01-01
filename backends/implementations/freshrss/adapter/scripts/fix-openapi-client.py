#!/usr/bin/env python3
from __future__ import annotations

import re
import sys
from pathlib import Path

ATTRIBUTE = r'    #\[serde_as\(as = "Option<oas3_gen_support::StringWithCommaSeparator>"\)\]\n    pub\(crate\) (\w+): Option<(.+)>,\n'
PATTERN = re.compile(ATTRIBUTE)


def item_type(collection: str) -> str | None:
    match = re.fullmatch(r"(?:indexmap::IndexSet|Vec)<(.+)>", collection)
    return match.group(1) if match else None


def fix_types(path: Path) -> None:
    text = path.read_text(encoding="utf-8")
    changed = False

    def replacement(match: re.Match[str]) -> str:
        nonlocal changed
        name = match.group(1)
        collection = match.group(2)
        item = item_type(collection)
        if item is None:
            return match.group(0)
        changed = True
        return (
            "    #[serde_as(as = \"Option<serde_with::StringWithSeparator<"
            "serde_with::formats::CommaSeparator, "
            f"{item}>>\")]\n"
            f"    pub(crate) {name}: Option<{collection}>,\n"
        )

    updated = PATTERN.sub(replacement, text)
    if changed:
        path.write_text(updated, encoding="utf-8")


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: fix-openapi-client.py <generated-dir>", file=sys.stderr)
        return 2
    fix_types(Path(sys.argv[1]) / "types.rs")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
