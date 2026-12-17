# EVAL-06: Console install, deploy and log services

These are known from public sources only. Nothing was run, because P0
has no rig access:

- install services set up by the operator (package installers that take
  an HTTP request, and FTP servers such as the one OrbisFox's
  `deploy-console.py` targets on port 2121);
- kernel log readers (klog), which can show `sceKernelDebugOutText`
  output;
- ps4-homebrew-dev `orbis-deploy`.

## Decision

Deferred to ADR-4R-005 (P4). The P0 probe deliberately needs no deploy
tooling from 4rust: the operator installs the PKG with their own
installer, then checks `/data/4rust/p0-hello.txt` (for example over
their FTP server) and the klog lines (4R-P0-004 procedure).
