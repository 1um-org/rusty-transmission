# RS-14 skipped items (B67-SH)

| item | module | reason |
|---|---|---|
| `shim::gtest` behind `#[cfg(test)]` | shim/mod.rs | DONE (listed here only for the check): no use in crates/, tools/, benches; `cargo check --workspace --all-targets` ok. lib.rs already gates the re-export. |
| one generic lock guard, wait helper, `Owner` struct, `PState` enum | conc.rs | not done: concurrency primitives with no behaviour-pinning golden test possible in the time box; risk over value |
| closure accessors `with/with_mut`, `let`-`else` in `WeakPtr::lock`, `Slot` dedup, `use_count`, `with_deleter` | ptr.rs | not done: touches the SharedPtr funnel that UNS-04/BUG units own |
| internal `Result` for fast_float / slice / utf8, hot-spot splits (`from_chars_f64`, `from_chars_int_into`, `validate_next`, `parse_number`, `prettify`, `digit_gen`) | fast_float.rs, slice.rs, utf8.rs, rapidjson.rs | not done: golden tables for from_chars_f64, from_chars_int and rapidjson parse/write are added and pinned (b67_sh_golden.rs) so a later split can be checked; the split itself is deferred |
| `ParseError{code,offset}`, `ParseFlags` enum, `from_le_bytes`, writer prefix/End* dedup, one writer trait, depth cap into Reader, `let _ = is_string` | rapidjson.rs | not done: same reason; the writer trait is rewrite A08 / variant_json.rs |
| IN6 predicates via `Ipv6Addr`, `_PATH_MOUNTED: &CStr` | sys.rs | not done: public API types used by net code (held files) |
| `SV_NPOS -> Option<usize>`; `HasCStr for Vec<u8>`; `SvNeedle` repeats; four `find_*_of` | strings.rs | NPOS: about 40 call sites in 15 files incl. tr_lpd.rs (track C), utils crate and test assertions; changing them would alter test assertions. Others: no gain (one-liners already) |
| `time.rs` count/count_i64 duplicates, `as i64` helper | time.rs | not done: public duration API |
| `/dev/urandom` File kept open | random.rs | not done: changes fd lifetime and failure timing |
| `From<u64>` / `fill(0)` | wide.rs | not done: RW-17 rewrote wide (declared rewritten) |
| `slice.rs` lower/upper bound merge | slice.rs | DONE |
| `tr_macros.rs` cfg consts, usize length constants | tr_macros.rs | 1:1 module (`//|` lines), D-7102 |
| `tr_popcnt` namespace struct to fn | tr_popcount.rs | 1:1 module, D-7102 |
| `tr_getopt` cursor, `process::exit`, duplicate consume blocks, `maxWidth`, tr_getopt split | tr_getopt.rs | 1:1 module, daemon.rs (track C) uses `tr_optind`; D-7102 |
| `tr_assert` one definition per macro | tr_assert.rs | 1:1 module, D-7102 |
| `transmission.rs` enum macro, `Default` merges, unused imports, `tr_file_view` default, `tr_eta` Option | transmission.rs | 1:1 module (1650 `//|` lines); every change moves code under `//|` lines or ripples to held files |
| `fmt_runtime` split | fmt.rs | not done: it is a single match; the spec parsing (the complex part) was extracted instead (`take_digits`, `parse_spec`) |
| `fmt.rs:8-65` OutputIt/format_to_n/BytePtr, `shim/iter.rs` | fmt.rs, iter.rs | UNS-03 |
| gtest.rs ULP/macro dedup | gtest.rs | not done: test harness, macro bodies need per-site line numbers |
| `tr_strbuf.rs`, lib.rs header | | RW-01 / RS-01 |
| `process::exit` in library | tr_getopt.rs | see tr_getopt; caller daemon.rs held by track C |
