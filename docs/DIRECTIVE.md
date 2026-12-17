# 4RUST

## Native Rust for PlayStation 4

| Field | Value |
|---|---|
| Directive | **ELCI-4RUST-001** |
| Revision | 1.2 (2026-12-17) |
| Status | Technical Directive (normative). P0 is in progress: see `evidence/` and `deliver/phase-P0.deliver.toml`. |
| Organisation | elci-group |
| Implementation language | Rust (toolchain and host tools), with Rust running on the console |
| Primary tier | T1: native user-space execution under the PS4 operating system |
| Research tier | T2: bare-metal execution (4rust Metal), with its own gate |
| Core principle | Recompile existing Rust for the console without modifying it. Keep platform differences in the platform layers. Claim only what has been measured. |

> **Write once in Rust. Compile for PlayStation. Execute natively.**

### Revision history

| Rev | Date | Change |
|---|---|---|
| 1.0 | 2026-12-17 | First issue. |
| 1.1 | 2026-12-17 | P0 findings. **§12.1–12.2 amended by ADR-4R-004:** 4rust never contains PKG keys, and the final PKG step calls a packager the operator provides (building a fake PKG needs Sony debug key material). The pure-Rust PKG backend preference is withdrawn; SFO and GP4 writers stay in scope. **§6.1:** the target-spec sketch is superseded by ADR-4R-001 and `targets/x86_64-sony-ps4.json` (`relro-level = "partial"` is required by `create-fself`; `os` stays `"ps4"` until ADR-4R-003, which now weighs OrbisFox's `os = "freebsd"` route). **§4.3:** the evaluations are in `docs/evaluations/`. They add the ps4-homebrew-dev SDK and OrbisFox (Rust `std` on PS4) as prior art. |
| 1.2 | 2026-12-17 | **ADR-4R-012:** x86-64 Linux is the only supported host (§6.5, §17.1). The uni gate is `scripts/uni.sh` (`uni --skip edwardian --fail-under 80 .`) because Windows readiness does not apply. Only an ADR may add to the skip list (§16). |

---

## 0. How to read this directive

### 0.1 Normative language

**MUST**, **MUST NOT**, **SHOULD**, **SHOULD NOT** and **MAY** follow RFC 2119.
Anything not marked with one of these is informative.

### 0.2 Fact status labels

Statements about the platform carry one of the labels below. A
statement's label changes only when evidence (§14) changes it.

| Label | Meaning |
|---|---|
| **[W]** | Seen in the elci-group workspace on 2026-12-17, with the path given. |
| **[P]** | Public knowledge about the PS4 or its community tooling. Nobody has checked it for 4rust yet. |
| **[H]** | Hypothesis or design intent. It needs evidence before anyone relies on it. |

No **[P]** or **[H]** statement can be used to accept a phase. Acceptance
needs evidence records (§14.3).

### 0.3 Claim discipline

The originating proposal said that no toolchain, SDK compatibility or
hardware execution has been verified, and that still holds. 4rust MUST
keep that honesty in everything it produces: README files, audit reports,
CLI output, release notes and benchmark summaries.

- A capability is **AVAILABLE** only when a device-lane evidence record
  (§14.1) shows it working.
- Host-lane and emulator-lane results MUST be labelled with their lane.
  They are never presented as console results.
- The portability scores in the originating proposal (pure algorithms
  98/100, … OS-specific 15/100) are **[H]** priors. They MUST NOT be
  published as compatibility rates until the P9 corpus (§20) has measured
  them. After that, only the measured figures may be published.

---

## 1. Executive definition

4rust is a native Rust execution and portability ecosystem for the
PlayStation 4. It is more than a cross-compiler. It lets an existing
Rust application run on PS4 hardware with minimal source changes. It
MUST NOT require:

- a Linux installation on the console,
- WebAssembly, or
- instruction-set emulation.

The PS4 CPU is x86-64 (AMD Jaguar, `btver2`) **[P]**. Generating machine
code is therefore close to solved. The engineering work lies in:

1. making the operating-system interfaces (libc, threads, files, sockets,
   time, entropy) fit what Rust's `std` expects;
2. the executable format, dynamic linking and symbol resolution (SELF/ELF
   images and NID-resolved imports) **[P]**;
3. memory management under a fixed title memory pool;
4. packaging, deployment and debugging without an official SDK;
5. hardware access (display, input, audio, GPU) behind a stable Rust API.

4rust answers this question:

> **"Can this Rust program run natively on a PS4? If it can, what does it
> take? If it cannot, exactly why not?"**

It does not answer "how do I rewrite my program for the PS4?". Needing a
rewrite counts as a 4rust defect, unless the program's purpose depends on
an OS facility the console does not have.

---

## 2. Scope

### 2.1 Execution tiers

| Tier | Name | Description | Status |
|---|---|---|---|
| **T1** | Native user-space | A homebrew process under the PS4 OS. It uses the system libraries and services, is packaged as an installable PKG, and launches from the system shell. | Primary objective, P0–P9 |
| **T2** | Bare metal (4rust Metal) | A separate execution environment with no PS4 OS services. | Research objective, P10, with its own gate (§20, P10) |

T1 work MUST NOT be held back to serve T2. The two tiers MAY share
`no_std` crates (core runtime, allocators, codecs). They MUST NOT share
assumptions about the OS.

### 2.2 In scope

- A Rust compilation target for the PS4 user-space ABI, with a `std`
  implementation for it.
- Host tooling: `cargo-4rust` (audit, build, package, deploy, profile,
  doctor).
- Platform crates for runtime, HAL, IO, graphics and debugging.
- A portability knowledge base, with evidence, for crates on crates.io.
- Verification infrastructure: host lane, emulator lane and device lane.
- Integration with VVF, Goya/Paella, Pollo, LMA and other elci-group
  workloads, as consumers only.

### 2.3 Out of scope (permanently)

These are not deferred items. 4rust MUST NOT do them in any phase:

- Development, distribution or bundling of exploits, jailbreaks, kernel
  payloads or firmware patches. A console that can run homebrew is a
  **precondition the operator provides**. 4rust's documentation names the
  precondition and does not explain how to meet it.
- Any feature whose purpose is running, converting, decrypting or
  redistributing commercial software: fake-PKG conversion of retail titles,
  backup loaders, DRM circumvention, or extraction of retail game data.
- Use or redistribution of Sony SDK material: headers, libraries, leaked
  documentation, keys, firmware images or system modules. See §18.
- Online services, PSN integration, or traffic that pretends to be a
  retail title.

---

## 3. Non-negotiable principles

The first five come from the originating proposal. Principles 6–10 are
the elci-group engineering principles that make the first five
enforceable. A change that breaks any of them is rejected, whatever it
gains.

1. **No mandatory instruction-set emulation.** Console code runs as
   native x86-64.
2. **No mandatory Linux installation.** T1 runs under the PS4 OS.
3. **No application-specific rewriting of portable Rust algorithms.**
   Platform differences go in Target, STD, Bridge, HAL, IO, GFX and
   Runtime. Application crates stay out of it.
4. **No mandatory Goya dependency.** No 4rust crate may depend on a
   Goya crate. Goya integration lives in Goya, or in an optional 4rust
   adapter crate behind a feature flag (§19).
5. **No unnecessary runtime overhead compared with equivalent native
   C/C++.** Benchmarks must show parity under §15. It is never assumed.
6. **Evidence before claims.** Everything AVAILABLE, PASS or "bit-exact"
   traces to an evidence record (§14).
7. **Clean-room and lawful.** The rules are in §2.3 and §18.
8. **Upstream first.** When an upstream project would accept a change
   (rust-lang/rust, rust-lang/libc, `cc`, `getrandom`, `mio`, `socket2`,
   OpenOrbis), 4rust SHOULD send it there and avoid a permanent fork.
   Every fork MUST be recorded in `FORKS.md` with its upstream status.
9. **Determinism and reproducibility.** The same inputs and pinned
   toolchain MUST give byte-identical SELF and PKG outputs, except for
   explicitly enumerated timestamp fields that are normalised (§17.4).
10. **Explicit failure.** An unsupported interface fails loudly with a
    typed error, both at audit time and at run time. It never silently
    does nothing. A stubbed `std` call that returns `Ok(())` without doing
    the work is a defect.

---

## 4. Platform model

This section is the working model of the target. Each item is a P0/P1
verification obligation until it carries a **[W]** or evidence label.

### 4.1 Hardware

| Aspect | Model | Label |
|---|---|---|
| CPU | 8 × AMD Jaguar x86-64 cores in two 4-core clusters, 1.6 GHz (2.13 GHz on Pro) | [P]; `vvf/crates/vvf-ps4/src/host.rs` encodes the clocks [W] |
| Cores available to a title | 7. One core stays with the system. Early firmware is reported to grant only 6. | `vvf-ps4` `Host::title_cores() == 7` [W]; firmware dependence [P] |
| ISA | x86-64 with SSE through SSE4.2, SSE4a, AVX (128-bit execution, so 256-bit ops are split), AES-NI, CLMUL, F16C, BMI1, MOVBE. **No AVX2, no FMA, no BMI2.** | [P]; LLVM `-C target-cpu=btver2` |
| Memory | 8 GiB GDDR5, unified between CPU and GPU. The title pool is about 5 GiB (base) and about 5.5 GiB (Pro). | [P]; `vvf-ps4` budgets against the published game pools [W] |
| GPU | AMD GCN: 18 CUs (base), 36 CUs (Pro) | [P] |
| Display ceilings | 1920×1080 (base), 3840×2160 (Pro) | `vvf-ps4::Host` [W] |
| Variants | CUH-1xxx/2xxx (base and slim), CUH-7xxx (Pro) | `vvf-ps4::Kind` [W] |

### 4.2 Operating system

| Aspect | Model | Label |
|---|---|---|
| Kernel | Orbis OS, derived from FreeBSD 9 | [P] |
| Executables | `eboot.bin` as a SELF-wrapped ELF. Homebrew uses fake-signed SELF ("fSELF"). | [P]; produced by OpenOrbis `create-fself` |
| Dynamic linking | System libraries are PRX/SPRX modules. Imports resolve by **NID**, an encoded hash of the symbol name. | [P] |
| Core libraries | `libkernel` (threads, memory, events, time, files), `libSceLibcInternal` (C library), plus service modules loaded on demand (`libSceNet`, `libSceVideoOut`, `libScePad`, `libSceAudioOut`, `libSceUserService`, `libSceSysmodule`, …) | [P] |
| Filesystem | `/app0` (read-only package mount), `/data` (writable, homebrew convention), USB under `/mnt/usb*`, per-title sandbox | [P] |
| Processes | One title process. No `fork`/`exec` for homebrew. | [P] |
| Packaging | PKG containing `eboot.bin`, `sce_sys/param.sfo`, `icon0.png` and assets. Homebrew uses non-retail title and content IDs. | [P]; OpenOrbis PkgTool |

### 4.3 Community infrastructure (evaluate before building)

The originating proposal requires evaluation before building anything
from scratch. P0 MUST produce `docs/evaluations/` with one ADR per item
below. Each ADR records: licence, maintenance state, what it provides,
what 4rust takes from it (reuse, wrap, fork, or ignore), and why.

| Infrastructure | Relevance | Local precedent |
|---|---|---|
| **OpenOrbis PS4 Toolchain** | clang cross setup, CRT, library stubs, `create-fself`, `create-gp4`, PkgTool | `/home/sal/vvfa-ps4` was built and host-tested with OpenOrbis v0.5.4 + Clang 18 [W] |
| Other open PS4 homebrew SDKs and NID databases | Symbol coverage, cross-checking NID tables | none |
| **Upstream Rust Tier 3 console targets** (`armv7-sony-vita-newlibeabihf`, `armv6k-nintendo-3ds`, `aarch64-nintendo-switch-freestanding`, `mipsel-sony-psp`) | Precedent for console `std` support through the `libc` crate and a vendor `target_os` | none |
| Existing community Rust-on-PS4 attempts | Prior art, or an upstream to join | Unknown. The P0 survey MUST look for them. |
| **shadPS4** (open-source emulator) | A possible emulator lane (§14.1). Its homebrew fidelity is unknown. | none |
| Existing remote package installers and debug loggers on the console | Deploy and log transport for `cargo 4rust deploy` and `profile` | none |

---

## 5. Architecture

### 5.1 Layer model

```text
 L6  Existing Rust application         (unmodified source, Cargo, crates.io deps)
 ─────────────────────────────────────────────────────────────────────────────
 L5  4rust Cargo / Audit / Pack        host tooling: cargo-4rust
 ─────────────────────────────────────────────────────────────────────────────
 L4  4rust STD                          real `std` for the target (patch queue)
     4rust GFX · 4rust IO               opt-in platform APIs (no std::* surface)
 ─────────────────────────────────────────────────────────────────────────────
 L3  4rust Bridge                       desktop-interface adaptation policy + shims
 ─────────────────────────────────────────────────────────────────────────────
 L2  4rust Runtime                      process entry, alloc, TLS, panic, threads
 ─────────────────────────────────────────────────────────────────────────────
 L1  4rust HAL                          typed, safe wrappers over system services
 ─────────────────────────────────────────────────────────────────────────────
 L0  4rust Sys                          raw FFI: NID-resolved imports, libc types
 ─────────────────────────────────────────────────────────────────────────────
     4rust Target                       target spec, linker, fSELF, sysroot
     ═════════════════════════════════════════════════════════════════════════
     PS4 OS (libkernel, libc, service modules)  →  Jaguar · GCN · GDDR5 · DS4
```

**Layering rule (MUST):** a crate depends only on crates in its own
layer or lower layers. Upward or sideways-across-layer dependencies fail
CI, enforced by `cargo-deny` bans and Sleak policy (§16). 4rust Debug
crosses layers as an optional dependency only, and sits behind the
`fourrust-debug` feature.

### 5.2 Components

The originating proposal's twelve components, plus `Sys`, which the
layering needs:

| Component | Crate(s) | Layer | Responsibility | First phase |
|---|---|---|---|---|
| 4rust Target | `targets/`, `fourrust-link` | — | Target spec, linker driver, fSELF wrapping, sysroot assembly | P0 |
| 4rust Sys | `fourrust-sys` | L0 | Raw `extern "C"` declarations, NID tables, C types. Generated, never hand-edited. | P0 |
| 4rust HAL | `fourrust-hal` | L1 | Safe wrappers: memory, threads, events, time, sysmodule loading, user service | P1 |
| 4rust Runtime | `fourrust-rt` | L2 | `_start`/`main` bridge, `GlobalAlloc`, TLS, panic strategy, thread affinity, process lifecycle (suspend/resume/exit) | P1 |
| 4rust Bridge | `fourrust-bridge` + `bridge/registry.toml` | L3 | The canonical mapping of desktop interfaces to PS4 behaviour (§8). Shims for `libc` symbols the console lacks. | P2 |
| 4rust STD | `std-patches/` + `libc` fork | L4 | Patch queue on pinned `rust-src` (`library/std`, `library/panic_*`) plus a `ps4` module in the `libc` crate | P2 |
| 4rust IO | `fourrust-io` | L4 | DualShock 4 (pad, touch, motion, light bar), USB storage discovery, network state, user and session | P7 (storage and network in P2) |
| 4rust GFX | `fourrust-gfx` | L4 | Video-out scanout (CPU framebuffer), then GPU command submission (research) | P7 (scanout in P5) |
| 4rust Cargo | `cargo-4rust` | L5 | `cargo 4rust …` subcommand: build orchestration, config, toolchain management | P0 (build), P3 (full) |
| 4rust Pack | `fourrust-pack` | L5 | `param.sfo`, GP4 project and PKG generation, reproducibility | P4 |
| 4rust Audit | `fourrust-audit` + `kb/` | L5 | Static portability assessment before compilation (§11) | P3 |
| 4rust Debug | `fourrust-debug`, `fourrust-trace` | cross | Remote log, crash report, panic backtrace, profiling, telemetry | P1 (log), P6 (profile) |
| 4rust Metal | `metal/` (separate workspace) | T2 | Bare-metal research environment | P10 |

### 5.3 Naming constraint

A Cargo package name **cannot start with a digit**, so `4rust-std` is
not a valid package name. Therefore:

- The product, documentation and CLI are called **4rust**.
- Packages and crates use the **`fourrust-` / `fourrust_`** prefix.
- The Cargo subcommand binary is `cargo-4rust`, which users invoke as
  `cargo 4rust`. That name is valid because it starts with `cargo`.
- The configuration file is `4rust.toml`, and the config directory is
  `$XDG_CONFIG_HOME/4rust/`.

### 5.4 Repository layout

The repository is a standalone `git init` in `/home/sal/4rust`, pushed to
`github.com/elci-group/4rust` via kaptaind. It MUST NOT live in the
home-directory repository.

```text
4rust/
├── Cargo.toml                 # host workspace (tools, kb, codegen)
├── rust-toolchain.toml        # pinned nightly (build-std) — see §6.5
├── 4rust.toml.example
├── targets/
│   └── x86_64-sony-ps4.json   # custom target spec until/unless upstreamed
├── crates/
│   ├── cargo-4rust/           # L5
│   ├── fourrust-audit/        # L5
│   ├── fourrust-pack/         # L5
│   ├── fourrust-link/         # linker driver, fSELF wrapping
│   ├── fourrust-nid/          # NID computation + table codegen (host)
│   ├── fourrust-evidence/     # evidence record schema + validator (§14)
│   └── fourrust-bench/        # benchmark harness host side (§15)
├── console/                   # separate workspace: built for the PS4 target
│   ├── fourrust-sys/          # L0
│   ├── fourrust-hal/          # L1
│   ├── fourrust-rt/           # L2
│   ├── fourrust-bridge/       # L3
│   ├── fourrust-io/           # L4
│   ├── fourrust-gfx/          # L4
│   ├── fourrust-debug/
│   └── conformance/           # on-device conformance suite (§14.2)
├── std-patches/               # quilt-style patch series vs pinned rust-src
├── forks/                     # libc, getrandom, … (submodules) + FORKS.md
├── bridge/registry.toml       # canonical interface mapping (§8)
├── kb/                        # portability knowledge base (§11.4)
├── metal/                     # T2, separate workspace, P10 only
├── evidence/                  # 4R-<PHASE>-<NNN>.json evidence records
├── deliver/                   # phase-P0.deliver.toml … phase-P10.deliver.toml
├── docs/
│   ├── DIRECTIVE.md           # this document
│   ├── adr/                   # ADR-4R-NNN
│   ├── evaluations/           # §4.3 community-infrastructure ADRs
│   └── platform/              # verified platform notes (§4 promoted to [E])
├── kaptaind.toml  lwoodz.toml  traci.toml  fract.toml  deny.toml  poka.toml
└── FORKS.md  SECURITY.md  LEGAL.md  CHANGELOG.md
```

The host workspace and the console workspace MUST stay separate. Console
crates build only with `-Zbuild-std` for the PS4 target. A host `cargo
test --workspace` must never try to build them for the host ABI by
accident, so each console crate has a `cfg(target_os = "ps4")` host
test shim. The `vvf-ps4` crate already uses this pattern: it keeps its
own workspace so the production decoder never links it [W].

---

## 6. Target and toolchain

### 6.1 The target triple (ADR-4R-001, decided in P0)

The Rust-facing name is **`x86_64-sony-ps4`**, as the proposal says. The
LLVM triple behind it is an open decision that P0 MUST settle with
evidence:

| Option | LLVM target | For | Against |
|---|---|---|---|
| A | `x86_64-pc-freebsd12-elf` (what OpenOrbis uses for C) | Same codegen and ELF conventions as the proven OpenOrbis C pipeline [P] | Not a faithful description of the PS4 environment. Rust `cfg` would say FreeBSD unless the spec overrides it. |
| B | `x86_64-scei-ps4` (upstream LLVM triple) | Matches the platform. LLVM PS4 defaults include `btver2`, PIC and the unwind tables the platform expects [P]. | Some LLVM and clang driver defaults may assume the proprietary SDK linker and runtime. Untested with OpenOrbis. |

Whichever option wins, the Rust target spec MUST set:

```jsonc
{
  "arch": "x86_64",
  "cpu": "btver2",                // never `native`, never x86-64-v3
  "os": "ps4",                    // vendor OS cfg — crates can detect it
  "vendor": "sony",
  "env": "",
  "target-family": ["unix"],      // only if P2 shows std::os::unix is honest
  "executables": true,
  "position-independent-executables": true,
  "relocation-model": "pic",
  "dynamic-linking": false,       // Rust dylibs unsupported in T1
  "has-thread-local": "<P1 evidence>",   // native ELF TLS vs emulated TLS
  "panic-strategy": "abort",      // P1; "unwind" is a later ADR
  "linker-flavor": "gnu-lld",
  "linker": "fourrust-link",      // wraps ld.lld + fSELF
  "max-atomic-width": 64,
  "features": "+sse4.2,+avx,+aes,+pclmul,+f16c,+bmi,+movbe,+popcnt,+sse4a",
  "stack-probes": { "kind": "inline" }
}
```

`target-family = ["unix"]` is the decision most likely to make or break
portability. It brings in `std::os::unix` and a large amount of crate
code gated on `cfg(unix)`. It MUST be adopted only if P2 conformance
shows the unix surface works, or fails explicitly (Principle 10). It must
never be adopted while that surface silently misbehaves. If it cannot be
adopted, the audit (§11) MUST treat `cfg(unix)` gating as a portability
hazard.

### 6.2 Upstreaming

The aim is an upstream **Tier 3** `x86_64-sony-ps4` target in
rust-lang/rust and a `ps4` module in rust-lang/libc, following the
Vita/3DS/Horizon precedent. Upstreaming MUST NOT happen until:

1. P2 conformance passes on device,
2. Lwoodz has cleared the licensing of everything the target links
   (§18.2), and
3. the target-maintainer obligations in the Rust target-tier policy can
   be met by named elci-group maintainers.

Until then, the target spec is a JSON file, and `cargo-4rust` passes it
with `--target targets/x86_64-sony-ps4.json -Zbuild-std=std,panic_abort`.

### 6.3 Linking and executable production

`fourrust-link` is the linker driver. It MUST:

1. invoke `ld.lld` with the CRT objects, the PS4 linker script and the
   import stubs for each referenced system library;
2. resolve imports by NID. NIDs are **computed from public symbol names**
   by `fourrust-nid`, a reimplementation of the public NID algorithm.
   They are never copied from SDK material (§18);
3. wrap the resulting ELF into fSELF using the OpenOrbis tool or a
   clean-room reimplementation (ADR-4R-002);
4. emit a **link manifest** (JSON) listing every imported library and
   symbol with its NID. The audit, the evidence records and Debug all use
   this manifest;
5. fail with a precise diagnostic when a symbol is unresolved. It MUST
   NOT fall back to lazy resolution that crashes at run time.

### 6.4 C and C++ dependencies

Many crates build C code through `cc` or `cmake`. `cargo-4rust` MUST:

- export `CC_x86_64_sony_ps4`, `CXX_…`, `AR_…`, `CFLAGS_…` and
  `CARGO_TARGET_X86_64_SONY_PS4_LINKER` so they point at the pinned clang
  and the 4rust sysroot;
- make C++ support (`libc++` vs none) an explicit P3 decision (ADR-4R-006).
  Until it is decided, crates that need C++ are UNSUPPORTED in audit;
- never pass `-march=native` through, whether it comes from build scripts
  or from the environment.

### 6.5 Toolchain pinning

- `rust-toolchain.toml` pins a dated nightly, because `-Zbuild-std`
  needs nightly. Moving the pin is a versioned change in its own
  kaptaind-tracked commit. It MUST re-run P1–P3 conformance and the
  `std-patches/` series MUST rebase cleanly.
- Host tools run only on x86-64 Linux (ADR-4R-012).
- `4rust doctor` checks the clang version, `ld.lld`, the OpenOrbis
  toolchain version and hash, `rust-src` and the PkgTool runtime, and
  reports each one.
- The toolchain manifest (`toolchain.lock`) records the hash of every
  external tool. Evidence records cite it (§14.3).
- Builds run under BOAR when RAM allows. `build-std` target directories
  are large and disposable, so they suit tmpfs.

---

## 7. 4rust STD

### 7.1 Strategy

To leave applications unmodified, `use std::fs::File` has to work,
which means the real `std` has to support the target. A substitute crate
named something else does not achieve this. 4rust STD is therefore:

1. a **`ps4` module in a fork of the `libc` crate**, giving types,
   constants and `extern` declarations that match the console's C library
   and `libkernel` exports;
2. a **patch series against pinned `rust-src`**, adding `target_os =
   "ps4"` arms to `library/std/src/sys/**` and reusing the unix
   implementations wherever the console behaves the same;
3. the **4rust Bridge shims** (§8) for the cases where the console lacks
   a POSIX symbol that `std` expects but has an equivalent system call.

### 7.2 Module coverage

The table gives the initial disposition. P2 evidence finalises it, and
`bridge/registry.toml` holds the result as canonical data.

| `std` area | Intended disposition | Mechanism [H] | Phase |
|---|---|---|---|
| `alloc` / `GlobalAlloc` | PASS | libc `malloc`/`posix_memalign`. A direct-memory allocator is optional (`fourrust-rt`). | P1 |
| `panic` | ADAPTED | `panic=abort` first. The panic message goes to the Debug log sink and a crash record goes to `/data`. | P1 |
| `thread` | PASS / ADAPTED | `pthread_*` exports, or `scePthread*`. Default stack size set explicitly. Affinity via `fourrust-rt`. | P2 |
| `sync` (Mutex, Condvar, RwLock, Once) | PASS | futex-less implementation over pthread primitives (the std `pthread` backends) | P2 |
| `thread_local!` | PASS | ELF TLS if P1 proves it, otherwise emulated TLS | P1 |
| `time` (`Instant`, `SystemTime`) | PASS | `clock_gettime` or `sceKernelGetProcessTime`. Monotonicity checked by a test. | P2 |
| `fs` | ADAPTED | POSIX file calls on the sandboxed paths. Path policy in §8.3. | P2 |
| `net` (TCP/UDP, DNS) | ADAPTED | `libSceNet`, or POSIX exports. Network module initialisation happens in `fourrust-rt` before `main`. | P2 |
| `env::args` | ADAPTED | Empty or launch-parameter argv, plus `4rust.toml` `[run] args` baked into the package | P2 |
| `env::var` | ADAPTED | Process environment is empty. Build-time `[run.env]` is baked in. | P2 |
| `io::stdin/stdout/stderr` | ADAPTED | stdout and stderr go to the Debug log sink (§9.5). stdin reads EOF. | P1 |
| `process::exit` / `abort` | PASS | `sceKernel` exit path | P1 |
| `process::Command` | **UNSUPPORTED** | No `exec`. Returns `io::ErrorKind::Unsupported`. | — |
| `os::unix::*` | Only if ADR-4R-003 adopts `unix` | — | P2 |
| Entropy (`getrandom`, `HashMap` seeding) | ADAPTED | A kernel entropy source identified in P2. A `getrandom` backend goes upstream. It MUST NOT fall back to a time-seeded generator. | P2 |
| `backtrace` | ADAPTED | Symbolisation happens on the host. The device emits raw frames plus the build ID. | P6 |

### 7.3 Hazards that block common crates

These SHOULD be fixed upstream with `target_os = "ps4"` support:

- `libc`: no `ps4` module.
- `getrandom`: needs an explicit backend, otherwise it fails to compile.
- `mio`, `tokio`, `socket2`: event-queue support (a kqueue-like `sceKernel*Equeue` **[P]**) for async I/O. Tracked as the **P3 async workstream**.
- `parking_lot`, `crossbeam`: usually fine once `std` and `libc` work.
- `memmap2`, `notify`, `nix`, `dirs`, `winit`, `arboard`: these depend on OS facilities the console may not have. The audit treats them case by case through the KB (§11.4).

---

## 8. 4rust Bridge

### 8.1 Purpose

Bridge is the **single source of truth** for how each desktop interface
behaves on the console. A data file, `bridge/registry.toml`, holds it.
These all consume it:

- the STD patch series (implementation),
- 4rust Audit (verdicts),
- the conformance suite (expected behaviour),
- user documentation, which is generated from it so it cannot drift.

### 8.2 Disposition classes

| Class | Meaning | Audit verdict |
|---|---|---|
| `native` | Same semantics as desktop. No adaptation. | PASS |
| `adapted` | Works with documented semantic differences, such as path remapping or an empty environment. | ADAPTED |
| `partial` | Some operations work. The others fail explicitly with `Unsupported`. | ADAPTED, with a per-call list |
| `unsupported` | Always fails explicitly | UNSUPPORTED |
| `unknown` | No evidence yet | UNKNOWN. Never shown as PASS. |

Each registry entry MUST cite the evidence record (§14.3) that justifies
its class. If an entry has no citation, CI fails.

### 8.3 Filesystem policy

| Desktop expectation | 4rust behaviour |
|---|---|
| Relative paths and the current directory | CWD is `/app0` (read-only). Writes to relative paths fail with `ReadOnlyFilesystem`. They are not silently redirected. |
| `dirs::data_dir()`, `config_dir()` and similar | `/data/4rust/<title-id>/{data,config,cache}`, created on first use |
| `std::env::temp_dir()` | `/data/4rust/<title-id>/tmp`, emptied at process start |
| Absolute host paths (`/home/...`, `C:\...`) | `NotFound`. The audit flags literal absolute paths. |
| Removable storage | Discovered through `fourrust-io::storage`, never hard-coded |

Redirection is allowed only where the desktop API itself expresses
intent, such as a "data directory" or a "temp directory". 4rust MUST NOT
silently rewrite arbitrary paths (Principle 10).

---

## 9. Runtime, HAL, IO, GFX and Debug

### 9.1 4rust Runtime (`fourrust-rt`)

- **Entry.** The CRT `_start` calls `fourrust_rt::start`, which:
  1. initialises the allocator and TLS;
  2. loads the system modules declared in `4rust.toml` `[modules]`
     (always the minimum set: kernel, libc, user service);
  3. initialises the network module if `std::net` is linked, as the link
     manifest records;
  4. installs the panic hook and the Debug log sink;
  5. calls the Rust `main`.
- **Lifecycle.** Exposes suspend, resume and exit-request events as a
  channel (`fourrust_rt::lifecycle::events()`). Applications that ignore
  them still run. On exit, `Drop` handlers run where the platform
  allows.
- **Threads.** The default worker count is `title_cores − 1` (= 6), the
  same as `vvf-ps4`'s `Budget::playback` [W]. `std::thread::available_parallelism()`
  MUST return the number of title cores, which is a measured value. It
  MUST NOT return 8.
- **Memory budget.** `fourrust_rt::budget` reports the title pool. The
  allocator MUST be able to enforce a configured cap
  (`4rust.toml [run] memory_cap`) and fail allocations with `AllocError`.
  It must not overcommit into a system-level kill.

### 9.2 4rust HAL (`fourrust-hal`)

These are safe, typed wrappers over `fourrust-sys`. HAL is the **only**
layer above L0 where `unsafe` FFI calls are allowed (§16.2). Every public
HAL function documents which system call it uses, its error mapping and
its thread-safety. HAL MUST NOT allocate behind the caller's back on hot
paths (frame submission and audio callbacks).

### 9.3 4rust IO (`fourrust-io`)

- **Controller.** A `Pad` with buttons, sticks, triggers, touchpad,
  motion sensors and light bar. An optional `gilrs`-compatible adapter
  feature lets applications already written against `gilrs` keep
  working.
- **Storage.** USB mass-storage discovery and hot-plug events.
- **Network state.** Link and IP status, so applications can wait for
  connectivity before opening sockets.
- **User.** The current user and its ID. Strictly local, with no PSN.

### 9.4 4rust GFX (`fourrust-gfx`)

| Stage | Capability | Phase | Status |
|---|---|---|---|
| G1 | Scanout: CPU-written BGRA8 framebuffers through video-out, double-buffered, with flip on vsync | P5 (needed by VVF) | [H] |
| G2 | `softbuffer`/`pixels`-style adapter, so CPU-rendered desktop apps present without code changes | P7 | [H] |
| G3 | GPU command submission over GCN with community-documented interfaces only | P7 research | [H] |
| G4 | A `wgpu` backend or HAL | P9+, conditional on G3 | [H] |

G3 and G4 are research. Shader compilation for GCN without
proprietary tools is an open problem. The directive does not promise G3
or G4. It requires evidence-backed go/no-go ADRs for both (ADR-4R-009).

### 9.5 4rust Debug (`fourrust-debug`, `fourrust-trace`)

- **Log sink.** stdout, stderr, `log` records and `tracing` events go to
  a TCP/UDP endpoint configured at build time, with a ring buffer in
  `/data` as fallback. The format is line-delimited JSON (Traci-compatible
  field names), with monotonic timestamps and thread IDs.
- **Crash records.** On a panic or fatal signal, the runtime writes the
  build ID, link-manifest hash, raw stack frames, register state where
  available, and the last N log records. Host-side `cargo 4rust
  symbolize` resolves them.
- **Profiling (P6).** A sampling profiler and scoped timers, exported to
  a format host tools can read (for example, Chrome trace JSON).
- **Telemetry.** It is opt-in and local only. It never leaves the
  operator's LAN, and no telemetry endpoint exists outside the operator's
  configuration.

---

## 10. `cargo-4rust` CLI contract

### 10.1 Commands

| Command | Purpose | Phase |
|---|---|---|
| `cargo 4rust doctor` | Verify the toolchain, sysroot and external tools. Write `toolchain.lock`. | P0 |
| `cargo 4rust build [--release] [-p …]` | Cross-build to an ELF and fSELF, plus the link manifest | P0 (hello), P3 (full) |
| `cargo 4rust audit [--format human\|json\|sarif] [--strict]` | Portability audit (§11) | P3 |
| `cargo 4rust package` | PKG via 4rust Pack (§12) | P4 |
| `cargo 4rust deploy --host <addr>` | Install the package on the operator's console (§12.3) | P4 |
| `cargo 4rust run --host <addr>` | Deploy, launch and attach the log stream | P4 |
| `cargo 4rust logs --listen <addr>` | Receive the Debug log stream | P1 |
| `cargo 4rust symbolize <crash.json>` | Symbolise a crash record | P1 |
| `cargo 4rust profile` | Capture and render a profile | P6 |
| `cargo 4rust test --host <addr>` | Run `#[test]` binaries on device through a test harness that reports over the log sink | P3 |
| `cargo 4rust bench --host <addr>` | Benchmarks plus the C/C++ parity comparison (§15) | P6 |

### 10.2 CLI behaviour rules

- Every command supports `--format json`. JSON output is versioned
  (`"schema": "4rust.<command>/1"`), and schemas live in
  `crates/cargo-4rust/schemas/`.
- Exit codes: `0` success, `1` the command found a problem (an audit
  found UNSUPPORTED items, or a deploy was refused), `2` usage error,
  `3` environment or toolchain error, `4` internal error. Other
  elci-group tools read these and MUST be able to rely on them.
- No network access happens unless the command needs it (deploy, run,
  logs, test, bench). Those commands touch only the operator-supplied
  host. No command contacts any other network host, and there is no
  update check or telemetry.
- Configuration is resolved in this order: CLI flags, then the
  `[package.metadata.4rust]` table in `Cargo.toml`, then `4rust.toml`,
  then user config, then defaults. `cargo 4rust config --explain`
  prints the resolved value of every key and where it came from.

### 10.3 `4rust.toml` (sketch)

```toml
[title]
id        = "FRST00001"          # homebrew-range ID; MUST NOT collide with retail
name      = "VVF Player"
version   = "01.00"
content_id_prefix = "IV0000"     # homebrew convention, validated by Pack

[build]
profile   = "release"
features  = ["ps4"]

[run]
args       = ["--input", "/app0/media/demo.vvf"]
memory_cap = "256MiB"
workers    = 6

[run.env]
RUST_LOG = "info"

[modules]
extra = ["videoout", "pad", "audioout"]

[debug]
log_sink = "udp://192.168.1.50:9023"

[deploy]
allow_hosts = ["192.168.1.100"]   # deploy refuses any host not listed
```

---

## 11. 4rust Audit

### 11.1 Purpose

The audit tells a developer **before compiling**, and without a console,
whether a project will port and where the friction is. It is the
component most likely to be used outside elci-group, so its correctness
matters more than its coverage.

### 11.2 Analyses

| Analysis | Input | Method |
|---|---|---|
| Dependency graph | `cargo metadata` for the PS4 target, all features resolved | Each package version is looked up in the KB (§11.4) |
| `cfg` reachability | Source of the crate and its dependencies | Finds `cfg(target_os = …)` / `cfg(unix)` / `cfg(windows)` matches that do not cover `ps4`, and `compile_error!` fall-throughs |
| `std` surface | Source via `syn`, plus (P3+) MIR or symbol data from a trial build | Every `std` path used is mapped through `bridge/registry.toml` to a disposition |
| FFI and build scripts | `build.rs`, `links =`, `cc`/`cmake`/`bindgen` use, `pkg-config` | Classifies the native dependency and checks for C++ |
| ISA assumptions | `target_feature`, `is_x86_feature_detected!`, `asm!`, `RUSTFLAGS` | Flags AVX2, FMA and BMI2 use that has no runtime dispatch |
| Literal environment | String literals that look like absolute host paths or device files | Each hit is a warning with its location |
| Process model | `process::Command`, `fork`, signals, IPC | UNSUPPORTED, with the call site |
| Windowing and GPU | `winit`, `wgpu`, `glutin`, `sdl2`, … | Mapped to GFX stage availability (§9.4) |

### 11.3 Verdict semantics

The report keeps the format sketched in the proposal and adds the
evidence behind each verdict:

```text
4rust Portability Audit — vvf-ps4 0.0.0          kb 2026.12.17 · bridge r1
────────────────────────────────────────────────────────────────────────
Rust source compatibility     PASS        no cfg gaps (3 crates scanned)
Dependency compatibility      PASS        3/3 crates: kb evidence 4R-P5-002
Memory allocation             PASS        bridge alloc=native  (4R-P1-004)
Threading                     PASS        bridge thread=native (4R-P2-007)
Filesystem interfaces         ADAPTED     fs::read on relative path → /app0
Network interfaces            N/A         not linked
Desktop windowing             N/A         not linked

Native compilation            AVAILABLE   device evidence 4R-P0-003
PKG generation                AVAILABLE   device evidence 4R-P4-001
────────────────────────────────────────────────────────────────────────
Result: PORTABLE (ADAPTED)    0 unsupported · 1 adapted · 0 unknown
```

Rules:

- A verdict can be PASS only if every contributing fact has a disposition
  of `native` with a cited device-lane evidence record.
- When the evidence is missing, the verdict is **UNKNOWN**. With
  `--strict`, UNKNOWN fails the command.
- Every finding carries its location (file:line, or crate@version) and
  a remediation hint taken from the KB.
- The SARIF output works with standard code-scanning viewers, and the
  JSON output is what Uni and Deliver consume.
- The audit is deterministic: the same lockfile, KB version and bridge
  revision produce byte-identical JSON.

### 11.4 Portability knowledge base (`kb/`)

- One record per `crate@semver-range`, containing: disposition, required
  4rust version, patches or forks needed, cited evidence, and the date
  last verified.
- Records come from the P3 and P9 corpus runs (§20), never from
  guesswork. Contributions without evidence go in a separate
  `kb/unverified/` tier, and the audit labels them that way.
- The KB is versioned data that ships with `fourrust-audit`. Updating it
  is a normal kaptaind release.
- It can optionally be mirrored into a Padagonia ontology (crate ×
  interface × disposition × evidence) for cross-project queries. That
  mirror is not a runtime dependency.

---

## 12. 4rust Pack and Deploy

### 12.1 Pack

- Generates `param.sfo`, the GP4 project and the PKG from `4rust.toml`,
  plus assets in `pkg/` (icon, background, extra files).
- Validates title and content IDs against the homebrew conventions, and
  **refuses** IDs in any range recorded as retail (Principle 7).
- Reproducible: entries sorted, timestamps normalised to
  `SOURCE_DATE_EPOCH`, and the same output hash on rebuild (§17.4).
- Records a package manifest containing the PKG hash, eboot hash, link
  manifest hash, toolchain.lock hash and git revision. Shallowgrave
  ingests this manifest (§16).
- **ADR-4R-004 (Rev 1.1):** building a homebrew PKG needs Sony debug key
  material, so 4rust never contains a PKG writer. Pack produces the
  key-free inputs (`param.sfo`, the GP4 project, icon and staged files) and
  calls a packager the operator provides, set with `[pack] packager`.
  Pack records the packager's identity and hash in the package manifest.

### 12.2 What Pack does not do

Pack produces **homebrew** packages that run only on consoles prepared
by their operator. It MUST NOT produce, accept or transform retail
packages, and it MUST NOT handle any signing or encryption keys that
belong to Sony. That includes the debug keys homebrew packagers embed:
they stay inside the operator's packager, never in 4rust's code,
repository or CI. `scripts/legal-scan.py` checks this (ADR-4R-004).

### 12.3 Deploy

- Deploy transfers and installs the package on the operator's console.
  It uses an install service the operator has already set up on that
  console (ADR-4R-005 lists the supported transports).
- **Host allow-list.** Deploy refuses any `--host` not listed in
  `[deploy] allow_hosts`, and by default refuses any address that is not
  RFC 1918, link-local or loopback. Overriding this needs
  `--i-understand-public-host`, and the override is logged.
- Console install services are usually unauthenticated. The deploy
  documentation MUST say so and recommend running them only on trusted
  LANs.
- Deploy never sends anything except the package and the install
  request.

---

## 13. Developer experience target

The five commands from the proposal are the definition of done for the
DX. One extra end-to-end check also applies: on a clean machine,
`cargo 4rust doctor`, then `build`, then `package`, then `deploy` on the
reference project MUST work by following only the README. A P4 evidence
record captures one such run.

```bash
cargo 4rust audit
cargo 4rust build --release
cargo 4rust package
cargo 4rust deploy --host 192.168.1.100
cargo 4rust profile
```

---

## 14. Verification model

### 14.1 Lanes

| Lane | What runs | What it can show | What it cannot show |
|---|---|---|---|
| **HOST** | The same crates built for `x86_64-unknown-linux-gnu`, with console crates replaced by host shims | Logic, determinism, golden outputs, Bridge policy unit tests | Anything about the console |
| **EMU** | The real fSELF/PKG under an open-source emulator such as shadPS4, if the P0 evaluation finds it usable for homebrew | Early ABI and loader smoke checks in CI without hardware | Performance, timing, memory pool limits, correctness when the emulator disagrees with the device |
| **DEVICE** | The real PKG on operator-owned consoles in a hardware-in-the-loop (HIL) rig | All acceptance claims | Nothing in particular, but firmware and model coverage is limited to what the rig contains |

- Phase acceptance (§20) **requires DEVICE evidence** unless the phase
  table says otherwise.
- When EMU and DEVICE disagree, DEVICE wins. The disagreement is
  recorded as an EMU fidelity finding and is not silently dropped.
- Every lane result identifies its lane: in evidence, logs, CI status
  names and release notes.

### 14.2 Conformance suite (`console/conformance`)

The suite runs on device. It contains one test module per entry in
`bridge/registry.toml`, which checks that the declared disposition is
true, and it emits JUnit and evidence JSON through the log sink. A
change to a registry entry with no conformance test fails CI.

### 14.3 Evidence records

Evidence records are stored in `evidence/4R-<PHASE>-<NNN>.json`. They
use the same convention as Goya's `evidence/GY-*.json` and VVF's
`docs/evidence/*.json` [W], extended as follows:

```json
{
  "schema": "4rust.evidence/1",
  "id": "4R-P2-007",
  "phase": "P2",
  "claim": "std::thread spawn/join and Mutex/Condvar behave natively",
  "lane": "DEVICE",
  "subject": { "git_rev": "…", "toolchain_lock": "sha256:…", "link_manifest": "sha256:…" },
  "environment": { "console_model": "CUH-2216A", "firmware": "x.yy", "emulator": null },
  "procedure": "cargo 4rust test -p conformance --test thread --host hil-01",
  "result": "pass",
  "measurements": { "tests": 42, "failed": 0 },
  "artifacts": ["sha256:… junit.xml", "sha256:… device.log"],
  "recorded_at": "2026-…",
  "recorded_by": "operator|agent id"
}
```

`fourrust-evidence validate` checks the schema, checks that the cited
artefacts exist with matching hashes, and checks that the lane meets the
claim's requirements. Kakashi (§16) MAY act as the independent
equivalence judge for any claim of the form "output X on DEVICE is
identical to output Y on HOST". Kakashi never fabricates equivalence.

### 14.4 Hardware-in-the-loop rig

- The minimum is one base or slim console and one Pro console, operated
  by the user on a separate LAN segment, recorded in `docs/platform/rig.md`
  with model and firmware.
- Changing a rig console's firmware is a recorded event. Evidence from
  before the change remains valid only for the firmware it names.
- Agents MAY run device-lane procedures only through `cargo 4rust`
  commands against hosts on the allow-list. They MUST NOT change the
  console's system state outside the 4rust title sandbox.

---

## 15. Performance discipline

Principle 5 makes these rules binding:

1. **Paired baselines.** Each benchmark in `fourrust-bench` has a C or
   C++ twin. Both are built with the same pinned clang, the same
   `btver2` target and the same optimisation level, and both run in the
   same session on the same console.
2. **Statistics.** At least 30 timed repetitions after warm-up. The
   report gives the median and the 95% bootstrap confidence interval,
   with the raw samples kept in the evidence artefacts.
3. **Parity gate (initial).** The Rust/C geometric-mean ratio across the
   suite must be **≤ 1.05**, and no single benchmark may exceed **1.15**
   without an ADR explaining why. The thresholds can change only by ADR.
4. **Overhead accounting.** Runtime start-up time, the binary-size
   difference compared with the C twin, and idle-thread CPU are reported
   for every release.
5. **No host extrapolation.** Host numbers are never scaled to estimate
   console performance. Until there is a DEVICE measurement, the
   statement is "not measured on console". This is the same discipline as
   `vvf-ps4`'s "Nothing here was timed on a console" [W].

---

## 16. ELCI tooling integration

4rust is a normal elci-group project. It uses the org toolchain
the same way every other project does.

| Tool | Role in 4rust | When / gate |
|---|---|---|
| **kaptaind** | Semantic versioning, the commit cluster gate, and pushes to `github.com/elci-group/4rust` | Every commit. `kaptaind.toml` MUST set `push.enabled`, `capabilities.network_push`, `push.safety.protect_branches = []` and a low `version_thresholds.patch`, otherwise pushes never happen. The user creates the GitHub repo. |
| **Scrawny / Hybreed / Emulsify** | Change decomposition and integration analysis in kaptaind's push gate | Every push. STD patch-series updates MUST be their own commits so they can be reviewed. |
| **uni** | Graded multi-tool analysis snapshot | `scripts/uni.sh` (that is, `uni --skip edwardian --fail-under 80 .`, scoped by ADR-4R-012) before any phase is declared complete. The report goes in `evidence/4R-<PHASE>-uni.json`. |
| **deliver** | Deterministic phase acceptance | `deliver/phase-PN.deliver.toml` lists the required files, regexes, command gates (`cargo test`, `clippy -D warnings`, `fourrust-evidence validate`) and git cleanliness. A phase is complete only when its spec passes. |
| **poka** | Manages `AGENTS.md` and policy files | `poka apply` after policy changes. Local overrides go in `poka.toml`. |
| **Lwoodz** | Licence state | Owns `LICENSE*`, `lwoodz.toml` and third-party notices. It MUST review every linked external component (OpenOrbis CRT and stubs, `libc` fork, PkgTool) before P0 closes and again before any release (§18.2). |
| **Traci** | Failure-path observability | Every error path in host tools and the HAL can be reconstructed from logs. `traci.toml` is enforced in uni. |
| **Fract** | File-size and monolith prevention | Default thresholds. Generated NID tables are exempt through `fract.toml`. |
| **Sleak** | Architecture concentration | Enforces the layer DAG in §5.1. Reports when Bridge or Runtime start taking on too much responsibility. |
| **Kakashi** | Equivalence judgement | HOST↔DEVICE bit-exactness claims (P5 VVF, P9 corpus) |
| **Shallowgrave** | Archive of executable history | Every released `cargo-4rust` binary and every reference PKG, with its package manifest (§12.1), as a multi-platform release entry |
| **BOAR** | RAM-aware Cargo | Default wrapper for `build-std` builds on development machines |
| **Doubledoor** | Concurrency between agents | Used when more than one agent works the repo, especially on `std-patches/` and the `libc` fork, which contend |
| **Lastdown** | Continuations | Long phases (P2, P3, P9) MUST leave a committed continuation object when a session's budget runs out, per `~/.agents/skills/lastdown/SKILL.md` |
| **Kami** | Potentiality modelling | Optional. Used after P9 to model 4rust's credible trajectory beyond the roadmap. |
| **Brandi** | Naming and brand coherence | Checks that user-facing text uses "PlayStation"/"PS4" only nominatively, with no Sony marks or logos and no implied affiliation (§18.3) |
| **Padagonia** | Ontology store | Optional KB mirror (§11.4) |

Agents working on 4rust MUST follow phase-gated execution: build and test
one phase, report it, and wait before starting the next. The user
confirms each phase transition.

---

## 17. Engineering standards

### 17.1 Language and lint baseline

- Edition 2021. Moving to 2024 happens in one ADR across both
  workspaces.
- **Host platform: x86-64 Linux only** (ADR-4R-012). Host tools fail to
  build anywhere else, and `cargo 4rust doctor` reports the host.
- Host workspace: stable Rust (MSRV recorded in `Cargo.toml`). Console
  workspace: the pinned nightly (§6.5).
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test`, `cargo deny check` and `cargo audit` pass on every push.
  CI enforces this, and so does the kaptaind test gate.
- Library crates use typed errors (`thiserror`) with no stringly-typed
  errors. Only binaries use `anyhow`.

### 17.2 `unsafe` policy

| Crates | Policy |
|---|---|
| `fourrust-sys` | `unsafe` is allowed. It contains declarations only, with no logic. |
| `fourrust-hal`, `fourrust-rt`, `fourrust-bridge`, `fourrust-gfx` (scanout/GPU) | Allowed **only** in modules named `ffi` or `raw`. Each block has a `// SAFETY:` comment giving the invariant. `clippy::undocumented_unsafe_blocks = "deny"`. |
| Everything else (host tools, audit, pack, kb, io adapters, bench) | `#![forbid(unsafe_code)]` |

The STD patch series follows the upstream `library/std` conventions.

### 17.3 Testing

- Host-lane unit and property tests cover all host tools, Bridge policy
  logic, NID computation (checked against public known-answer vectors),
  SFO and PKG generation (golden files), and audit verdicts (fixture
  workspaces with known answers).
- The device-lane conformance suite is described in §14.2.
- Golden-file changes need a separate commit that explains the change.

### 17.4 Reproducibility

- `SOURCE_DATE_EPOCH` is honoured. `--remap-path-prefix` removes home
  paths from binaries.
- CI rebuilds the reference packages twice and compares hashes. A
  mismatch is a release blocker.

### 17.5 Documentation

The README, CLI reference and Bridge disposition tables are generated
from code and registry data wherever possible, so they can't drift (an
AGENTS.md policy). Every behaviour change updates the docs in the same
commit, and the deliver specs check this with `require_regex` against
the affected docs.

