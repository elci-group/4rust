# EVAL-05: shadPS4 (emulator lane candidate)

- **Repository:** github.com/shadps4-emu/shadPS4 (GPL-2.0, last push
  2026-12-16, active).
- **Homebrew history:** v0.0.3 ("salad") ran OpenOrbis samples (hello
  world, graphics, pngdec, sound). Issue #227 (2024) shows the OpenOrbis
  samples crashing on Linux at that time.
- Its `AGENTS.md` asks contributors to share hardware tests "in the form
  of OpenOrbis homebrew". 4rust's conformance probes could serve that
  purpose.
- Its upstream PKG support has been reduced, while forks restore it.
  The EMU lane would load the ELF or eboot directly.

## Decision

It is a candidate for the EMU lane (directive §14.1), but it was **not
run in P0** because it isn't installed here. P1 should try the P0 probe
under shadPS4 and record whether it works, as an EMU-lane fidelity
note. The EMU lane never replaces DEVICE evidence.
