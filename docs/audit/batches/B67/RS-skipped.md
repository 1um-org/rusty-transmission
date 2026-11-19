# B67 skipped items by unit (RS-13, RS-14, RS-16), rows copied verbatim from the three unit files (D-691).

| unit | item | module | reason |
|---|---|---|---|
| RS-13 | `compare()` fns of tr_address, tr_socket_address, Wishlist candidate, ChokeData, tr_peer_info, announce response and tier compare returning `Ordering` instead of `i32` | net.rs, peer_mgr.rs, peer_mgr_wishlist.rs, announcer.rs, announcer_common.rs | public/`pub` signatures used by `operator_lt` helpers and by test assertion lines (`compare(..) < 0`, `EXPECT_EQ` on -1/0/1); `tr_compare_3way` itself now returns `Ordering` and the callers convert with `as i32` / `.reverse()` |
| RS-13 | `tr_file_read` / `tr_file_save -> Result`, `tr_file_move`/`tr_file_save` flatten | utils.rs | callers in held session.rs, torrent.rs, rpcimpl.rs, daemon.rs and test assertion lines; an internal Result fn would move the `//|`-interleaved log blocks (D-7102) |
| RS-13 | `usize::MAX` sentinels to `Option`, `tr_strv_sep` out-params | utils.rs | callers in held daemon.rs and rpc_server.rs, in `while tr_strv_sep` loops interleaved with `//|` lines, and in utils_test assertion lines |
| RS-13 | f32 `tr_num_parse__Float` impl | utils.rs | `pub` trait impl, public-API dead code (DC-03) |
| RS-13 | `tr_getRatio` sentinels (review: low, wire values), `strip_prefix` (`starts_with` and `remove_prefix` sit under separate `//|` lines), `error.as_mut().unwrap()` binding, `tr_file_move` single rename (hot spot, D-7102), identity `__!` macro | utils.rs | `__!` is used crate-wide (hundreds of sites in 1:1 modules); the others sit under separate `//|` lines or are D-7102 hot-spot splits |
| RS-13 | `tr_strpercent` one `match` on the precision | utils.rs | the branches sit under separate `//|` lines (D-7102) |
| RS-13 | `tr_strlower`/`tr_strupper` merge | utils.rs | nothing left to merge: both are the std `make_ascii_*` calls since UNS-15 |
| RS-13 | `tr_net_init_mgr` curl `call_once` | utils.rs | the curl init belongs to a web/curl unit, not core-utils |
| RS-13 | log level enum, `iter().find`, single struct literal, `String` time str, errno RAII guard, per-level macro arm, `LogKeys` match, `tr_logAddMessage` limiter split | log.rs | level type is public API used in held files; the rest is interleaved with `//|` lines of hot spots (D-7102); the per-level macros are already one-line forwarders. The `HasTmGmtoff` const itself stays (it has its own `//|` line) |
| RS-13 | `error.rs` `with_code`/`set(impl Into)` instead of `__2`/`__3` | error.rs | public names used in many 1:1 callers incl. held files |
| RS-13 | `digest(parts)` instead of variadic emulation | crypto_utils.rs | call shapes sit inside crypto_test/handshake_test assertion lines and in held torrent.rs and session_modes.rs |
| RS-13 | sha1/sha256 twins (digest, to_string, from_string, `Hex` table) | crypto_utils.rs | bodies mirror upstream line by line under separate `//|` lines and already share `tr_binary_to_hex` (D-7102) |
| RS-13 | `filter().collect()` of the base64 sextets (crypto_utils.rs:851) | crypto_utils.rs | already an iterator chain; the loop around it is mirrored by the `//|` lines of `tr_base64_decode`; nothing else in the file is a manual `map`/`collect` |
| RS-13 | `base64AllocSize * 8` over-allocation | crypto_utils.rs | safe (review: not a bug); goes with U8 (the base64 rewrite unit) |
| RS-13 | `crypto_utils_openssl.rs` twins, `Once` | crypto_utils_openssl.rs | superseded: UNS-25 already added the generic `Digester` helpers and the `openssl::init` Once |
| RS-13 | `tr_rand_buffer_crypto` zero-length guard (crypto_utils_openssl.rs:373) | crypto_utils_openssl.rs | not redundant: the raw-pointer fn must return true for a null buffer with length 0 (tests/uns25_openssl_oracle.rs:116-127) and `from_raw_parts_mut(null, 0)` is UB; the slice form has no guard |
| RS-13 | `Compare` + `equal_range` to `partition_point` | clients.rs | changes results (deviation clients.017, BUG-45) |
| RS-13 | `base62str` match | clients.rs | the table is kept by design (shorter than a match) |
| RS-13 | shared formatter helpers, `decodeShad0wClient` / `%XX` fallback extraction | clients.rs | sit under separate `//|` lines (D-7102) |
| RS-13 | `BitOrAssign<&Self>` / `BitAndAssign<&Self>` | bitfield.rs | `operator_*` names are called by held and test code; an added impl is not a forced line |
| RS-13 | `set_span` single pass, accumulator to `sum()`, shared byte-op helper | bitfield.rs | the set/clear branches and the unrolled loop are mirrored line by line by `//|` lines (D-7102); `set_from_bool_slice` area is an A63-BF hunk |
| RS-13 | `split(\|&b\| b == b':')` and `Option<Vec<u8>>` returns of all platform fns, `tr_getWebClientDir` split, unused `session` param | platform.rs | `//|`-interleaved `while tr_strv_sep` loop (D-7102); public signatures used from held session.rs |
| RS-13 | `observe` `#[must_use]` | observable.rs | already present (observable.rs:185, BUG-46) |
| RS-13 | unused `tag` binding and bool-to-usize assert | observable.rs | owned by BUG-46 (observable rewrite) |
| RS-13 | lru_cache dead store and the literals that duplicate `InvalidSeq` | lru_cache.rs | owned by UNS-13b (lru_cache rewrite) |
| RS-13 | subprocess_posix | subprocess_posix.rs | owned by the subprocess bug unit (A12-B15) |
| RS-13 | `#[repr(C)]` on observable.rs, crypto_utils.rs:123/209 | observable.rs, crypto_utils.rs | stale: none of these attributes exist any more (grep is empty). Rust-only `#[repr(C)]` left in history.rs:109, tr_arc4.rs:170, utils.rs `number_range` are not on the review list |
| RS-13 | history `fold` / merge impl blocks | history.rs | `fold` would cross `//|` lines; the `while` loop was turned into `for` |
| RS-13 | tests/bitfield_test.rs loops | tests/bitfield_test.rs | held (A63-BF hunks) |
| RS-13 | `operator_bit*_assign` to `\|=` | tests/bitfield_test.rs | needs the held `BitOrAssign` impl (see bitfield row) |
| RS-13 | `getline -> Option`, tables, shared helpers | tests/subprocess_test.rs, utils_test, clients_test, platform_test | getline: call shapes inside assertion lines; tables and helpers: `//|`-interleaved test tables (D-7102) |
| RS-13 | utils_test duplicate assertion (:102,104) and dead reassignment (:216,223) | tests/utils_test.rs | removing an assertion is not allowed (test rule); the dead reassignment sits between assertion lines of the same test |
| RS-14 | `_PATH_MOUNTED: &CStr` | sys.rs | public `*const c_char` const with no caller (file_capacity.rs mentions it only in `//|` comments); a type change is an API change with no gain (DC-03 decides unused public API). Pinned by the sys golden |
| RS-14 | one writer trait, depth cap into Reader | rapidjson.rs | the single writer trait is rewrite A08 (variant_json.rs); the depth cap is `Reader::with_max_depth` already, used by `variant_json.rs:314` (nothing left to move). `ParseFlags` enum: done in fix round 1 |
| RS-14 | writer prefix / End* dedup across the two writers | rapidjson.rs | already one implementation: both writers are `WriterBase` plus `writer_impl!` (nothing left to dedup) |
| RS-14 | `let _ = is_string` | rapidjson.rs | absent from the code: `is_string` is used by a `debug_assert!` in `prefix` |
| RS-14 | `HasCStr for Vec<u8>` | strings.rs | not redundant: `tr_sys_path_exists__2` and `tr_sys_dir_create__2` (blocklist, platform, resume, session, torrent_magnet) bound on `HasCStr` and pass `&Vec<u8>`; removing it breaks 20+ call sites (tried, reverted) |
| RS-14 | `SV_NPOS -> Option<usize>` | strings.rs | the core is already `Option` (`SvNeedle::find_in`, `find_in_set` via `position`); the `usize`/npos form is the C++-shaped wrapper that the translated 1:1 call sites and the untouchable test assertions on `SV_NPOS` need |
| RS-14 | closure accessors `with/with_mut`, `with_deleter` change | ptr.rs | additive API with no caller = YAGNI |
| RS-14 | `/dev/urandom` File kept open | random.rs | changes fd lifetime and failure timing (behaviour) |
| RS-14 | `transmission.rs` enum macro, `Default` merges, `tr_file_view` Default, `tr_eta` Option | transmission.rs | 1:1 module: each moves code out from under its `//|` lines or ripples into held files (D-7102 applies to transmission.rs, which has 1650 `//|` lines). The unused `use libc;` was removed (its neighbours and every `//|`/`//@` line are identical); `use crate::tr_macros::*;` is NOT unused (TrInet6AddrStrlen, tr_peer_id_t) |
| RS-14 | `tr_macros.rs` cfg consts, usize length constants | tr_macros.rs | 1:1 module (`//|` lines), D-7102 |
| RS-14 | `tr_popcnt` namespace struct to fn | tr_popcount.rs | 1:1 module, D-7102 |
| RS-14 | `tr_getopt` cursor, `process::exit`, duplicate consume blocks, `maxWidth`, split | tr_getopt.rs | 1:1 module; daemon.rs (track C) uses `tr_optind`; D-7102 |
| RS-14 | `tr_assert` one definition per macro | tr_assert.rs | 1:1 module, D-7102 |
| RS-14 | `fmt.rs:8-65` OutputIt/format_to_n/BytePtr, `shim/iter.rs` | fmt.rs, iter.rs | UNS-03 owns the unsafe |
| RS-14 | `tr_strbuf.rs`, lib.rs header | | RW-01 / RS-01 |
| RS-16 | UNS-20 rest: the last `libc::dup2(2, 1)` | tools/difftest/src/common.rs `split_stdout` | std has no dup2 (accepted by the COORD). The three copies are now one: 3 -> 1 |
| RS-16 | UNS-20 rest: trait `unsafe fn periodic` and `search` | crates/libtransmission/src/tr_dht.rs, tests/dht_test.rs, tools/difftest/src/lib_dht.rs | both take a C callback (`dht_callback_t`) and its context pointer, which the library calls back with: a safe fn taking a caller-chosen fn pointer plus pointer would be unsound. `periodic` also needs the byte at `buflen` to be a NUL (outside a `&[u8]` of `buflen`). Making them safe needs the callback redesigned as a closure with a trampoline (`tr_dht_impl::callback` and its `//|` lines). get_nodes, nodes and ping_node (they only read the routing table) are safe; init and uninit are `unsafe fn` again (review fix round 1: they allocate and free the process-global table the readers walk) with the same exclusivity `# Safety` contract as periodic and search: `unsafe fn` in tools/difftest 9 -> 4 |
| RS-16 | EV_ET/EV_CLEAR/EV_SIGNAL allowlist entries | crates/tr-libevent-sys/build.rs | tried in round 1: bindings.rs changed (pub const EV_SIGNAL, EV_ET dropped); off limits (the libevent EV_* lines) |
| RS-16 | tr-dht-sys link.rs libc | crates/tr-dht-sys/tests/link.rs | needs a `libc` dev-dependency (Cargo.toml and Cargo.lock held) |
| RS-16 | panic message from the `catch_unwind` payload | tools/difftest main.rs, difftest-lib.rs, difftest-peer.rs | the record text is the panic hook's `PanicHookInfo` Display (location and message); a payload downcast drops the location and changes the text (and the non-`&str`/`String` case), so it is not byte-identical. The capture is written once in common.rs (`install_panic_hook`, `panic_text`) |
| RS-16 | `unhex` with `u8::from_str_radix` | tools/difftest difftest-lib.rs | `from_str_radix` accepts a leading `+`; the current check dies on it ("non-hex character in field"), so the error text and exit would change for such input |
| RS-16 | main.rs `v.index()` magic numbers | tools/difftest/src/main.rs | no typed variant is exposed by `tr_variant` yet (A08); nothing to match on |
| RS-16 | session_modes.rs named owner for the tuple and `#[allow(dead_code)]` | tools/difftest session_modes.rs | not present any more in the file (no `allow(dead_code)`, no such tuple) |
| RS-16 | do_handshake split into setup, exchange and collect | tools/difftest session_modes.rs | not mechanical: about 15 locals (`sp`, `listener`, `out`, `io_cell`, `hs_cell`, `result`, `mediator`, flags) are shared by moved closures across the three parts; a split needs a state struct and re-derived borrows |
| RS-16 | MockMediator::new safe fn over a raw pointer | tools/difftest/src/lib_dht.rs | `unsafe fn` only moves the unsafe to the two callers; an owned EventBase wrapper is a new type used in 2 places for no removal |
| RS-16 | bindgen `header(path)` | crates/tr-libpsl-sys (already `header`), others use `header_contents` for a multi-header wrapper | miniupnpc and libutp include several headers or add flags through a generated wrapper; crcany and wildmat done |
| RS-16 | compose `cap_add: [NET_ADMIN]` move | docker/u11/compose.yml | changes privileges (the COORD: skip) |
| RS-16 | Dockerfiles, dockerignore | docker/dev, docker/reference | held (shared images) |
| RS-16 | docker/soak compose and entry | docker/soak | off limits (the user's soak) |
| RS-16 | `command -v perl` preflight | scripts/lib.sh, docker-ci.sh, docker-smoke.sh | new behaviour (the COORD: keep skipped) |
| RS-16 | soak.sh SVCS, .keep probe | scripts/soak.sh | user's soak, off limits |
| RS-16 | count-stubs/count-unsafe shared walk | scripts | bash vs python, different walks (count-unsafe skips -sys and shim) |
| RS-16 | real-torrent.sh start helper | scripts/real-torrent.sh | user acceptance test, off limits |
| RS-16 | upstream-watch.py hunk_range_old/new helper | scripts/upstream-watch.py | the review's two functions no longer exist: `hunk_range` is already the one helper for both sides |
