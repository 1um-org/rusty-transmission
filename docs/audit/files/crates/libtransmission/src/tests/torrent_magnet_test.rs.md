# crates/libtransmission/src/tests/torrent_magnet_test.rs
lines: 217 | unsafe: 10

## BUG?
- crates/libtransmission/src/tests/torrent_magnet_test.rs:167 — the SAFETY comment claims `run_in_session_thread` blocks until the closure runs, but `session_thread.rs:574-580` queues the closure when called off the session thread, so the closure can run after this frame; if the `waitFor` at 170-173 times out, the queued closure can touch `tor` after the test returns.
- crates/libtransmission/src/tests/torrent_magnet_test.rs:98 — `let tor_hash = unsafe { (*tor).piece_hash(0) };` binds the result outside the `unsafe` block and compares it at 99; if `piece_hash` returns a borrow, that reference escapes with an unbounded lifetime, contrary to the comment at 97.
- crates/libtransmission/src/tests/torrent_magnet_test.rs:146,172,176,180 — `has_metainfo`, `info_dict_size` and `get_metadata_percent` are read from the test thread while the session thread owns and may mutate the torrent; upstream does the same, but in Rust this is a data race unless the accessors are synchronized.
- crates/libtransmission/src/tests/torrent_magnet_test.rs:197-198 — the expected webseed URLs are hard-coded rather than taken from `tm`, so the assertion only checks literal strings and is weakly tied to the parsed fixture.

## UNSAFE
- crates/libtransmission/src/tests/torrent_magnet_test.rs:64,84,98,146,172,176,180 — removable-with-refactor (have `zeroTorrentInit`/`zeroTorrentMagnetInit` return a session-scoped accessor or a borrow tied to the fixture instead of a raw `*mut tr_torrent`) — each dereferences a raw torrent pointer owned by the session.
- crates/libtransmission/src/tests/torrent_magnet_test.rs:161,164 — removable-with-refactor (the closure passed to the session thread receives `&mut tr_torrent` from the session instead of capturing a raw `tor`) — same raw-pointer dereference inside the closure.
- crates/libtransmission/src/tests/torrent_magnet_test.rs:168 — removable-with-refactor (a safe wrapper around `run_in_session_thread` that takes a closure over the session, replacing the `unsafe fn` call on `this.session_`) — the `unsafe` only forwards a raw session pointer.

## RUSTIFY
- crates/libtransmission/src/tests/torrent_magnet_test.rs:47,141 — the fixtures return raw `*mut tr_torrent` handles, a C++ pointer idiom; return references or a typed handle.
- crates/libtransmission/src/tests/torrent_magnet_test.rs:61-79 — manual `loop` with `if !data.is_some() { break; }` and repeated `data.as_ref().unwrap()` at 75 and 77; `let Some(data) = ... else { break };` removes the unwraps.
- crates/libtransmission/src/tests/torrent_magnet_test.rs:89-94 — out-param `tr_error::new()` plus `parse_benc(&benc, Some(&mut error))` and `error.operator_bool()` at 94; have `parse_benc` return `Result` and assert on that.
- crates/libtransmission/src/tests/torrent_magnet_test.rs:164 — `set_metadata_piece(0, ptr as *const c_void, metainfo_size)` passes pointer plus length; take `&metainfo_benc`.
- crates/libtransmission/src/tests/torrent_magnet_test.rs:168 — the trailing `()` argument to `run_in_session_thread` is a leftover of the C++ variadic-args pack; drop it if the signature allows.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/torrent_magnet_test.rs:187-195,204-212 — the two `p6` tests repeat the same prelude (`parse_torrent_file`, `build_metainfo_except_info_dict`, `benc` serialization); extract one helper that returns the bencoded bytes.
- crates/libtransmission/src/tests/torrent_magnet_test.rs:193,210 — `set_metadata_piece_helpers::build_metainfo_except_info_dict` is reached by a test-facing path; if no production code calls it, tag it TEST-ONLY in its defining file (not checked in this audit).

## COMPLEXITY
- none

## REWRITE?
no — mechanical test translation; the main work is the raw-torrent-handle access pattern, the incorrect SAFETY claim at 167, and the session-thread reads at 146-180.
