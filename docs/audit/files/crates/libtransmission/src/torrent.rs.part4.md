# crates/libtransmission/src/torrent.rs lines 3983-5308
lines: 1326 | unsafe: 111

## BUG?
- crates/libtransmission/src/torrent.rs:4783 — `idleLimitMinutes()` returns `usize` (session.rs:2895) and is cast `as u16`, so values above 65535 silently wrap; the C++ line at 4781 narrows the same way implicitly.
- crates/libtransmission/src/torrent.rs:4057 — `drop(Box::from_raw(tor))` runs while `lock` (acquired at 4021 via `unique_lock`) is still alive, and the guard's own contract (torrent.rs:468) says it must not outlive the torrent; it only holds the session mutex pointer, so this is contract-level rather than UB today.
- crates/libtransmission/src/torrent.rs:4916 — `self` (`&mut tr_torrent`) stays live across `got_metainfo_.emit((this_ptr,))` and is used again at 4919, so observers that re-enter through `this_ptr` alias it (deviation torrent.552, the Miri-unsafe case the comment admits).
- crates/libtransmission/src/torrent.rs:4517 — `self.file_count() as tr_file_index_t` narrows a `usize` count to the index type with no check, so a count above the index type's max wraps and the loop bound is wrong.
- crates/libtransmission/src/torrent.rs:5093,5104 — `&*(path.sv() as *const [u8])` extends the borrow of the interned path bytes to `'static` with no check; it is sound only while `download_dir`/`incomplete_dir` stay quark-interned, as the SAFETY comment claims.
- crates/libtransmission/src/torrent.rs:4135,4144 — `start(&mut self)` hands a raw alias of `self` to `set_local_error_if_files_disappeared` and then reads `self` again at 4144-4155, a receiver-live-across-raw-alias pattern that relies on the D-111 deviation holding.

