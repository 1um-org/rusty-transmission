# C49 BUG-50b rest: fixer note (SHIM-B10, SHIM-B9, D-1612)

## What changed
- shim/strings.rs (SHIM-B10): `bformat!`/`bwrite!`/`bprint!`/`beprint!` wrap every explicit argument (positional and `name = expr`) in an adapter chosen by autoref specialisation (`__besc`): a `BEscaped` type (B, `&T`, `tr_strbuf<u8, N>`, `tr_interned_string`, test `tr_error`) passes through; a primitive number is passed by value (ASCII text; keeps `{:w$}`/`{:.*}` width and precision args `usize`); anything else has its Display/Debug output `bescape`d. When no char >= U+10FF00 is present the value is formatted directly, so output for ordinary arguments is byte-identical. Hex/octal/exp forms are forwarded. Call sites unchanged. Inline-captured `{x}` and the format literal itself are not escaped (no call site has plane-16 text there).
- shim/fmt.rs (SHIM-B9): `trait FmtArg: Display { is_num(), escaped() }`, impls for all ints/floats (num), str, String, char, bool, B, tr_strbuf, `&T`; `fmt_runtime(fmt, &[(&str, &dyn FmtArg)])`; default alignment by kind (numbers right, others left) instead of `text.parse::<f64>()`; argument text is escaped (SHIM-B10 for fmt_runtime). shim/mod.rs re-exports `FmtArg`. interned_string.rs: `BEscaped` + `FmtArg`. tests/test_fixtures.rs: `BEscaped` for tr_error.
- 30 call-site files: all 175 `as &dyn ...Display` casts removed (in peer_io, ip_cache, announcer_udp, session, variant only the fmt_runtime call lines).
- D-1612 writers: utils CLIs already exit through `output_exit_code` (C10). New: `tr_getopt` `--help` exits with `output_exit_code(0)`; daemon `main` exits with `output_exit_code(code)`; daemon `printMessage` records a short `fwrite` via new `shim::strings::note_output_failure()`. log.rs, tr_assert.rs, announcer_http.rs: comment that write errors are ignored on purpose (recorded for `output_exit_code`).

## Behaviour changes needing DEV rows
- `--help` of every CLI using tr_getopt (daemon, create, edit, show, remote) to a failing stdout: exit 1 instead of 0. Upstream: `fmt::print` throws, uncaught (terminate, non-zero) -> matches upstream more closely; DEV row for the exit code (1 vs abort).
- transmission-daemon: any failed stdout/stderr write (e.g. `-d > /dev/full`) or failed log-stream fwrite turns exit 0 into 1. Upstream: fmt::print throws (non-zero). `-V` (upstream `fprintf`, error ignored) now also exits 1 when stderr fails: stricter than upstream, DEV row.
- fmt_runtime: a string arg that looks numeric ("nan", "12") is left-aligned under a width spec (upstream fmt behaviour; latent, no production spec uses a width).
- bformat!/fmt_runtime: text args holding U+10FF00..U+10FFFF keep their UTF-8 bytes (were decoded to one raw byte).

## Upstream bugs
None: all three are port bugs (SHIM-B9, SHIM-B10 shim; D-1612 port follow-up).

## Tests (GR: before = unfixed code, runtime FAILED; after = ok)
- shim::strings::bformat_tests::b10_plane16_text_is_kept (before FAILED, after ok)
- shim::strings::bformat_tests::b10_plain_arguments_unchanged (no-regression guard: ok before and after)
- shim::fmt::tests::b9_default_alignment_by_kind (before FAILED, after ok)
- shim::fmt::tests::b10_runtime_plane16_text_is_kept (before FAILED, after ok)
- crates/daemon/tests/bug50b_writers.rs: dump_settings_to_full_device_fails, help_to_full_device_fails (before FAILED, after ok)
- crates/utils/tests/bug50b_writers.rs: help_to_full_device_fails (edit/show/create/remote; before FAILED, after ok)
- Logs: ci-logs/gr-C49-BUG50b-before.log, ci-logs/gr-C49-BUG50b-after.log; ci-logs/C49-BUG50b-checks.log (clippy -D warnings clean, libtransmission --lib 1084 passed / 0 failed, utils and daemon tests ok); ci-logs/C49-BUG50b-fmt-lc.log (fmt check ok, line-check 34 files OK). `cargo build --workspace --all-targets`: no errors, no warnings.

## Unsafe counts
scripts/count-unsafe.sh output identical to port 0e62c82c (TOTAL unsafe=3504 SAFETY=3568, MISSING 0); per module unchanged (daemon.rs fwrite block kept its SAFETY note; shim files gained no unsafe).