---

## 18. Legal, licensing and IP

### 18.1 Clean-room rule

- The 4rust repository, its CI and its contributors' working trees MUST
  NOT contain Sony SDK headers, libraries, samples, documentation, keys,
  firmware or system module binaries. CI scans for known SDK file names
  and key-shaped blobs, and a hit fails the build.
- System interfaces are described from **public, independently produced
  sources**: community documentation, open-source toolchains, and
  observed behaviour of the operator's own console. `LEGAL.md` records
  where each interface description came from.
- Contributors sign off (DCO) that their contribution follows this rule.

### 18.2 Licensing

- The intended 4rust licence is `MIT OR Apache-2.0`, in line with the
  Rust ecosystem. That is ADR-4R-007, which Lwoodz owns.
- **Linked-component review is a P0 blocker.** OpenOrbis toolchain
  components, CRT objects, library stubs and the PKG tool each carry
  their own licences. Before 4rust adopts any of them, Lwoodz MUST
  record whether the component is linked into user binaries, what its
  licence requires of 4rust and of 4rust users, and whether a
  clean-room replacement is needed. Users' homebrew binaries MUST NOT
  inherit copyleft obligations unless the user opts in and it is
  documented.
- Forked upstream crates keep their upstream licences. FORKS.md records
  them.

