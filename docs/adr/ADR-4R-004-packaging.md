# ADR-4R-004: PKG packaging backend

- **Status:** Accepted. It was brought forward from P4 because of a P0
  finding, and it amends directive §12.1–12.2 (Rev 1.1).
- **Date:** 2026-12-17
- **Directive:** ELCI-4RUST-001 §12, §2.3, §18

## Context

The directive preferred a pure-Rust PKG builder (§12.1) and also said
Pack "MUST NOT handle any signing or encryption keys that belong to Sony"
(§12.2). P0 found that these conflict:

- Building a homebrew ("fake") PKG requires Sony debug key material. The
  ps4-homebrew-dev SDK's `orbis-mkpkg` defines `RIF_DEBUG_KEY` and
  `KEYSTONE_HMAC_KEY` constants in its source. LibOrbisPkg (PkgTool.Core)
  builds fake PKGs in the same way.
- So any PKG writer inside 4rust would contain Sony keys.

We also found that OpenOrbis v0.5.4's `PkgTool.Core` (a bundled .NET
runtime, LGPL-3.0) aborts on hosts that only have OpenSSL 3 ("No usable
version of libssl was found"). `CLR_OPENSSL_VERSION_OVERRIDE=3` does not
help ("Cannot get required symbol ERR_put_error").

## Decision

1. **The 4rust repository, crates and CI never contain PKG keys.** CI
   adds a check for the known key constants (§18.1).
2. **4rust Pack produces only key-free inputs:** `param.sfo`, the GP4
   project, the icon and the staged files. The final PKG step **calls a
   packager the operator provides**, set with `[pack] packager` in
   `4rust.toml` (`pkgtool` for LibOrbisPkg PkgTool.Core, or
   `orbis-mkpkg` for ps4-homebrew-dev). That packager is installed by the
   operator and is not shipped by 4rust.
3. The directive §12.1 sentence preferring a pure-Rust PKG backend is
   withdrawn. A pure-Rust **SFO and GP4** writer is still the P4 target,
   because neither involves keys.
4. Reproducibility (§17.4) applies to 4rust's own outputs (`eboot.bin`,
   SFO, GP4). For the PKG itself, 4rust records the packager's identity
   and hash in the package manifest. It does not promise the packager is
   reproducible.

## Consequences

- P0 packaging (`scripts/p0-package.sh`) uses PkgTool.Core. On this host
  it stops at the PKG step because of OpenSSL 3. The operator can build
  the PKG on a host with OpenSSL 1.1, or with `orbis-mkpkg`.
- Running a key-bearing packager inside elci-group automation is the
  operator's decision. During P0 an agent's attempt to run one was
  refused by policy, and it now needs explicit operator approval.
