# TT5k-3 notes (Phase 2 Wave 5, sub-wave 5k, test translator TT)

Files:
- `crates/libtransmission/src/tests/move_test.rs`: upstream `tests/libtransmission/move-test.cc` lines 1-196 (whole file, `//@` line at the top, 196 `//|` section lines). `IncompleteDirTest` (TEST_P, `WithParamInterface<pair<string,string>>` → `param: (Vec<u8>, Vec<u8>)`) with its three values, and `MoveTest = SessionTest` (`pub type`).
- `crates/libtransmission/src/tests/torrent_test.rs`: upstream `tests/libtransmission/torrent-test.cc` lines 1-150 (whole file, `//@` line at the top). `TorrentTest = SessionTest` (`pub type`), anonymous-namespace `TorFilenames` (module-level, not `pub`).
- `crates/libtransmission/parts/torrents_test.cc.02.rs.part`: upstream `tests/libtransmission/torrents-test.cc` lines 311-319 (no `//@` line). `TorrentsPieceSpanTest` (`pub type`) and `TEST_F exposesFilePieceSpan`. Part .01 is not edited.

Verification (no cargo run):
- `target/host/debug/line-check --upstream upstream` on move_test.rs: OK (1 section, 196 lines); on torrent_test.rs: OK (1 section, 150 lines).
- Part .02 assembled as part .01 + part .02 in the scratch dir (`/private/tmp/claude-501/-Users-amartins-Desktop-1um-rusty-transmission/96768dc3-05a5-40b3-a7a5-4a509df7d704/scratchpad/TT5k-3/torrents_test_assembled.rs`): line-check OK (1 section, 319 lines). Part .02 has 9 `//|` lines and 0 `//@` lines.
- `unsafe` / `SAFETY:` line counts equal in move_test.rs (22 / 22) and torrent_test.rs (18 / 18); the part .02 has no `unsafe`.

## Counts vs upstream

| File | TEST_F up / rs | TEST_P up / rs | INSTANTIATE up / rs | EXPECT up / rs | ASSERT up / rs |
|---|---|---|---|---|---|
| move-test.cc 1-196 | 1 / 1 | 1 / 1 | 1 / 1 | TRUE 3/3, EQ 10/10 | 0 / 0 |
| torrent-test.cc 1-150 | 5 / 5 | 0 / 0 | 0 / 0 | TRUE 4/4, FALSE 2/2, EQ 4/4 | EQ 8/8, NE 1/1 |
| torrents-test.cc 311-319 (part .02) | 1 / 1 | 0 / 0 | 0 / 0 | EQ 2/2 | 0 / 0 |

Gaps (`[gap:`): none.
Test deviations (`[deviation: test]`, no DEV row, test-only form): 4 in move_test.rs, all `EXPECT_EQ!(x.sv(), tr_torrentFindFile(..))` or `EXPECT_EQ!(expected.sv(), …)` (the upstream `tr_pathbuf` vs `std::string` comparison, `&[u8] == Vec<u8>`): two in IncompleteDirTest (lines 67, 69), one in its path loop, one in setLocation's loop. torrent_test.rs and part .02 have none.
DEV ids (fmt sites, D-127 (a)): none. No `fmt::*` site in these three ranges, so `move_test.001-049`, `torrent_test.001-049` and `torrents_test.050-099` are unused.
`unsafe` inside macro arguments is hoisted to a `let` line with its own SAFETY line (Item 36 / K1), operand order kept; plain statements keep `unsafe` inline.

## UB rows (appended to UPSTREAM_BUGS.md, D-134 (a) form)

- UB-move_test-200: setLocation. `tr_torrentSetLocation` writes the local `state` on the session thread; after a timed-out wait the body returns and the late write hits a dead local. Anchors move_test.rs:361, :369.
- UB-move_test-201: IncompleteDir threadfunc and wait. The session thread writes the local `TestIncompleteDirData` (`done`, buffer) after a timed-out wait. Anchors move_test.rs:196, :200, :204, :248.
- UB-move_test-202: IncompleteDir completeness callback writes the local `completeness` through `vc`; the session keeps the callback after the body returns. Anchors move_test.rs:159, :271, :279.

## Structure and decisions