## UNSAFE
- crates/libtransmission/src/torrent.rs:4004,4039,4043,4047,4051,4182,4235,4255,4283,4293,4301,4305,4338,4341,4455,4461,4483,4485,4601,4672,4677,4684,4697,4712,4733,4754,4759,4772,4783,4813,4919,4958,4992,5012,5015 — removable-with-refactor (replace the `*mut tr_session` back-pointer with a `&tr_session` or accessor passed per call) — each dereferences the session pointer only on a SAFETY comment saying the session is live.
- crates/libtransmission/src/torrent.rs:4855,4859 — removable-with-refactor (store a plain `fn(&mut tr_torrent, &tr_tracker_event)` or a torrent id instead of a boxed closure that turns the announcer's `&mut` into a raw pointer) — the `unsafe` only converts the callback argument back to raw.
- crates/libtransmission/src/torrent.rs:4025,4206,4209,4212,4215,4218,4222,4225,4228,4231,4238,4265,4268,4272,4275,4278,4298,4313,4319,4403,4406,4431 — removable-with-refactor (take `&mut tr_torrent` in `start_in_session_thread`/`stop_now`/`set_*` and move the re-entrant calls after the borrow ends, per deviation torrent.557) — raw `this` writes exist only so re-entrant calls can reach the torrent.
- crates/libtransmission/src/torrent.rs:4176,4252 — removable-with-refactor (safe wrapper around a private `&mut self` body; the raw receiver exists for deviation torrent.557) — `pub unsafe fn` whose only contract is that the pointer is live.
- crates/libtransmission/src/torrent.rs:4021,4076,4186,4259,4329,4399,4647 — removable-with-refactor (take `&self` and borrow the session mutex from the session handle; deviation D-081 made the receiver raw) — `unique_lock` is `pub unsafe fn` only because of the raw receiver.
- crates/libtransmission/src/torrent.rs:4158,4161,4164,4410,4414,4436,5138,5141,5297 — removable-with-refactor (a single `run_on_session_thread` helper that takes a `Send` closure; AssertSend asserts Send by hand) — the closures carry raw torrent pointers across the session thread boundary.
- crates/libtransmission/src/torrent.rs:4035,4242,4298,4916 — removable-with-refactor (run the observers after the `&mut` borrow ends, or pass copied values) — the raw-receiver emit exists only to satisfy aliasing (deviation torrent.552, D-111(a)).
- crates/libtransmission/src/torrent.rs:4057 — removable-with-refactor (session owns `Box<tr_torrent>` in its torrent table and frees it by removal) — raw ownership transfer from `Box::into_raw` at 4980 back through `from_raw`.
- crates/libtransmission/src/torrent.rs:4286,4363,4464,4481 — removable-with-refactor (take one `&tr_torrent` at entry where no re-entry happens) — shared reborrows created from raw pointers mid-function.
- crates/libtransmission/src/torrent.rs:5093,5104,5110 — removable-with-refactor (return a `Vec<&[u8]>` or slice from `buildSearchPathArray` instead of writing through an out-pointer and computing `offset_from`) — the writes and the pointer difference are both raw.
- crates/libtransmission/src/torrent.rs:5090,5101,5204,5222,5235,5248,5274,5306 — removable-with-refactor (take `&tr_torrent` after the null/`tr_isTorrent` check) — the deref is only reachable behind `tr_isTorrent`; the `pub fn` C-ABI wrappers still take `*mut`/`*const`, so FFI-required at the boundary.
- crates/libtransmission/src/torrent.rs:5006,5067,5128 — FFI-required (`int volatile*` out-parameter of `tr_torrentSetLocation`; the C caller owns the storage) — `write_volatile` is needed to keep the C ABI write visible; null is checked at 5002,5063,5124.
- crates/libtransmission/src/torrent.rs:5154,5159 — FFI-required (`*const c_char` location from the C API; `*location` read is behind `tr_return_if_fail`) — reason: C string input.

## RUSTIFY
- crates/libtransmission/src/torrent.rs:4517,4557 — manual index `i` with `while` and `wrapping_add` (`{ let mut i ... }` wrapper) becomes `for i in 0..n` with early `return false`.
- crates/libtransmission/src/torrent.rs:4519,4520,4521,4523,4528 — `if found.is_none() { return false }` followed by `found.unwrap()` becomes `let Some(found) = self.find_file(i) else { return false };`.
- crates/libtransmission/src/torrent.rs:4010,4326,4346,4347,4355 — `tr_fileFunc` function pointer plus `void*` user data (`removeTorrentFile` ignores its `user_data`) is a C callback shape; a closure `FnMut(&Path)` drops the `void*`, and the `is_none()`/`unwrap()` default at 4345-4355 becomes `unwrap_or(removeTorrentFile)`.
- crates/libtransmission/src/torrent.rs:4360,4364,4367,4816,4823,4830,4837,5018,5020,5023 — `tr_error` out-parameter with `operator_bool()` checks becomes `Result<(), tr_error>` with `?`/`if let Err`.
- crates/libtransmission/src/torrent.rs:4934,4945,4950,4962,4964,4969 — `tr_torrentNew` returns a null pointer and writes a duplicate through `Option<&mut *mut tr_torrent>`; a core `Result<Box<tr_torrent>, Duplicate>` with a thin C wrapper removes the null sentinel and out-param.
- crates/libtransmission/src/torrent.rs:4989,5002,5006,5063,5067,5124,5128 — `setme_state: *mut i32` out-param with `TR_LOC_*` integer sentinels is a C-ism; the state could be returned or delivered through a callback, with the enum mapped only at the C boundary.
- crates/libtransmission/src/torrent.rs:5082,5171,5173,5175,5187,5189,5191 — `buildSearchPathArray` fills a caller array through a pointer and returns a count, and both callers build `[&[]; 4]` and pass pointer plus length; a `&[&[u8]]` or `Vec` removes the count protocol.
- crates/libtransmission/src/torrent.rs:4855 — `Box::new` closure per torrent to thread a member function pointer through the announcer (the comment at 4853 says there is no static form); an enum or trait object on the announcer side is cleaner.
- crates/libtransmission/src/torrent.rs:4655,4657,4661,4667 — nested `if let`/`else` fallback over `download_dir(TR_FORCE)` then `download_dir(TR_FALLBACK)` written as `if { ... } else { dir = ...; if ... }`; `Option`/`or_else` over the two candidates reads directly.

## DRY / YAGNI / KISS
- crates/libtransmission/src/torrent.rs:4408,4434,5134,4158 — four copies of the same "AssertSend raw pointer captured into a `run_in_session_thread` closure" boilerplate; one helper removes the repetition.
- crates/libtransmission/src/torrent.rs:4487,4489,4491 — three `tr_torrent_metainfo::remove_file` calls differ only in directory and suffix; a loop over `[(torrent_dir, ".torrent"), (torrent_dir, ".magnet"), (resume_dir, ".resume")]` removes the repetition.
- crates/libtransmission/src/torrent.rs:4658,4665 — the download-dir fallback body is duplicated across the two branches of the same `if`.
- crates/libtransmission/src/torrent.rs:4192-4242,4265-4319 — the identical SAFETY comment "this is the live torrent the caller passed; no reference to it is held across this call" is repeated on about 25 lines; one comment on the function is enough.
- crates/libtransmission/src/torrent.rs:4047,4461,4283 — the `if !session->isClosing()` check is repeated in three functions; a small helper or shared `let closing` removes the repetition.
- crates/libtransmission/src/torrent.rs:5147,5197,5215,5228 — TEST-ONLY: `tr_torrentSetLocation`, `tr_torrentSetDownloadDir`, `tr_torrentGetDownloadDir`, `tr_torrentGetCurrentDir` have no Rust production caller; they are re-exported C-API names (transmission.rs:1308,1485,1479,1495) and are called only from tests/move_test.rs:357 and tests/torrents_test.rs:139-164. Not removed here.

## COMPLEXITY
- crates/libtransmission/src/torrent.rs:init (4639) — about 17 branch points (download_dir fallback, incomplete dir, four `loaded & ...` checks, `is_new_torrent && mayWriteConfigDir`, save-error branch, `has_metainfo` and `start_when_stable_` chain, done-date recovery), nesting depth 3 around 4813-4882, about 250 lines.
- crates/libtransmission/src/torrent.rs:start (4070) — about 10 branch points (four-arm `match` on activity plus `bypass_queue`/`torrentShouldQueue`, `set_local_error_if_files_disappeared`, seed-ratio check).
- crates/libtransmission/src/torrent.rs:set_location_in_session_thread (4989) — about 7 branch points (`move_from_old_path`, `setme_state` null checks, move error, `ok`, `setme_state` final write), nesting depth 3.
- crates/libtransmission/src/torrent.rs:tr_torrentRemoveInSessionThread (4326) — about 6 branch points (`delete_flag && has_metainfo`, default `delete_func`, `error.operator_bool()`), nesting depth 3 with the wrapper closure.
- crates/libtransmission/src/torrent.rs:is_new_torrent_a_seed (4506) — about 6 branch points (`has_metainfo`, `found.is_none()`, partial suffix, size, mtime), nesting depth 3 inside the `while`.
- crates/libtransmission/src/torrent.rs:on_metainfo_completed (4590) — about 5 branch points (`shouldFullyVerifyAddedTorrents || !is_new_torrent_a_seed`, `start_when_stable_`, `is_running`), nesting depth 3.
- crates/libtransmission/src/torrent.rs:tr_torrentNew (4934) — about 4 branch points (ctor null, empty info hash, duplicate lookup, `setme_duplicate_of`).

## REWRITE?
no — the chunk is a deliberate raw-pointer port (D-081, D-111, torrent.552/554/557), and its aliasing shape is the thing the deviations document; the findings are local refactors (Result instead of out-params, closure instead of fn-pointer plus `void*`, a session-thread helper), not a rewrite.
