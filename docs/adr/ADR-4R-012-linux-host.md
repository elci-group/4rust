# ADR-4R-012: Supported host platform is x86-64 Linux only

- **Status:** Accepted (operator decision, 2026-12-17). Amends directive
  §6.5, §16 and §17 (Rev 1.2).
- **Directive:** ELCI-4RUST-001

## Context

The directive never said which host platforms 4rust supports. P0's
`uni` snapshot was capped at 73/100 by **edwardian** (Windows release
readiness): bash and Python scripts with Unix shebangs, POSIX paths, and
a `0o644` mode literal. That literal is in *console* code, where the
target OS genuinely uses POSIX modes. Without the cap, the graded tools
averaged 91.

Facts that limit which hosts are practical:

- The pinned external tools (`create-fself`, `create-gp4`, `readoelf`,
  `PkgTool.Core`) are taken from OpenOrbis's `bin/linux`, which holds
  x86-64 Linux binaries.
- `cargo-4rust` finds `rust-lld` in the `x86_64-unknown-linux-gnu` host
  sysroot.
- The elci-group toolchain (kaptaind, uni, deliver, BOAR) runs on Linux.

## Decision

1. **The only supported host is x86-64 Linux.** This covers building,
   packaging, deploying and evidence collection. The console target
   (`x86_64-sony-ps4`) is unaffected.
2. **Unsupported hosts fail explicitly** (Principle 10). `cargo-4rust`
   has a `compile_error!` on anything other than `x86_64` Linux, and
   `cargo 4rust doctor` reports the host as a check.
3. **The uni gate skips edwardian** because Windows readiness does not
   apply. The gate runs as `scripts/uni.sh`, which is
   `uni --skip edwardian --fail-under 80 .`, and the phase deliver specs
   call that script, so the scope is recorded in the repository and
   reviewed with it. No other tool is skipped.
4. Shell and Python helper scripts are allowed on this host. P4 still
   moves packaging from `scripts/p0-package.sh` into `cargo 4rust package`,
   but for the CLI contract (§10), not for portability.

## Consequences

- To support macOS or Windows hosts later, a new ADR must reverse this
  one, take edwardian back into the gate, and replace the external tool
  paths.
- Excluding a tool from the gate is a recorded decision. Only an ADR can
  add to the skip list.
