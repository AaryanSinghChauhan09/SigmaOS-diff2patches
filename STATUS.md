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

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** none
- **Test evidence:** cargo test
- Declared next milestone: none
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
