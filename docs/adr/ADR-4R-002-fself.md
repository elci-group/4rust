# ADR-4R-002: Producing fSELF executables

- **Status:** Accepted for P0–P3. Revisit at P4.
- **Date:** 2026-12-17
- **Directive:** ELCI-4RUST-001 §6.3

## Context

The console loads `eboot.bin` as a (fake-signed) SELF that wraps an
Orbis ELF (OELF). The OELF has SCE program headers (`SCE_RELRO`,
`SCE_PROC_PARAM`, `SCE_DYNLIBDATA`) and NID-encoded imports. OpenOrbis
`create-fself` (Go, GPL-3.0) converts a standard ELF into an OELF and
an fSELF.

## Decision

1. **4rust writes everything that ends up inside the executable.**
   - Entry point and process parameters come from `console/fourrust-rt`.
   - The linker script is `link/orbis.ld`.
   - Link-only import stubs are generated from
     `console/fourrust-sys/symbols/*.txt` by `cargo 4rust build`.

   The executable links nothing from OpenOrbis: no `crt1.o`, no
   `libc.a`, no stub `.so`.
2. **`create-fself` runs as an external program** for the ELF→OELF→fSELF
   step. Running a GPL program does not put its licence on its output,
   unless the output contains a copy of the program. The fSELF holds our
   code plus structures the tool generates (ADR-4R-007).
3. Every build cross-checks the converter: `cargo 4rust build` computes
   each import's NID with `fourrust-nid` and requires it to appear in the
   OELF. This makes any mismatch between the NID algorithm and the
   converter a build failure.
4. The pinned version is v0.5.4, from the release archive with sha256
   `3c7cd5bb…4526`. `cargo 4rust doctor` checks the hash and records the
   binary hashes in `toolchain.lock`.

## Consequences

- Builds need the OpenOrbis tool binaries (x86-64 Linux, static Go)
  in the per-machine cache (`~/.cache/4rust/deps`, or `$FOURRUST_DEPS`)
  or at `$OO_PS4_TOOLCHAIN`. They are never kept in the repository.
- At P4, a clean-room Rust converter becomes an option. It would remove
  the Go binary dependency and make output reproducible by construction.
  The format facts it needs are in the public OELF specification. The
  converter involves **no keys**: a fake SELF carries a constant auth-info
  blob. That is not true of PKGs (ADR-4R-004).
