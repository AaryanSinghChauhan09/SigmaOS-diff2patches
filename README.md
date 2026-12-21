# SigmaOS-diff2patches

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

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