- Includes: each project header gets its `use crate::<x>::*;` on the line after its `//|`. `<libtransmission/cache.h>` → `use crate::cache::*;`. `"gtest/gtest.h"` is `[no-equivalent: replaced library googletest]` with `use crate::shim::gtest::*;`, then `"test-fixtures.h"` → `use super::test_fixtures::*;`. `use std::ffi::{c_char, c_void};` after `transmission.h` (D-044) in move_test.rs.
- torrent_test.rs: `tr_ctor` is in `torrent_ctor.rs`, which the torrent header does not bring in, so `use crate::torrent_ctor::*;` follows `torrent.h` (same as TT5j-3).
- `IncompleteDirTest::SetUp`: `if (auto* map = settings()->get_if<…>(); map != nullptr)` is `{ let map = unsafe { … get_if::<tr_variant__Map>() }; if map.is_some() { let map = map.unwrap(); … } }` (R4.10 init-if form, R4.13 row 5 `Option<&mut T>`). Then `SessionTest::SetUp();` is `self.base.SetUp();`.
- `static auto constexpr MaxWaitMsec = 3000;` (class) is `impl IncompleteDirTest { pub const MaxWaitMsec: i32 = 3000; }`; the namespace `MaxWaitMsec = 5000` is module-level `const MaxWaitMsec: i32`. Calls: `waitFor__2(&mut test, …)` (int msec, test_fixtures.rs:175).
- The for loop `for (block_index = begin; block_index < end; ++block_index)` is `{ let …; while … { …; block_index = block_index.wrapping_add(1); } }` (R4.10, R4.18.3). `std::fill_n` is the `for i in 0..n` form of the rulebook's fill_n row.
- Completeness callback and state (D-070..072 form): `completeness` and `state` are each borrowed once as a raw pointer (`completeness_p`, `state_p`) and every access goes through it; `test_incomplete_dir_threadfunc` and `data` likewise (`data_p`). The callback `zeroes_completeness_func` is a non-capturing closure passed as `Some(…)` (`tr_torrent_completeness_func` is `Option<fn(...)>`, transmission.rs:1577).
- `tr_strbuf` args: upstream `char const*` values are cast `as *const u8` inside tuple arguments (the `tr_strbuf__Arg` impls cover `*const u8`, not `*const c_char`). `target_dir.c_str() as *const c_char` for the `tr_torrentSetLocation` location argument.
- `EXPECT_EQ(0, tr_torrentStat(tor)->leftUntilDone)`: `let tst = unsafe { &*tr_torrentStat(tor) };` then `EXPECT_EQ!(0, tst.leftUntilDone)` (precedent rename_test / test_fixtures).
- `tr_sessionGetDownloadDir` / `tr_sessionGetIncompleteDir` return `*const c_char`; passed `as *const u8` into pathbuf tuples.
- `sync()` (static on SandboxedTest, test_fixtures.rs:585) is `SandboxedTest::sync()`.
- `tr_sys_dir_create(target_dir.data(), …)` is `tr_sys_dir_create__2(&target_dir, TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o777, None)` (file.rs:626; `HasCStr` for `tr_strbuf`, tr_strbuf.rs:724).
- `ctor` is `tr_ctor::new(this.session_)` (torrent_ctor.rs:563); `torrentInitFromFile` (test_fixtures.rs:915) and `zeroTorrentInit` (:743) are `this.torrentInitFromFile` / `this.base.zeroTorrentInit(SessionTest__ZeroTorrentState::…)`.
- `std::transform(b, e, out, f)` is the index loop `for i in 0..TorFilenames.len() { torrents[i] = this.torrentInitFromFile(TorFilenames[i]); }` (strings-containers.md transform row).
- Queue move calls: `tr_torrentsQueueMove{Up,Down,Top,Bottom}(torrents_in: *const *mut tr_torrent, usize)` (torrent.rs:3857, :3880, :3920, :3964) with `move_torrents.as_ptr(), move_torrents.len()`.
- `tr_torrentUseSessionLimits` (torrent.rs:3404); `bandwidth()` is the non-const `&mut self` overload (torrent.rs:492) called on `(*tor)` inside `unsafe`; `are_parent_limits_honored` (bandwidth.rs:376).
- `queue_position()` (torrent.rs:1959) returns usize; `id()` returns i32 (`tr_torrent_id_t`, transmission.rs:61), compared as `id as usize` against `i.wrapping_add(1)` (R4.18.2).
- `tr_torrentRemove(tor, true, None, null_mut())` (torrent.rs:4421; `tr_fileFunc` is `Option<fn…>`, transmission.rs:1211).
- `TR_LOC_DONE` is `u8` (transmission.rs:1297), compared as `TR_LOC_DONE as i32` (R4.18.1); `TR_LEECH`/`TR_SEED` are `tr_completeness` (transmission.rs:1560-1561).
- `Cache::write_block(&mut self, tor_id, block, Option<Box<Cache__BlockData>>) -> i32` (cache.rs:435), reached as `(*session).cache.as_mut().unwrap()` (`tr_session.cache: Option<Box<Cache>>`, session.rs:3643). `Cache__BlockData = Vec<u8>` (cache.rs:51). `make_unique<BlockData>(BlockSize)` is `Some(Box::new(vec![0u8; BlockSize as usize]))`.
- `run_in_session_thread(this, func, args)` is `unsafe` (session.rs:1923); args `(data_p,)` (session_thread.rs:104).
- `block_span_for_piece` (torrent.rs:624) returns `tr_block_span_t { begin, end }` (transmission.rs:74); destructured with `let tr_block_span_t { begin, end } = …`.
- `piece_size()` (torrent.rs:640) is u32, widened `as u64` against `leftUntilDone: u64` (transmission.rs:2509).
- `tr_torrentFile(tor, i)` returns `tr_file_view` by value (transmission.rs:2026), `name: *const c_char`.
- `tr_torrentFindFile` returns `Vec<u8>` (torrent.rs:7116); the comparison uses `path.sv()` (see `[deviation: test]`).

## Build-fix reconciliation

- Nothing to register beyond the torrents_test part assembly (COORD) and the test module registration of `move_test` and `torrent_test` (tests/mod.rs, not edited here).
- `move_test.rs` defines `IncompleteDirTest` with `pub base: SessionTest` and `pub(crate) param`; `MoveTest` and `TorrentTest` are `pub type` aliases of `SessionTest`.
- Possible compile points to check in the build: `Some(zeroes_completeness_func)` closure-to-fn-pointer coercion (non-capturing closure); `let tr_block_span_t { begin, end } = …`; `TestIncompleteDirData` is a fn-local `#[derive(Debug)]` struct used by a closure parameter.
- `torrent_test.rs` binds `let ctor = tr_ctor::new(...)` and never reads it (upstream does the same; warning only).
- No cargo run was made in this sub-wave task; the build-fix runs the workspace build and test.

## Commit

Commit is made with a pathspec for the three output files, UPSTREAM_BUGS.md and this notes file, trailer per TT5k-common (D-096).
