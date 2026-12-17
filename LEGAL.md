# Legal and provenance record (directive §18)

4rust is an independent project. It is not affiliated with, endorsed by
or sponsored by Sony Interactive Entertainment. "PlayStation", "PS4" and
"DualShock" are trademarks of Sony Interactive Entertainment and are used
here only to say what 4rust is compatible with.

## What this repository never contains

- Sony SDK headers, libraries, samples, documentation, keys, firmware or
  system modules (`*.sprx`/`*.prx`).
- PKG signing or encryption keys, including the publicly circulated
  debug keys that homebrew packagers embed (ADR-4R-004).
- Exploit, jailbreak or payload code, or anything aimed at commercial
  software (directive §2.3).

`scripts/legal-scan.py` enforces the first two in `scripts/check.sh`. It
stores only SHA-256 digests of the known key constants, never the
constants themselves.

## Where interface knowledge came from

The interface facts 4rust relies on are listed below with their sources.
Facts about an interface (layouts, constants, symbol names, algorithms)
are not code, and no third-party code was copied into 4rust.

| Fact | Used in | Source |
|---|---|---|
| NID algorithm and suffix; NID-table format; 6 known-answer vectors | `crates/fourrust-nid` | OpenOrbis docs, `OELF Specification/PS4 ELF Specification - Dynlib Data.md` |
| Process-parameter block layout (`ORBI` magic, entry count, SDK version, three entries) | `console/fourrust-rt` | OpenOrbis docs, `PS4 ELF Specification.md`, plus a byte dump of the section in OpenOrbis `crt1.o` |
| `_start` receives the loader's argument block in `rdi` | `console/fourrust-rt` | Disassembly of OpenOrbis `crt1.o` |
| 16 KiB segment alignment, interpreter path at the start of text, `.data.sce_process_param` section name | `link/orbis.ld` | OELF specification. Behaviour of `create-fself`. |
| `create-fself` needs `PT_GNU_RELRO`, and puts the process param first in the RW data | `targets/x86_64-sony-ps4.json`, `fourrust-rt` | The tool crashing, plus reading `OELFGenProgramHeaders.go` to find out why (GPL-3.0; read, not copied) |
| `libkernel` symbol names and signatures used by P0 | `console/fourrust-sys` | OpenOrbis stub library symbol names and public headers |
| SFO key names and types | `scripts/p0-package.sh` | OpenOrbis sample Makefile |

**Clean-room status.** This is *not* a strict clean-room process: the
same agent read GPL-3.0 OpenOrbis material (its documentation, one Go
source file for crash diagnosis, and a CRT disassembly) and then wrote
4rust's code. Directive §18.1 allows interface descriptions taken from
open-source toolchains. If the project later needs a strict separation
between the people who read sources and the people who write code, the
items in this table are the ones to re-derive.

## Third-party tools run, not shipped

See `docs/adr/ADR-4R-007-licence.md` for the linked-component review.
OpenOrbis tools and LibOrbisPkg are fetched by the operator into a
per-machine cache outside the repository (`~/.cache/4rust/deps`), pinned by hash, and run as separate programs.