### 18.3 Trademarks and affiliation

- "PlayStation", "PS4" and "DualShock" are Sony trademarks. 4rust uses
  them only nominatively, to state compatibility. It uses no logos and
  no trade dress.
- Every README, release and generated package metadata states: *"4rust
  is an independent project. It is not affiliated with, endorsed by or
  sponsored by Sony Interactive Entertainment."*
- The proposed target name `x86_64-sony-ps4` follows Rust's existing
  vendor-field convention for console targets. If upstreaming (§6.2)
  makes the vendor field a problem, ADR-4R-001 revisits it.

### 18.4 Operator responsibility

Modifying a console to run homebrew may void warranties and may be
restricted in some jurisdictions. 4rust documentation states this
plainly, does not tell operators how to do it, and treats the prepared
console as the operator's own decision (§2.3).

---

## 19. Relationship to elci-group projects

```text
   VVF        GVI        Goya / LMA
     │          │            │
     │          │     ┌──────┴──────┐
     │          │   Paella        Pollo
     │          │  (Gscene        (Gscene
     │          │   compiler)      interpreter)
     └──────────┴─────┬──────┴──────┘
                      │  consumers (optional, one-directional)
                ┌─────▼─────┐
                │   4rust   │  native compilation + portability infrastructure
                └─────┬─────┘
                      │
          PS4 native execution environment
```

