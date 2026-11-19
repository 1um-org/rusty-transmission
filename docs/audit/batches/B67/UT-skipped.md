# RS-13 skipped items (B67-UT)

| item | module | reason |
|---|---|---|
| `tr_compare_3way -> Ordering` (26 callers) | utils.rs + announcer, announcer_common, net, peer_mgr, peer_mgr_wishlist | forced caller lines in net.rs (C61 RW-31a in flight, inflight-C) and five 1:1 modules; held by track C |
| `tr_file_read` / `tr_file_save -> Result`, `tr_file_move`/`tr_file_save` flatten | utils.rs | callers in session.rs, torrent.rs, rpcimpl.rs, daemon.rs (held files) and 15 test files whose assertions would change |
| `usize::MAX` sentinels to `Option`, `tr_strv_sep` out-params | utils.rs | public signatures, callers in held and 1:1 files |
| f32 `tr_num_parse__Float` impl | utils.rs | `pub` trait impl, public-API dead code (DC-03) |
| `tr_getRatio` sentinels, `strip_prefix` (1177-1186), `error.as_mut().unwrap()` binding, tr_file_move single rename, dead stores, identity `__!` macro | utils.rs | `__!` used crate-wide (~hundreds of sites in 1:1 modules); the others sit under `//|` lines of tr_file_move/ratio and are hot-spot splits (D-7102) |
| `tr_strlower`/`tr_strupper` merge, `tr_net_init_mgr` singleton | utils.rs | public fns; curl init is a rewrite (UNS-21/RW) |
| log level enum, `iter().find`, single struct literal, `String` time str, errno RAII guard, per-level macro arm, `LogKeys` match, `tr_logAddMessage` limiter split, dead `Fmt`/`HasTmGmtoff` | log.rs | code interleaved with `//|` lines of hot spots (D-7102); level type is public API used in held files |
| `error.rs` `with_code`/`set(impl Into)` instead of `__2`/`__3` | error.rs | public names used in many 1:1 callers incl. held files |
| `digest(parts)` instead of variadic emulation, sha1/sha256 twins, `Iterator` for salt shaker, `map`/`filter().collect()`, import dedup | crypto_utils.rs | R4 / UNS-21 / UNS-25 crypto rewrite (out of scope); only `#[repr(C)]` and `Copy` dropped (no copy site existed) |
| `crypto_utils_openssl.rs` twins, `Once` | crypto_utils_openssl.rs | R4 (UNS-25) |
| `Compare` + `equal_range` to `partition_point` | clients.rs | table is not partitioned for that compare (deviation clients.017, BUG-45); would change results |
| `base62str` match, `strint` span from slice, shared formatter helpers, `decodeShad0wClient` / `%XX` fallback extraction | clients.rs | `base62str` table is shorter than a match; the formatters and hot spots sit under `//|` lines (D-7102) |
| `BitOrAssign<&Self>` / `BitAndAssign<&Self>` | bitfield.rs | `operator_*` names called by held/test code; test lines in A63-BF hunks |
| `set_span` single pass, accumulator to `sum()`, `intersects`/`|=`/`&=` shared byte-op helper | bitfield.rs | the set and clear branches and the unrolled loop are mirrored line by line by `//|` lines (D-7102); `set_from_bool_slice` area (810-860) is A63-BF changed hunk |
| `split(\|&b\| b == b':')` and `Option<Vec<u8>>` returns of all platform fns, `tr_getWebClientDir` split, unused `session` param | platform.rs | `//|` interleaved `while tr_strv_sep` loop (D-7102); public signatures used from session.rs (held) |
| `observe` `#[must_use]`, lru_cache, observable, subprocess_posix | observable.rs, lru_cache.rs, subprocess_posix.rs | rewrites R1-R3 (other units) |
| `#[repr(C)]` on observable.rs, crypto_utils.rs:123,209 | observable.rs, crypto_utils.rs | not listed as Rust-only after checking: observable types are in rewrite R3; 123/209 are the sha1/sha256 digest wrapper types read through the crypto backend |
| history `fold` / merge impl blocks | history.rs | `fold` would move code across `//|` lines; `while` loop turned into `for` instead |
| test loops to `for`, `operator_bit*_assign` to `\|=`, `getline -> Option`, tables, helpers | tests/bitfield_test.rs, crypto_test, clients_test, utils_test, subprocess_test, platform_test | bitfield_test held (A63-BF hunks); the others are `//|`-interleaved test tables (D-7102); only `use libc;` and `#[repr(C)]` in tests/clients_test.rs, tests/platform_test.rs |
| `bin/subprocess-test.rs` allows | crates/libtransmission | needs warnings triage on a bin included as test program; no behaviour risk but not in time |
