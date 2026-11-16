# crates/libtransmission/src/utils.rs lines 972-1948
lines: 977 | unsafe: 20

## BUG?
- crates/libtransmission/src/utils.rs:1282 — `(decimal_places + 1) as usize` wraps for negative `decimal_places` and is unchecked past the 128-byte buffer, so `pt.add` can leave `buf`; callers pass only 1 or 2 (1298, 1307), so latent.
- crates/libtransmission/src/utils.rs:1267 — `format_to_n` caps output at 127 bytes, so for |x| of about 1e127 or more the digits are truncated with no `.` and the parsed magnitude is wrong; same as upstream, and `tr_strpercent` never reaches it.
- crates/libtransmission/src/utils.rs:1229 — on the first malformed fragment the loop stops and returns earlier values silently (`"1-3,x"` yields `[1,2,3]`), contradicting the doc comment at 1213 that promises nullptr; upstream returns the same partial values.
- crates/libtransmission/src/utils.rs:1217 — no cap on range size, so `"1-2147483647"` allocates about 8 GiB of `i32`; upstream identical.
- crates/libtransmission/src/utils.rs:1891 — the f32 path parses as f64 then casts with `x as f32`, which double-rounds; latent because only f64 is instantiated in this range (1288).
- crates/libtransmission/src/utils.rs:1694 — the `static OnceLock` is never dropped, so `Drop` at 1661-1667 (`curl_global_cleanup`) never runs at exit; the C++ `static std::unique_ptr` at upstream utils.cc did run its destructor. Low severity divergence.

## UNSAFE
- crates/libtransmission/src/utils.rs:981 — removable-trivially — `&sv[..first_null]` replaces `slice_from_raw_parts`; the bound is already checked at 978.
- crates/libtransmission/src/utils.rs:1278,1282 — removable-trivially — `strchr` and the NUL write into the local `[u8; 128]` become `iter().position()` and index assignment.
- crates/libtransmission/src/utils.rs:1267,1272 — removable-with-refactor (`format!("{:.15}")` into a `String` truncated to 127 bytes) — raw out-pointer from `format_to_n` and manual NUL write.
- crates/libtransmission/src/utils.rs:1288 — removable-with-refactor (`CStr::from_bytes_until_nul`) — `cstr_to_sv` on the local buffer.
- crates/libtransmission/src/utils.rs:1562,1599,1603 — removable-with-refactor (`std::env::var_os` / `std::env::var`) — raw `getenv` returning `*const c_char`; the key parameter type changes from `*const c_char` to `&str`.
- crates/libtransmission/src/utils.rs:1496,1499,1502,1537,1540 (1540 has two blocks) — removable-trivially — union type-punning plus libc `htonl`/`ntohl` are `to_be()` / `from_be()` on `u64`.
- crates/libtransmission/src/utils.rs:1637,1641,1665 — FFI-required — libcurl `curl_global_init` / `curl_global_cleanup`; removable only by switching to a curl binding crate (removable-with-refactor).
- crates/libtransmission/src/utils.rs:1828,1898 — removable-trivially — dead `begin_ch.add(len)` pointer arithmetic; `begin_ch`/`end_ch` are never used (the parse uses `str` directly).

## RUSTIFY
- crates/libtransmission/src/utils.rs:977 — `sv_find` returns a `usize::MAX` sentinel; use `iter().position()` returning `Option`.
- crates/libtransmission/src/utils.rs:985-993 — allocates `out`, reserves, then extends from the `utf8_replace_invalid` result; return that result directly.
- crates/libtransmission/src/utils.rs:1234-1243 — manual `while` loop with break-before-increment overflow workaround; `values.extend(range.low..=range.high)` handles `i32::MAX` natively.
- crates/libtransmission/src/utils.rs:1248 — `sort_unstable_by(|a, b| a.cmp(b))` is `sort_unstable()`.
- crates/libtransmission/src/utils.rs:1177-1186 — `starts_with` plus `remove_prefix` pair is `str.strip_prefix(b"-")`.
- crates/libtransmission/src/utils.rs:1373,1382,1397,1428,1439 — `error.as_mut().unwrap()` repeated five times on an `Option<&mut tr_error>` that is always `Some` after 1362; bind the reference once.
- crates/libtransmission/src/utils.rs:1551-1566 — `getenv(key).is_null()` is `std::env::var_os(key).is_some()`.
- crates/libtransmission/src/utils.rs:1568-1612 — the 256-byte `tr_strbuf` copy and `getenv` dance is `std::env::var(key).unwrap_or(default)`.
- crates/libtransmission/src/utils.rs:1738 — `rposition(...).unwrap_or(usize::MAX)` sentinel; use `if let Some(pos)`.
- crates/libtransmission/src/utils.rs:1728-1732 — `Compare` closure used once; inline as `partition_point(|e| e.suffix < suffix_lc.as_slice())`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/utils.rs:1297-1315 — three `fmt_locale_float` branches differ only in precision and truncation; one `match` on precision suffices.
- crates/libtransmission/src/utils.rs:1403-1432 — `tr_sys_path_rename` is called twice (1409 without error, 1422 with error); a single call passing `error` only when `!allow_copy` removes the duplication.
- crates/libtransmission/src/utils.rs:1469-1545 — `tr_htonll` and `tr_ntohll` duplicate the same union definition and byte-swap body; both reduce to `to_be()` / `from_be()`.
- crates/libtransmission/src/utils.rs:1269 — `len` is assigned from `__r.size` and never used.
- crates/libtransmission/src/utils.rs:1823,1835 — `val` is initialised to 0 then overwritten by `result.value`; the initial value is dead.
- crates/libtransmission/src/utils.rs:1900,1904 — `T::default()` is overwritten at 1904; dead initialisation.
- crates/libtransmission/src/utils.rs:1884-1892 — `tr_num_parse__Float` f32 impl is unused in this range (only f64 at 1288); YAGNI.
- crates/libtransmission/src/utils.rs:1622-1697 — the `tr_net_init_mgr` singleton (`OnceLock<Box<_>>` of a zero-sized struct, `let mut this = Self` at 1632) duplicates the `Once` already guarding `tr_lib_init` (1705-1717); a plain `curl_global_init` call inside that `Once` suffices.
- crates/libtransmission/src/utils.rs:1678 — `let _ = set(...)` guard is redundant because `create()` runs only inside `call_once` (1712).

## COMPLEXITY
- crates/libtransmission/src/utils.rs:1346 — `tr_file_move`, about 10 branches, nesting depth 3.
- crates/libtransmission/src/utils.rs:1217 — `tr_num_parse_range`, about 5 branches (`while` with `&&`, inner `while`, `break`), nesting depth 3.
- crates/libtransmission/src/utils.rs:1725 — `tr_get_mime_type_for_filename`, about 4 branches, nesting depth 3.
- crates/libtransmission/src/utils.rs:1152 — `parseNumberSection`, about 4 branches.
- crates/libtransmission/src/utils.rs:1261 — `tr_truncd`, about 3 branches including a ternary.

## REWRITE?
yes — the htonll/ntohll union code, the env helpers, the parse-range loop and the dead pointer arithmetic collapse to std calls (`to_be`, `RangeInclusive`, `env::var`, `CStr`), removing most of the 20 unsafe blocks; the parsing core needs only cleanup.
