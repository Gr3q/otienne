#!/usr/bin/env sh
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../../../../.." && pwd)
TARGET="$ROOT/backends/implementations/freshrss/adapter/src/generated"
EXPECTED_VERSION="0.29.1"
if command -v oas3-gen >/dev/null 2>&1; then
  OAS3_GEN=$(command -v oas3-gen)
else
  OAS3_GEN="${CARGO_HOME:-$HOME/.cargo}/bin/oas3-gen"
fi
if [ ! -x "$OAS3_GEN" ]; then
  echo "oas3-gen $EXPECTED_VERSION is required. Install it with: cargo install oas3-gen --version $EXPECTED_VERSION --locked" >&2
  exit 1
fi
INSTALLED_VERSION=$("$OAS3_GEN" --version)
if [ "$INSTALLED_VERSION" != "oas3-gen $EXPECTED_VERSION" ]; then
  echo "oas3-gen $EXPECTED_VERSION is required, found $INSTALLED_VERSION. Install it with: cargo install oas3-gen --version $EXPECTED_VERSION --locked" >&2
  exit 1
fi

generate() {
  output=$1
  (
    cd "$ROOT"
    "$OAS3_GEN" generate client-mod \
      -i contracts/backend/openapi/openapi.yaml \
      -o "$output" \
      --api-name OtiumWireClient \
      --visibility crate \
      --quiet
  )
  python3 "$ROOT/backends/implementations/freshrss/adapter/scripts/fix-openapi-client.py" "$output"
  rustfmt --edition 2024 "$output"/*.rs
}

if [ "${1:-}" = "--check" ]; then
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  generate "$tmp/generated"
  if ! diff -ru "$TARGET" "$tmp/generated" > "$tmp/diff"; then
    cat "$tmp/diff" >&2
    echo "Generated FreshRSS OpenAPI client is stale. Run backends/implementations/freshrss/adapter/scripts/generate-openapi-client.sh" >&2
    exit 1
  fi
else
  generate "$TARGET"
fi
