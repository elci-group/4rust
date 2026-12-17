# EVAL-02: ps4-homebrew-dev SDK

- **Version:** v0.13 (2026-12-14). `ps4-homebrew-sdk.zip`, 4,446,607
  bytes, sha256
  `69ddb16cbba3805e0b7649c5f2105cdf8c0e54e896803721e2be9f9f161e2414`.
  The download was verified. Releases v0.11–v0.13 came out within four
  days, so the project is very active.
- **Licence:** GPL-3.0-or-later.
- **Provides:** clang wrappers (needs LLVM 20 or later), its own CRT and
  libc glue linked against the console's **real** `libSceLibcInternal` and
  `libkernel` (not musl), link scripts, and Python tools:
  `orbis-elf2self`, `orbis-mksfo`, `orbis-mkgp4`, `orbis-mkpkg`,
  `orbis-deploy`.
- `orbis-mkpkg` embeds Sony debug key constants (`RIF_DEBUG_KEY`,
  `KEYSTONE_HMAC_KEY`) to build fake PKGs. This finding drove
  ADR-4R-004.

## Decision

- Use it as the **design reference for P2**: a `std` that imports the
  console's own libc keeps third-party libc code out of user binaries
  (ADR-4R-007).
- It is a candidate **operator-provided packager** under ADR-4R-004.
  Running it inside agent automation was refused by policy during P0,
  so it needs operator approval.
- Nothing from it is linked or copied into 4rust.