**Direction rule (MUST):** dependencies point **into** 4rust and never
out of it. 4rust does not know what Gscene, VVF or Goya are. The
responsibilities in the proposal still hold: **Paella compiles Gscene
applications, Pollo interprets them, and 4rust supplies native Rust
infrastructure to either one**, with no overlap.

| Project | State observed 2026-12-17 | 4rust interaction |
|---|---|---|
| **VVF** | `vvf/crates/vvf-ps4` [W] is a PS4-shaped decoder. It uses the canonical integer decoder, packs BGRA8 scanouts, enforces Base/Pro display ceilings, has 7 title cores, and has `Budget::playback` = 256 MiB / 6 workers / 2 scanouts. It has `#![forbid(unsafe_code)]`, its own workspace, links no SDK, and "nothing here was timed on a console". | The **P5 flagship workload**. `vvf-ps4` is the reference subject. |
| **VVFA** | `/home/sal/vvfa-ps4` [W] is an audio recording prototype in C, built with OpenOrbis v0.5.4 + Clang 18, host-tested, and not validated on console | Toolchain precedent for P0. Gives the C-twin pattern for §15. |
| **Goya / Paella** | `/home/sal/goya`, `/home/sal/goya-paella` [W]. Goya is native desktop (Linux/Wayland first). The `goya-paella` checkout contains the Gscene compiler work. | **P8.** A `ps4` platform backend in Goya, built on `fourrust-gfx` G1/G2 and `fourrust-io`, owned by the Goya repo |
| **Pollo** | Not present in the workspace on 2026-12-17 [W] | **P8.** The interpreter runs as an ordinary 4rust application. Pollo's own entry criteria get defined when it exists. |
| **LMA (LMA27)** | `/home/sal/LMA27` [W]. A football-management prototype written in Gscene and hosted on Goya/Wayland, using Padagonia | **P8 candidate** end-to-end workload: Gscene, interpreted, on PS4, with no changes to the scenes |
| **GVI** | Not present in the workspace on 2026-12-17 [W] | Treated as an external consumer. Defined at P8 entry. |

