#!/usr/bin/env python3
"""Clean-room gate (directive §18.1, ADR-4R-004).

Fails if the working tree (tracked plus untracked, not ignored) contains:
  - console system-module binaries (*.sprx, *.prx), or
  - any known Sony key constant. Only SHA-256 digests of the constants are
    stored here, so this scanner never puts the keys in the repository.

Usage: legal-scan.py [REPO_ROOT]
"""
import hashlib
import pathlib
import re
import subprocess
import sys

# sha256(lowercase hex text) of key constants known to appear in PKG tooling.
KEY_DIGESTS = {
    "7263f9765250d108a5c8c203b4345efc8f730709e0ddd1daeaced7558bba0b0d",  # RIF debug key
    "92a84931a40f8733a52361ac7cbd47d925a0fe968098305f7af5d415fe7e58a4",  # keystone HMAC key
}
FORBIDDEN_SUFFIXES = (".sprx", ".prx")
HEX_RUN = re.compile(rb"(?<![0-9a-fA-F])([0-9a-fA-F]{32}|[0-9a-fA-F]{64})(?![0-9a-fA-F])")


def files(root: pathlib.Path):
    out = subprocess.run(
        ["git", "ls-files", "-co", "--exclude-standard", "-z"],
        cwd=root, check=True, capture_output=True,
    ).stdout
    for name in out.split(b"\0"):
        if name:
            yield root / name.decode()


def main() -> int:
    root = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ".").resolve()
    problems = []
    for path in files(root):
        rel = path.relative_to(root)
        if path.suffix.lower() in FORBIDDEN_SUFFIXES:
            problems.append(f"{rel}: system-module binary")
            continue
        if not path.is_file():
            continue
        data = path.read_bytes()
        for match in HEX_RUN.finditer(data):
            digest = hashlib.sha256(match.group(1).lower()).hexdigest()
            if digest in KEY_DIGESTS:
                problems.append(f"{rel}: contains a known key constant")
    for p in problems:
        print(f"legal-scan: {p}", file=sys.stderr)
    print(f"legal-scan: {'FAIL' if problems else 'ok'} ({len(problems)} finding(s))")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
