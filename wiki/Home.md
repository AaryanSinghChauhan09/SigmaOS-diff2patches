# SigmaOS-diff2patches

diff2patches-compatible .diff.gz patch extractor (devscripts)

**Status:** Implemented · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `diff2patches`, `sigmaos-diff2patches`
- **Depends on:** none declared
- **Test evidence:** `cargo test`
- **Next milestone:** none

## Overview

`diff2patches`-compatible extractor for Debian `.diff.gz` source-package
patches, implemented in Rust as a SigmaOS component.

## Behavior

Byte-identical to the reference implementation:

- `--help` / `--version` recognized only as the first argument
- Requires `lsdiff` (patchutils) in `PATH`; missing → diagnostic, exit 1
- Missing/unspecified `.diff.gz` → `Couldn't find ... aborting!`, exit 1
- Requires `debian/control` (or a passing `/usr/bin/dh_testdir`)
- `DEB_PATCHES` env var: valid directory → `readlink -f` canonicalized;
  otherwise falls back to `debian/patches` (if a directory) or `debian/`
- Extracts each non-`debian/` file via `zcat | lsdiff --strip 1 |
  grep -v ^debian/`, then `zcat | filterdiff -i FILE -p1` into
  `$DEB_PATCHES/<path with />___>.patch`
- `for file in $FILES` IFS word-splitting quirks preserved
- All-debian diffs → `<name> doesn't contain any patch outside debian/`,
  exit 0; `set -e` aborts on `filterdiff` pipeline failure

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## License

GPL-3.0-or-later

## What's next

- Declared next milestone: none
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-diff2patches)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
