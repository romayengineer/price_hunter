#!/usr/bin/env bash
# Counts Rust lines of code per crate.
# Usage: bash scripts/loc-per-crate.sh   (run from the workspace root)
# Output: two columns, CRATE and LOC (all *.rs files under crates/<name>).
set -euo pipefail

cd "$(dirname "$0")/.."

printf '%-37s %s\n' "CRATE" "LOC"
for crate in crates/*/; do
  name=$(basename "$crate")
  loc=$(find "$crate" -name '*.rs' -exec cat {} + | wc -l)
  printf '%-32s %s\n' "$name" "$loc"
done
