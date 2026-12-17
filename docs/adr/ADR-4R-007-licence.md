# ADR-4R-007: 4rust licence and linked components

- **Status:** Accepted. Lwoodz holds the configuration. This is the
  P0 linked-component review.
- **Date:** 2026-12-17
- **Directive:** ELCI-4RUST-001 §18.2

## Decision

- 4rust is licensed `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE`,
  `lwoodz.toml`).
- **Rule:** an executable built by 4rust contains only code under
  permissive licences, unless its author opts in otherwise. No GPL or
  LGPL code is linked into a user binary by default.

## P0 linked-component review

| Component | Licence (observed) | How 4rust uses it | Ends up in user binaries? |
|---|---|---|---|
| 4rust crates (`fourrust-sys`, `fourrust-rt`) | MIT OR Apache-2.0 | linked | yes |
| Rust `core`, `compiler_builtins` (build-std) | MIT OR Apache-2.0 | linked | yes |
| Generated import stubs | 4rust-generated | link-time only | no: imports become NID strings |
| OpenOrbis toolchain v0.5.4 (headers, `crt1.o`, musl `libc.a`, stub `.so`) | GPL-3.0 (repo), musl fork NOASSERTION | **not used** | no |
| OpenOrbis `create-fself` | GPL-3.0 | external program (ADR-4R-002) | no: the output is generated data |
| OpenOrbis `create-gp4`, `readoelf` | GPL-3.0 (repo) | external programs | no |
| LibOrbisPkg `PkgTool.Core` | LGPL-3.0 | operator-provided packager (ADR-4R-004) | no |
| ps4-homebrew-dev SDK v0.13 | GPL-3.0-or-later | evaluation only. Candidate packager. | no |
| shadPS4 | GPL-2.0 | candidate EMU lane | no |

Licences come from the GitHub repository metadata and the shipped
LICENSE files on 2026-12-17.

## Consequences for later phases

- **P2 (`std`) must not link OpenOrbis's static musl.** The licence-clean
  route is the one the ps4-homebrew-dev SDK and OrbisFox use: import the
  console's own C library (`libSceLibcInternal`) and `libkernel` by NID,
  so no third-party libc is linked. Any glue code 4rust needs is
  written by 4rust.
- C and C++ dependencies (P3) need a C++ runtime decision (ADR-4R-006).
  OpenOrbis's `libc++` build would bring licence obligations of its own.

## Lwoodz result

`lwoodz --check` (2026-12-17): **PASS** for `MIT OR Apache-2.0`. It found
41 dependencies, 0 incompatible and 0 dependency warnings. It raised two
advisory warnings:

- `LICENSE_MISMATCH`: Lwoodz's detection reads the `LICENSE` notice as
  MIT. The notice states the dual licence and points to `LICENSE-MIT` and
  `LICENSE-APACHE`.
- `MISSING_SPDX_MANIFEST`: `lwoodz generate` has not been run, because
  its `overwrite = true` setting would replace the licence files written
  by hand.

(Correction: an earlier version of this note said Lwoodz produced no
output. That was wrong. It was invoked through `env -u …`, and on this
machine `~/.local/bin/env` shadows `/usr/bin/env` and silently runs
nothing. Lwoodz itself works.)
