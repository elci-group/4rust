# 4rust

Native Rust for PlayStation 4: an ecosystem for recompiling existing Rust
applications so they run natively in the PS4's user space. It needs no
Linux, no WebAssembly and no instruction-set emulation.

The technical directive is **ELCI-4RUST-001** in
[`docs/DIRECTIVE.md`](docs/DIRECTIVE.md).

## Status: P0 (toolchain feasibility), host lane done, device run pending

| | Lane | Result |
|---|---|---|
| Toolchain verified and recorded (`cargo 4rust doctor`) | HOST | pass ([4R-P0-001](evidence/4R-P0-001.json)) |
| NID computation: spec vectors and converter cross-check | HOST | pass ([4R-P0-002](evidence/4R-P0-002.json)) |
| `no_std` Rust probe → ELF → OELF/fSELF, reproducible, 4rust's own CRT, stubs and linker script | HOST | pass ([4R-P0-003](evidence/4R-P0-003.json)) |
| Probe runs on a console | DEVICE | **pending** ([4R-P0-004](evidence/4R-P0-004.json)) |
| Hand packaging to PKG on this host | HOST | fail: packager needs OpenSSL 1.x ([4R-P0-005](evidence/4R-P0-005.json)) |

Nothing has been run on a PS4 yet.

## Build the P0 probe

The host must be **x86-64 Linux**; no other host is supported (ADR-4R-012).
You need nightly Rust with `rust-src`, clang, and the OpenOrbis v0.5.4
release archive unpacked in `~/.cache/4rust/deps/` (or set `$FOURRUST_DEPS` or
`$OO_PS4_TOOLCHAIN`). Third-party toolchains stay outside the repository.

```bash
cargo build -p cargo-4rust
./target/debug/cargo-4rust 4rust doctor            # writes toolchain.lock
cd console
../target/debug/cargo-4rust 4rust build -p hello --release
# → console/target/4rust/release/hello/eboot.bin + link-manifest.json
../scripts/p0-package.sh                           # PKG, via your packager (ADR-4R-004)
```

Installing the PKG needs a homebrew-enabled console that you own. 4rust
does not explain how to prepare one (directive §2.3). On the console,
the probe writes `/data/4rust/p0-hello.txt`, which should match
[`docs/p0/expected-p0-hello.txt`](docs/p0/expected-p0-hello.txt), and
prints `4rust:` lines to the kernel log.

## Layout

- `crates/`: host tools (`cargo-4rust`, `fourrust-nid`).
- `console/`: crates built for the PS4 (`fourrust-sys`, `fourrust-rt`,
  `hello`).
- `targets/`, `link/`: the target spec and linker script.
- `docs/adr/`, `docs/evaluations/`: decisions and P0 evaluations.
- `evidence/`: evidence records. `deliver/`: phase acceptance specs.
- `scripts/uni.sh`: the scoped uni gate (`uni --skip edwardian --fail-under 80 .`).

## Legal

Licensed MIT OR Apache-2.0. 4rust is an independent project. It is not
affiliated with, endorsed by or sponsored by Sony Interactive
Entertainment. See [`LEGAL.md`](LEGAL.md).
