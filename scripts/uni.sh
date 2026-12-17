#!/usr/bin/env bash
# The 4rust uni gate (AGENTS.md policy; directive §16).
# 4rust supports only x86-64 Linux hosts (ADR-4R-012), so edwardian (Windows
# release readiness) is out of scope. Only an ADR may change the skip list.
set -euo pipefail
cd "$(dirname "$0")/.."
exec uni --skip edwardian --fail-under 80 "$@" .
