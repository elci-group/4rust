# EVAL-04: OrbisFox (prior art: Rust std on PS4)

- **Repository:** github.com/Wkrotik/OrbisFox (last push 2026-10-24,
  11 stars).
- **Licence:** MIT for original OrbisFox material, with listed
  exceptions. Third-party material keeps its own licences.
- **What it is:** a native Gecko browser for homebrew-enabled PS4. It
  builds Rust (pinned 1.99.0) for the console, including `std`, using two
  JSON targets:
  - `x86_64-orbis-freebsd.json`: `llvm-target x86_64-unknown-freebsd`,
    `os freebsd`, `vendor orbis`;
  - `x86_64-scei-ps4.json`: `llvm-target x86_64-scei-ps4`,
    `os freebsd`, `vendor scei`.

  Both use `has-thread-local true`, `panic abort`,
  `disable-redzone true`, `relro full`, `crt-static-respected`, CPU
  `x86-64`, and `target-family unix`.
- **SDK lane:** ps4-homebrew-dev SDK v0.2.1. It imports the console's
  real libc and does not use OpenOrbis's musl.
- **Evidence it reports:** browsing and its "Portable Baseline" entry
  point work on a console. Long stalls and crashes remain. The
  executable-memory gate returns `EPERM`, so there is no JIT.
- **Discipline:** it separates host, link and console evidence, and does
  not claim console execution without proof. This matches directive
  §0.3 and §14.

## Decision

- It is the strongest evidence that `std` on PS4 user space is feasible.
- Its `os = "freebsd"` choice is the main alternative ADR-4R-003 must
  weigh in P2.
- 4rust uses `btver2` as its CPU, where OrbisFox uses `x86-64`. P6
  benchmarks will show whether that matters.
- Collaboration or upstreaming with OrbisFox's Rust lane should be
  explored before P2. Any reuse of its MIT code must keep attribution.
