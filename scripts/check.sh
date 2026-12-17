#!/usr/bin/env bash
# Verification gate used by kaptaind and CI (directive §17.1, §18.1).
set -euo pipefail
cd "$(dirname "$0")/.."

# The directive is normative: it must exist and carry its identifier.
grep -q 'ELCI-4RUST-001' docs/DIRECTIVE.md

# Clean-room gate: no system modules, no key constants.
python3 -I scripts/legal-scan.py .

# Host workspace.
cargo fmt --all --check
cargo fmt --all --check --manifest-path console/Cargo.toml
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Console lane: needs the pinned OpenOrbis tools (cargo 4rust doctor).
OO="${OO_PS4_TOOLCHAIN:-${FOURRUST_DEPS:-${XDG_CACHE_HOME:-$HOME/.cache}/4rust/deps}/openorbis-v0.5.4/OpenOrbis/PS4Toolchain}"
if [[ -x "$OO/bin/linux/create-fself" ]]; then
  cargo build -q -p cargo-4rust
  (cd console && ../target/debug/cargo-4rust 4rust build -p hello --release)
else
  echo "check: SKIP console build: OpenOrbis tools not found at $OO (see cargo 4rust doctor)"
fi
