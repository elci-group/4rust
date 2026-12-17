#!/usr/bin/env bash
# Verification gate used by kaptaind and CI.
set -euo pipefail
cd "$(dirname "$0")/.."

# The directive is normative: it must exist and carry its identifier.
grep -q 'ELCI-4RUST-001' docs/DIRECTIVE.md

# Rust gates apply once the host workspace exists (directive §17.1).
if [[ -f Cargo.toml ]]; then
  cargo fmt --check
  cargo clippy --workspace --all-targets -- -D warnings
  cargo test --workspace
fi
