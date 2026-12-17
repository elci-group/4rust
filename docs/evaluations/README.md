# Community infrastructure evaluations (P0, directive §4.3)

Each record states: licence, maintenance state, what the item provides,
what 4rust takes from it (reuse, wrap, fork or ignore), and why. All
records were checked on 2026-12-17.

| ID | Item | Decision |
|---|---|---|
| [EVAL-01](EVAL-01-openorbis.md) | OpenOrbis PS4 Toolchain v0.5.4 | **Wrap** its tools as external programs. Use its docs as an interface source. Link nothing from it. |
| [EVAL-02](EVAL-02-ps4-homebrew-sdk.md) | ps4-homebrew-dev SDK v0.13 | **Reference** for the real-libc design in P2. Candidate operator packager. |
| [EVAL-03](EVAL-03-rust-tier3.md) | Upstream Rust Tier 3 console targets | **Follow** the Vita/3DS pattern for upstreaming |
| [EVAL-04](EVAL-04-orbisfox.md) | OrbisFox (Rust std on PS4) | **Study and consider joining.** The closest prior art. |
| [EVAL-05](EVAL-05-shadps4.md) | shadPS4 emulator | **Candidate** EMU lane. Not run in P0. |
| [EVAL-06](EVAL-06-deploy-log.md) | Console install and log services | **Deferred** to ADR-4R-005 (P4). Needs the rig. |
