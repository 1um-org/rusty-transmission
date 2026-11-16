# crates/tr-libpsl-sys/build.rs
lines: 87 | unsafe: 0

## BUG?
- crates/tr-libpsl-sys/build.rs:11-12 — hard-coded `VERSION` "0.21.1" and `VERSION_NUMBER` "0x001501" do not match the vendored upstream/third-party/libpsl/version.txt (0.21.5), so the generated libpsl.h version macros report the wrong version.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- crates/tr-libpsl-sys/build.rs:57 — `PACKAGE_VERSION` repeats the "0.21.1" literal instead of reusing `VERSION`.
- crates/tr-libpsl-sys/build.rs:71 — `-DPSL_STATIC=1` repeats the `PSL_STATIC` define at line 59.
- crates/tr-libpsl-sys/build.rs:78 — TEST-ONLY: `psl_is_public_suffix` is allowlisted as "smoke test only" (comment at line 77) and is called only from crates/tr-libpsl-sys/tests/link.rs.

## COMPLEXITY
- none

## REWRITE?
no — a faithful generated-header build; only the version constants need syncing with version.txt.