### 19.1 VVF acceptance criterion (binding)

This restates the proposal's criterion in testable form:

> `vvf-ps4` and its dependencies (`vvf-core`, `vvf-container`,
> `vvf-decoder` with default features off) build for `x86_64-sony-ps4`
> **with zero diffs to any file under `vvf/crates/vvf-core`,
> `vvf-container` or `vvf-decoder`**. Their decoded frames on DEVICE are
> **bit-identical** to the canonical decoder's frames on HOST for the
> VVF conformance corpus, as judged by `vvf-verify` and confirmed by
> Kakashi. All platform-specific code is in `vvf-ps4`'s host/scanout
> boundary or in 4rust crates.

---

## 20. Development roadmap

Every phase follows the same lifecycle:

1. **Entry check.** The previous phase's deliver spec passes, the uni
   score is 80 or more, and the user has confirmed the transition.
2. **Build.**
3. **Evidence.** The phase's evidence records are produced in the lanes
   required.
4. **Exit.** `deliver/phase-PN.deliver.toml` passes, the uni snapshot is
   stored, kaptaind versions and pushes, and Shallowgrave archives the
   release.
5. **Report and stop.**

| Phase | Deliverable | Acceptance criterion (all on DEVICE unless noted) | Key evidence | Main risks |
|---|---|---|---|---|
| **P0** | Toolchain feasibility | A Rust `#![no_std]` + `#![no_main]` "hello" (written to the Debug sink, then a clean exit) built with `cargo 4rust build`, packaged by hand, and running on both rig consoles. The §4.3 evaluation ADRs are done. ADR-4R-001 (triple) and ADR-4R-002 (fSELF) are decided. Lwoodz has finished the linked-component review. `cargo 4rust doctor` works. | `4R-P0-*` | Triple choice, toolchain licences, TLS model |
| **P1** | Core runtime | `alloc` (Vec, String, BTreeMap), `panic=abort` with the message in the log and a crash record on disk, a 64-bit integer and float arithmetic suite matching HOST bit for bit, and `thread_local!`. `fourrust-rt` entry and lifecycle. `cargo 4rust logs` and `symbolize`. | `4R-P1-*` (incl. HOST↔DEVICE arithmetic equivalence) | TLS, allocator alignment, CRT init order |
| **P2** | Standard library | A real `std` through build-std and the patch series. Conformance passes for fs, thread, sync, time, net (TCP and UDP loopback plus LAN), env, stdio and entropy. `bridge/registry.toml` r1 covers all of them with citations. ADR-4R-003 (`unix` family) decided. | `4R-P2-*` | Missing POSIX symbols, network init, entropy source |
| **P3** | Cargo integration | `cargo 4rust build`/`test`/`audit` is complete. A **seed corpus of 50 popular pure-Rust crates** (serde, regex, rand, rayon, crossbeam, flate2-rust, image-core decoders, …) builds, and each crate's own test suite passes on DEVICE through `cargo 4rust test`. KB v1 is generated from the results. The async workstream reaches at least `mio` with a documented `tokio` status. ADR-4R-006 (C++) decided. | `4R-P3-*`, KB v1 | C deps, `cfg` gaps, test harness over the log sink |
| **P4** | Packaging | `cargo 4rust package` gives an installable, **reproducible** PKG (same hash twice). Deploy with the allow-list works. The clean-machine README run of §13 is recorded. ADR-4R-004 (PKG backend) and ADR-4R-005 (deploy transport) decided. | `4R-P4-*` | PKG tool runtime, title-ID validation |
| **P5** | VVF integration | The §19.1 criterion is met. GFX G1 scanout shows decoded frames. Playback memory and worker budgets are enforced by `fourrust-rt` and stay consistent with `vvf-ps4::Budget`. | `4R-P5-*`, Kakashi equivalence report | Scanout stride and alignment, frame pacing |
| **P6** | Hardware acceleration | The `fourrust-bench` suite with C twins (§15). The parity gate passes. SIMD: autovectorisation under `btver2` is measured, and runtime dispatch is verified to choose the SSE4.2/AVX1 paths and never AVX2. GPU compute feasibility gets a written go/no-go (ADR-4R-009). `cargo 4rust profile`. | `4R-P6-*` | Jaguar split 256-bit AVX, GPU interface opacity |
| **P7** | Graphics and input | GFX G2 adapter. IO pad, touch and motion. One CPU-rendered desktop Rust GUI app (chosen at P7 entry) runs **with only `Cargo.toml` feature changes**. G3 research report. | `4R-P7-*` | Windowing expectations, input mapping |
| **P8** | Goya integration | Goya's PS4 backend (in the Goya repo) runs a Gscene app compiled by Paella, and the same app interpreted by Pollo if Pollo exists by then. The LMA27 candidate workload is assessed. No 4rust crate depends on Goya (verified by a `cargo tree` gate). | `4R-P8-*` | Cross-repo coordination, Pollo availability |
| **P9** | General portability | A **representative corpus of 200 or more desktop Rust applications and libraries**, stratified by the proposal's categories, gets audited, built and run. The measured portability rate per category replaces the §0.3 priors. Audit precision and recall are measured against actual outcomes, with a target of 95% or more of audit PASS verdicts building and running. | `4R-P9-*`, KB v2, public portability report | Corpus selection bias, async/tokio coverage |
| **P10** | Bare-metal research | **This phase needs its own directive (ELCI-4RUST-METAL-001), a legal and ethics review, and explicit user approval before any work begins.** The research question is whether a 4rust Metal environment (no PS4 OS services) can be entered using only documented, lawful boot paths that need no exploit development by elci-group (§2.3). If the only paths need new exploits, the phase closes as **no-go**, and that counts as a valid outcome. | Research report | Legality, hardware documentation |

