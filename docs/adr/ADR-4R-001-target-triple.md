# ADR-4R-001: Target triple and target spec

- **Status:** Accepted (provisional). It is based on HOST evidence only.
  A DEVICE run (4R-P0-004) must confirm it before P0 closes.
- **Date:** 2026-12-17
- **Directive:** ELCI-4RUST-001 §6.1

## Context

The directive leaves the LLVM triple behind the Rust target name
`x86_64-sony-ps4` open. These are the candidates:

| Option | LLVM target | Who uses it |
|---|---|---|
| A | `x86_64-pc-freebsd12-elf` | OpenOrbis samples (C/C++) and `vvfa-ps4` [W] |
| B | `x86_64-scei-ps4` | OrbisFox's current native-SDK Rust lane, which has console evidence for browsing (EVAL-04) |
| C | either triple with `"os": "freebsd"` | OrbisFox. This reuses Rust's FreeBSD `std` backend. |

What we observed on this machine (clang 18.1.3, `-target x86_64-scei-ps4 -v`):
`-target-cpu btver2`, PIC level 2, `-funwind-tables=2`,
`-fno-use-init-array`, `-debugger-tuning=sce`, and a stack protector.
Installed rustc (nightly 1.100.0, 2026-09-19) has no PS4 target. It
does have `powerpc64-sony-ps3`, `armv7-sony-vita-newlibeabihf`,
`mipsel-sony-psp`/`psx` and Nintendo targets (EVAL-03).

## Decision

`targets/x86_64-sony-ps4.json` sets:

- `llvm-target = "x86_64-scei-ps4"`. Codegen defaults to `btver2`,
  which matches the hardware. OrbisFox has run this triple on consoles.
- `cpu = "btver2"`. There are no extra feature flags: the CPU name
  implies them, and the build never uses `native` or x86-64-v3.
- `os = "ps4"` and `vendor = "sony"` for P0 and P1. Whether to use
  `os = "freebsd"` (option C) is now **ADR-4R-003's main question, due in
  P2**. Option C reuses upstream `std` straight away, but the `libc`
  crate describes FreeBSD 11+/12+ ABIs, and the console is derived from
  FreeBSD 9. OrbisFox calls this "libc ABI adaptation required".
- `relocation-model = "pic"`, PIE executables, and `disable-redzone = true`
  (OpenOrbis builds and OrbisFox both disable the red zone).
- `relro-level = "partial"`. **This is required:** `create-fself` v0.5.4
  dereferences the `PT_GNU_RELRO` header unconditionally and crashes
  without it (observed. See 4R-P0-003).
- `panic-strategy = "abort"`, `has-thread-local = false`,
  `dynamic-linking = false`. TLS is decided in P1.
- Cargo needs `-Zjson-target-spec` for a JSON target on this nightly.
  `cargo 4rust build` passes it.

## Consequences

- C code in later phases, compiled with clang's `x86_64-scei-ps4` driver,
  defaults to `.ctors` rather than `.init_array`. The 4rust linker script
  only collects `.init_array`, so P3 must pass `-fuse-init-array` or
  collect `.ctors` (an open item for ADR-4R-006).
- If the DEVICE run fails in a way that points at codegen, option A is
  the fallback. Only the target JSON changes.
