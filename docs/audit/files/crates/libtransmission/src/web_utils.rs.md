# crates/libtransmission/src/web_utils.rs
lines: 1087 | unsafe: 9

## BUG?
- crates/libtransmission/src/web_utils.rs:720 — `host = &host[top..]` applies an offset computed in the lower-cased copy `lower` (line 717) to the original `host`, preserving upstream UB-web_utils-001; it is only safe because `urlCharsAreValid` (793) admits ASCII alone, so lowercasing keeps the length, and a length-changing input would panic or mis-slice.
- crates/libtransmission/src/web_utils.rs:755 — `host.len() - 1` underflows and panics when `host` is exactly `[` (empty after the prefix strip at 753); unreachable from `tr_urlParse` because a `]` is required at 836-844.

## UNSAFE
- crates/libtransmission/src/web_utils.rs:78 — removable-with-refactor (store `&'a [u8]` fields in `tr_url_parsed_t` instead of raw `*const [u8]`, so `view()` and its deref disappear) — the raw pointers exist only because the struct is `Copy` and unlifetimed; the change reaches the `announce_parsed` field at announcer.rs:1062.
- crates/libtransmission/src/web_utils.rs:135,173,185,188 — removable-with-refactor (make `OutputIt::put` safe, or give `tr_urlPercentEncode` a safe writer type) — the only unsafety is the `OutputIt::put` contract (shim/iter.rs:14-19) that the `unsafe fn` signatures and the `shim::copy` call at 173 forward.
- crates/libtransmission/src/web_utils.rs:259 — removable-with-refactor (take `&[u8]` or `&CStr` instead of `*const c_char`; the `cstr_to_sv` deref is the only unsafe op) — `tr_addressIsIP` has no callers.
- crates/libtransmission/src/web_utils.rs:614,621,638,654 — FFI-required (libpsl `psl_builtin`, `psl_registrable_domain`, `psl_str_to_utf8lower`, `psl_free_string`); the `PslLower` wrapper at 632-656 already confines them.

## RUSTIFY
- crates/libtransmission/src/web_utils.rs:85,99,774,783,785 — raw `*const [u8]` fields and `as *const [u8]` casts everywhere; a lifetime-carrying struct makes `view()` and all casts unnecessary.
- crates/libtransmission/src/web_utils.rs:138,148 — `IsUnreserved`/`IsReserved` are CamelCase closures with explicit `return`; `ch.is_ascii_alphanumeric() || matches!(ch, b'-' | b'_' | b'.' | b'~')` is the idiomatic form.
- crates/libtransmission/src/web_utils.rs:173 — each escaped byte allocates a `bformat!` string and copies it into `out`; writing `%` and the two hex digits directly is simpler.
- crates/libtransmission/src/web_utils.rs:265 — `tr_webGetResponseStr` returns `*const c_char`, forcing `CStr::from_ptr` unsafe calls in callers (announcer_http.rs:1400, show.rs:712); returning `&'static CStr` removes them.
- crates/libtransmission/src/web_utils.rs:551-560 — manual `for` loop with `if` in `getPortForScheme`; `KnownSchemes.iter().find(|(s, _)| *s == scheme).map(|&(_, p)| p)` is the idiomatic form.
- crates/libtransmission/src/web_utils.rs:594 — `Schemes.iter().position(...).unwrap_or(len) != len` is `Schemes.contains(&scheme)`.
- crates/libtransmission/src/web_utils.rs:732,821,837,864,923,936,1044 — `usize::MAX` used as the npos sentinel from `shim::sv_find*` (checked at 734, 825, 827, 840, 1049 etc.); `Option<usize>` removes the sentinel checks.
- crates/libtransmission/src/web_utils.rs:880,897 — `is_none()` check followed by `unwrap()`; `let Some(port) = ... else { return None; };` is the idiomatic form.
- crates/libtransmission/src/web_utils.rs:964 — `parsed.is_some() && tr_isValidTrackerScheme(view(parsed.as_ref().unwrap().scheme))` followed by returning `parsed` is `parsed.filter(|p| tr_isValidTrackerScheme(view(p.scheme)))`.
- crates/libtransmission/src/web_utils.rs:984 — `parsed.is_some() && Schemes.iter().position(...)...` is `parsed.is_some_and(|p| Schemes.contains(&view(p.scheme)))`.
- crates/libtransmission/src/web_utils.rs:1016-1026 — `while` loop with `tr_strv_sep` is a `split(|&b| b == b'&')` with `split_once(b'=')`; keep the empty-query guard because `split` yields one empty token for `""`.
- crates/libtransmission/src/web_utils.rs:1042-1056 — `loop` with `find('%')` and `remove_prefix` is a `split(|&b| b == b'%')` iteration over the pieces.
- crates/libtransmission/src/web_utils.rs:1061-1065 — the 3-byte `hexstr` (its NUL is never read) plus `from_utf8(...).unwrap()` and `from_str_radix` can be two `to_digit(16)` calls.

## DRY / YAGNI / KISS
- crates/libtransmission/src/web_utils.rs:259 — `tr_addressIsIP` has no caller anywhere in crates/ (production or test), so it is dead code.
- crates/libtransmission/src/web_utils.rs:970 — TEST-ONLY: `tr_urlIsValidTracker` has one caller, tests/web_utils_test.rs:535.
- crates/libtransmission/src/web_utils.rs:268-526 — about 60 match arms each repeat `return c"...".as_ptr();` inside a braced block; one `match` expression of `c"..."` literals is enough.
- crates/libtransmission/src/web_utils.rs:591-594,979-984 — the http/https/udp list is duplicated between `tr_isValidTrackerScheme` and `tr_urlIsValid`; one shared slice would do.
- crates/libtransmission/src/web_utils.rs:621 — calls `psl_builtin()` directly instead of the `psl_builtin_ctx()` wrapper at 612 that the same module uses at 686.
- crates/libtransmission/src/web_utils.rs:734 — `min(dot_pos, host.len())` is redundant because `dot_pos` indexes `host`.
- crates/libtransmission/src/web_utils.rs:846,848 — `wrapping_add(1)` is unnecessary because `pos` was checked against `usize::MAX` at 840 and is in range.
- crates/libtransmission/src/web_utils.rs:1015 — `(count as isize + 1) as usize` is just `count + 1`.
- crates/libtransmission/src/web_utils.rs:1057 — `r#in[0] == b'%'` is always true because the slice was advanced to the `%` at 1056.
- crates/libtransmission/src/web_utils.rs:1067 — `hex as u8` is a redundant cast; `hex` is already `u8`.

## COMPLEXITY
- crates/libtransmission/src/web_utils.rs:265 — `tr_webGetResponseStr`, about 62 match arms (flat, branch count about 62).
- crates/libtransmission/src/web_utils.rs:767 — `tr_urlParse`, about 22 branches, nesting up to 4 (authority block, then the bracketed-host branch).
- crates/libtransmission/src/web_utils.rs:663 — `getSiteName`, about 8 branches, nesting 3 through nested `if let` / `else` blocks.

## REWRITE?
no — the module is a faithful line-by-line port; the fixes are local apart from the raw-slice `tr_url_parsed_t` change, which touches announcer.rs and the tests but needs no rewrite.