### 20.1 Phase sizing note

P2 and P3 are the most uncertain phases. They are where most work on
console Rust has historically stalled. Each SHOULD be split into
sub-milestones (for example P2a alloc, thread and sync; P2b fs and time;
P2c net and entropy), each with its own deliver spec, so progress can be
seen and a Lastdown continuation always has a clean place to resume.

---

## 21. Risk register

| ID | Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|---|
| R1 | OpenOrbis component licences force copyleft onto user binaries | Medium | High | P0 Lwoodz review. Clean-room replacements for the CRT, stubs and PKG (ADR-4R-002/004). |
| R2 | TLS model or CRT init order is incompatible with Rust's expectations | Medium | High | P1 spike with both native and emulated TLS. Choose with evidence. |
| R3 | Network or entropy interfaces are absent or behave unlike POSIX | Medium | Medium | Bridge shims. `partial` disposition with explicit errors. |
| R4 | Nightly churn breaks the `std-patches/` series | High | Medium | Pinned nightly, scheduled rebase windows, upstream Tier 3 to end the churn |
| R5 | The emulator lane is unusable for homebrew | Medium | Low | DEVICE lane is authoritative anyway. EMU is optional. |
| R6 | GPU programming without proprietary tooling proves infeasible | High | Medium | GFX limited to G1/G2. The ADR-4R-009 no-go is accepted as an outcome. |
| R7 | Firmware variation changes core counts, memory pools or symbol availability | Medium | Medium | Firmware recorded in every evidence record. The rig matrix is declared. Runtime queries values and does not hard-code them where possible. |
| R8 | Legal or reputational exposure from homebrew association | Medium | High | §2.3 and §18 enforced in CI and review. Brandi check. No exploit or piracy features. |
| R9 | The audit gives false PASS verdicts, which damages trust | Medium | High | PASS needs DEVICE evidence. UNKNOWN by default. P9 measures precision. |
| R10 | Device-lane access is a bottleneck (only operator-owned hardware) | High | Medium | HOST lane for most development. Device runs batched through `cargo 4rust test`. Lastdown continuations. |

