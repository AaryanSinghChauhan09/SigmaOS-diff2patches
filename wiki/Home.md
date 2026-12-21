# SigmaOS-diff2patches

`SigmaOS-diff2patches` is a faithful Rust port of the `diff2patches`
bash script from the Debian `devscripts` package: it extracts
individual patches from a `.diff.gz` quilt patch archive.

## What it does

`diff2patches [options] FILE.diff.gz` splits a compressed patch
archive into per-patch files under `debian/patches/` (or `$DEB_PATCHES`
when set).

Supported surface:

- **Archive scan** — delegates to `zcat`, `lsdiff`, and `filterdiff`
  exactly like the reference script.
- **Patch extraction** — `--strip` level and `-i` include-pattern
  filtering passed through to `filterdiff`.
- **Output layout** — extracts into `debian/patches/` when it is a
  directory, else `debian/`; `$DEB_PATCHES` overrides the target.
- **CLI** — `--help`, `--version` banners match devscripts 2.23.7.
- **Diagnostics** — byte-identical stdout/stderr and exit codes,
  including the `debian/control must exist` precondition error.

## Build & test

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## See Also

- [SigmaOS-dep3changelog](https://github.com/AaryanSinghChauhan09/SigmaOS-dep3changelog) —
  sibling devscripts DEP3 header tool
- [SigmaOS-dpkg-genbuilddeps](https://github.com/AaryanSinghChauhan09/SigmaOS-dpkg-genbuilddeps) —
  sibling devscripts build-deps wrapper
- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet
  connector and registry
