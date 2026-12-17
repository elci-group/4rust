# EVAL-03: Upstream Rust Tier 3 console targets

Source: `rustc +nightly --print target-list` (1.100.0-nightly, commit
feaadeeac, 2026-09-19).

Console targets present: `armv7-sony-vita-newlibeabihf`,
`armv6k-nintendo-3ds`, `aarch64-nintendo-switch-freestanding`,
`mipsel-sony-psp`, `mipsel-sony-psx`, `powerpc64-sony-ps3`.

**There is no PS4 target**, so a custom JSON spec is needed
(ADR-4R-001). Using the `sony` vendor for a console target has upstream
precedent (`ps3`, `psp`, `psx`, `vita`).

## Decision

Follow the Vita and 3DS route to `std`: a vendor `target_os`, a `libc`
crate module, and `std` platform code, upstreamed once P2 conformance
passes (ADR-4R-011). ADR-4R-003 decides in P2 whether `os = "freebsd"`
reuse (EVAL-04) is the better route.