---

## 22. Decision backlog (ADRs)

| ADR | Decision | Due |
|---|---|---|
| ADR-4R-001 | LLVM triple behind `x86_64-sony-ps4`, and the Rust vendor name | P0 |
| ADR-4R-002 | fSELF production: OpenOrbis tool or clean-room Rust | P0 |
| ADR-4R-003 | `target-family = unix`: adopt or not | P2 |
| ADR-4R-004 | PKG backend | P4 |
| ADR-4R-005 | Supported deploy transports | P4 |
| ADR-4R-006 | C++ standard library support | P3 |
| ADR-4R-007 | 4rust licence (`MIT OR Apache-2.0` proposed) | P0 |
| ADR-4R-008 | Panic strategy beyond `abort` (unwinding) | P3 |
| ADR-4R-009 | GPU (G3/G4) go/no-go | P6 / P7 |
| ADR-4R-010 | Async runtime support level (`mio`/`tokio`) | P3 |
| ADR-4R-011 | Upstreaming the Tier 3 target and the `libc` module | After P3 |

---

## 23. Glossary

| Term | Meaning |
|---|---|
| **fSELF** | A fake-signed SELF executable that homebrew-enabled consoles accept |
| **NID** | Name identifier: the encoded hash of a symbol name that PS4 dynamic linking uses |
| **PRX / SPRX** | PS4 dynamic library modules |
| **PKG** | The PS4 installable package format |
| **param.sfo** | Title metadata (ID, name, version, attributes) inside a PKG |
| **Title pool** | The memory the system makes available to an application |
| **build-std** | Cargo's unstable feature for compiling `core`/`alloc`/`std` from source for a custom target |
| **Disposition** | The Bridge classification of an interface: native, adapted, partial, unsupported or unknown |
| **Lane** | A verification environment: HOST, EMU or DEVICE |
| **Evidence record** | A `4rust.evidence/1` JSON document that backs a claim |

---

## 24. Definition of success

4rust succeeds when someone outside elci-group can take a Rust project
they did not write for the console and run `cargo 4rust audit`. The
audit must then tell them correctly, with evidence, whether it will work.
If it says yes, `cargo 4rust build`, `package` and `deploy` must put the
project on their console with the performance of equivalent native C,
and without them changing one line of the project's algorithms.
