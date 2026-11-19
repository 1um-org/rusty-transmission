# RS-13 skipped items (B67-UT)

Round 1 fix: rows 1, 7 (dead `Fmt`, dead `HasTmGmtoff` else branch), 9 (a)(b), 12 (`strint`), 20, the dead stores, the clients_test comment and the test `while` loops moved to Done (see UT-fixer-note.md). What stays:

| item | module | reason |
|---|---|---|
| `compare()` fns of tr_address, tr_socket_address, Wishlist candidate, ChokeData, tr_peer_info, announce response and tier compare returning `Ordering` instead of `i32` | net.rs, peer_mgr.rs, peer_mgr_wishlist.rs, announcer.rs, announcer_common.rs | public/`pub` signatures used by `operator_lt` helpers and by test assertion lines (`compare(..) < 0`, `EXPECT_EQ` on -1/0/1); `tr_compare_3way` itself now returns `Ordering` and the callers convert with `as i32` / `.reverse()` |
| `tr_file_read` / `tr_file_save -> Result`, `tr_file_move`/`tr_file_save` flatten | utils.rs | callers in held session.rs, torrent.rs, rpcimpl.rs, daemon.rs and test assertion lines; an internal Result fn would move the `//|`-interleaved log blocks (D-7102) |
| `usize::MAX` sentinels to `Option`, `tr_strv_sep` out-params | utils.rs | callers in held daemon.rs and rpc_server.rs, in `while tr_strv_sep` loops interleaved with `//|` lines, and in utils_test assertion lines |
| f32 `tr_num_parse__Float` impl | utils.rs | `pub` trait impl, public-API dead code (DC-03) |
| `tr_getRatio` sentinels (review: low, wire values), `strip_prefix` (`starts_with` and `remove_prefix` sit under separate `//|` lines), `error.as_mut().unwrap()` binding, `tr_file_move` single rename (hot spot, D-7102), identity `__!` macro | utils.rs | `__!` is used crate-wide (hundreds of sites in 1:1 modules); the others sit under separate `//|` lines or are D-7102 hot-spot splits |
| `tr_strpercent` one `match` on the precision | utils.rs | the branches sit under separate `//|` lines (D-7102) |
| `tr_strlower`/`tr_strupper` merge | utils.rs | nothing left to merge: both are the std `make_ascii_*` calls since UNS-15 |
| `tr_net_init_mgr` curl `call_once` | utils.rs | the curl init belongs to a web/curl unit, not core-utils |
| log level enum, `iter().find`, single struct literal, `String` time str, errno RAII guard, per-level macro arm, `LogKeys` match, `tr_logAddMessage` limiter split | log.rs | level type is public API used in held files; the rest is interleaved with `//|` lines of hot spots (D-7102); the per-level macros are already one-line forwarders. The `HasTmGmtoff` const itself stays (it has its own `//|` line) |
| `error.rs` `with_code`/`set(impl Into)` instead of `__2`/`__3` | error.rs | public names used in many 1:1 callers incl. held files |
| `digest(parts)` instead of variadic emulation | crypto_utils.rs | call shapes sit inside crypto_test/handshake_test assertion lines and in held torrent.rs and session_modes.rs |
| sha1/sha256 twins (digest, to_string, from_string, `Hex` table) | crypto_utils.rs | bodies mirror upstream line by line under separate `//|` lines and already share `tr_binary_to_hex` (D-7102) |
| `filter().collect()` of the base64 sextets (crypto_utils.rs:851) | crypto_utils.rs | already an iterator chain; the loop around it is mirrored by the `//|` lines of `tr_base64_decode`; nothing else in the file is a manual `map`/`collect` |
| `base64AllocSize * 8` over-allocation | crypto_utils.rs | safe (review: not a bug); goes with U8 (the base64 rewrite unit) |
| `crypto_utils_openssl.rs` twins, `Once` | crypto_utils_openssl.rs | superseded: UNS-25 already added the generic `Digester` helpers and the `openssl::init` Once |
| `tr_rand_buffer_crypto` zero-length guard (crypto_utils_openssl.rs:373) | crypto_utils_openssl.rs | not redundant: the raw-pointer fn must return true for a null buffer with length 0 (tests/uns25_openssl_oracle.rs:116-127) and `from_raw_parts_mut(null, 0)` is UB; the slice form has no guard |
| `Compare` + `equal_range` to `partition_point` | clients.rs | changes results (deviation clients.017, BUG-45) |
| `base62str` match | clients.rs | the table is kept by design (shorter than a match) |
| shared formatter helpers, `decodeShad0wClient` / `%XX` fallback extraction | clients.rs | sit under separate `//|` lines (D-7102) |
| `BitOrAssign<&Self>` / `BitAndAssign<&Self>` | bitfield.rs | `operator_*` names are called by held and test code; an added impl is not a forced line |
| `set_span` single pass, accumulator to `sum()`, shared byte-op helper | bitfield.rs | the set/clear branches and the unrolled loop are mirrored line by line by `//|` lines (D-7102); `set_from_bool_slice` area is an A63-BF hunk |
| `split(\|&b\| b == b':')` and `Option<Vec<u8>>` returns of all platform fns, `tr_getWebClientDir` split, unused `session` param | platform.rs | `//|`-interleaved `while tr_strv_sep` loop (D-7102); public signatures used from held session.rs |
| `observe` `#[must_use]` | observable.rs | already present (observable.rs:185, BUG-46) |
| unused `tag` binding and bool-to-usize assert | observable.rs | owned by BUG-46 (observable rewrite) |
| lru_cache dead store and the literals that duplicate `InvalidSeq` | lru_cache.rs | owned by UNS-13b (lru_cache rewrite) |
| subprocess_posix | subprocess_posix.rs | owned by the subprocess bug unit (A12-B15) |
| `#[repr(C)]` on observable.rs, crypto_utils.rs:123/209 | observable.rs, crypto_utils.rs | stale: none of these attributes exist any more (grep is empty). Rust-only `#[repr(C)]` left in history.rs:109, tr_arc4.rs:170, utils.rs `number_range` are not on the review list |
| history `fold` / merge impl blocks | history.rs | `fold` would cross `//|` lines; the `while` loop was turned into `for` |
| tests/bitfield_test.rs loops | tests/bitfield_test.rs | held (A63-BF hunks) |
| `operator_bit*_assign` to `\|=` | tests/bitfield_test.rs | needs the held `BitOrAssign` impl (see bitfield row) |
| `getline -> Option`, tables, shared helpers | tests/subprocess_test.rs, utils_test, clients_test, platform_test | getline: call shapes inside assertion lines; tables and helpers: `//|`-interleaved test tables (D-7102) |
| utils_test duplicate assertion (:102,104) and dead reassignment (:216,223) | tests/utils_test.rs | removing an assertion is not allowed (test rule); the dead reassignment sits between assertion lines of the same test |
