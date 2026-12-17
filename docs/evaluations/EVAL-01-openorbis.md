# EVAL-01: OpenOrbis PS4 Toolchain

- **Version:** v0.5.4 (release published 2026-01-04, last push 2026-02-27),
  asset `toolchain-llvm-18.tar.gz`, 158,688,666 bytes, sha256
  `3c7cd5bb593ca74fa1c13fd59f3938dc0fc07985167f7275063019e63abe4526`.
  The download was verified against that digest.
- **Licence:** GPL-3.0 (repository). The bundled LibOrbisPkg tools are
  LGPL-3.0. The musl fork has no licence detected (NOASSERTION; upstream
  musl is MIT).
- **Provides:** headers, link stubs for about 1,000 `libkernel` symbols
  and many `libSce*` modules, a CRT (`crt1.o`: `_start` passes the
  loader's argument block in `rdi` to `__libc_start_main`), a static musl
  `libc.a`, `libc++`, `link.x`, `create-fself`, `create-gp4` and
  `readoelf` (static Go), and `PkgTool.Core` (bundled .NET).
  `docs/MD/OELF Specification` covers process parameters, dynlib data
  and the NID algorithm.
- **Precedent:** `/home/sal/vvfa-ps4` compiled C with this release and
  Clang 18.

## Findings

- 4rust's own ELF went through `create-fself` and gave the same OELF
  segment structure as OpenOrbis's own C `hello_world` built through
  their pipeline (4R-P0-003).
- `create-fself` crashes (nil dereference) when the input has no
  `PT_GNU_RELRO`. ADR-4R-001 enables RELRO for that reason.
- `PkgTool.Core` aborts on OpenSSL-3-only hosts (ADR-4R-004).

## Decision

Wrap `create-fself` and `create-gp4` as external programs. Use the docs
as a source of interface facts, recorded in `LEGAL.md`. Link nothing
from the toolchain (ADR-4R-007).
