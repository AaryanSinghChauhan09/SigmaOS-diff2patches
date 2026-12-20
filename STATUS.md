# STATUS — SigmaOS-diff2patches

- **State:** Implemented, verified.
- **Verification:** 12/12 differential cases byte-identical vs devscripts
  `diff2patches` (incl. DEB_PATCHES env/relative/canonicalization, corrupt
  gzip, missing control, all-debian diffs); `cargo test` green; clippy
  `-D warnings` clean; `cargo fmt` clean.
- **Provides:** `diff2patches`, `sigmaos-diff2patches` (see COMPONENT.toml).
- **Depends on:** system `zcat`, `lsdiff`, `filterdiff` (patchutils),
  optional `/usr/bin/dh_testdir`.
- **Agent rules:** see AGENTS.md.
