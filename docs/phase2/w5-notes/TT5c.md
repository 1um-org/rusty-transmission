# TT5c notes (Phase 2 Wave 5, sub-wave 5c, test translator)

Files:
- `crates/libtransmission/src/tests/torrent_queue_test.rs` (upstream `tests/libtransmission/torrent-queue-test.cc`, 181 lines, whole).
- `crates/libtransmission/parts/torrents_test.cc.01.rs.part` (upstream `tests/libtransmission/torrents-test.cc` lines 1-310; holds the `//@` line). Part .02 (lines 311-319) is 5k.

Verification: `line-check --upstream upstream torrent_queue_test.rs` prints OK. The part was assembled with `line-check scaffold` lines 312-320 of the scaffold output (upstream 311-319) into a scratch file; `line-check` prints OK (319 lines). No cargo run. No `lib.rs`, `tests/mod.rs` or module edits.

## Counts vs upstream

| File | TEST_F upstream / Rust | EXPECT+ASSERT upstream / Rust |
|---|---|---|
| torrent-queue-test.cc | 3 / 3 | 13 / 13 |
| torrents-test.cc 1-310 | 4 / 4 | 48 / 48 |

Gaps (`[gap:`): 0. DEV ids: none. UB ids: none. Rulebook problems: none.

## Deviations (tag `[deviation: test]`, test-only)

1. `torrent_queue_test.rs`, `TorrentQueueTest::mediator_init`: C++ initialises `mediator_{ *this }` in the member initialiser; the Rust fixture moves after `__new()`, so each body sets `test_` before building the queue.
2. `torrent_queue_test.rs`, `setQueuePos`: `static const ExpectedChangedIds` (vector table) is a local `let` (a `Vec` cannot be a static initialiser). Same values, same order.
3. `torrent_queue_test.rs`, `toFromFile`: `std::ifstream` read in full is `tr_file_read` (as copy_test.rs). Same bytes. `f.close()` is tagged no-equivalent.

Other non-rule forms (no tag, test-only): `TorrentQueueTest__MockMediator` stores `*const TorrentQueueTest` and `*const tr_torrent` (C++ references); `std::set`/`std::map` are `BTreeSet`/`BTreeMap`; `remove` is `std::vector` `erase` as `drain(1..3)`; `std::sort` as `sort()`; `adjacent_find` as `windows(2).position`; `time(nullptr)` as `shim::time_now()` (R4.19).

## Signatures used by the tests (assumed; build-fix checks)

tr_torrent (torrent.h.01-04 parts, done):
- `tr_torrent::new(tm: tr_torrent_metainfo) -> Box<tr_torrent>` (torrent.h.01:347).
- `init_id(&mut self, id: tr_torrent_id_t)`, `id(&self)`, `info_hash(&self)`, `store_filename(&self) -> Vec<u8>`, `magnet(&self) -> Vec<u8>` (torrent.h.02).
- Torrent-level C API as in stubs/torrent.rs (`tr_torrentSetSpeedLimit_KBps`, `tr_torrentRemove(*mut, bool, tr_fileFunc, *mut c_void)`, `tr_torrentSetLocation`, `tr_torrentRenamePath`, `tr_torrentSetFilePriorities`, `tr_torrentSetFileDLs`, `tr_torrentFindFile`, `tr_torrentGetTrackerList`, `tr_torrentStat`, ...). Signatures matched to the stub; `tr_fileFunc` is `Option<fn>` (transmission.rs:1211) so `{}` is `None`.
- `tr_torrentChangeMyPort(tor: *mut tr_torrent)` (torrent.h:55, torrent.cc:1233). NOT in stubs/torrent.rs: build-fix adds it.
- `tr_torrentSetQueuePosition(*mut, usize)` (transmission.h:640).

tr_torrent_metainfo (torrent_metainfo.rs, done): `new()`, `parse_torrent_file(&[u8], Option<&mut Vec<u8>>, Option<&mut tr_error>) -> bool` (`path.sv()` / `as_bytes()` for the argument).

tr_torrents (torrents.rs, done): `new()`, `add(*mut) -> id`, `get(id)`, `get__2(&hash)`, `get__3(&tr_torrent_metainfo)`, `get__4(&[u8] magnet)`, `remove(*const, i64)`, `removedSince(i64)`, `size()`, `empty()`, `iter()`. Overload suffixes follow OVERLOADS.tsv.

tr_torrent_queue (torrent_queue.rs, done): `new(&dyn tr_torrent_queue__Mediator)`, `add(id)`, `get_pos(id)`, `remove(id)`, `set_pos(id, usize) -> Vec<id>`, `to_file() -> bool` (result ignored), `from_file() -> Vec<Vec<u8>>`. Mediator trait: `config_dir(&self) -> Vec<u8>`, `store_filename(&self, id) -> Vec<u8>`.

Fixtures (test_fixtures.rs): `TransmissionTest`, `SandboxedTest` (`base`, `sandboxDir() -> Vec<u8>`), `SandboxedTest::__new()`, `SetUp/TearDown`, `SetUpTestSuite`.

tr_pathbuf: `tr_pathbuf::new__2((&[u8], &u8, &[u8]))` (3-tuple, as makemeta_test.rs:95); `.sv()` for the `&[u8]`.

Log (log.rs): `tr_logGetQueue() -> *mut tr_log_message`, `tr_logFreeQueue`, `tr_logSetLevel`, `tr_logSetQueueEnabled`, `tr_log_message.next`.

## Session dependence (A6 check)

No case reaches a `session->` member. All torrent-queue cases build torrents with `tr_torrent::new` and call only torrent-queue, `init_id`, `id`, `store_filename`. In torrents-test 1-310, the `invalidArgsAreLogged` calls all take `nullptr` (log-only path), and the other cases use `tr_torrents` and `tr_torrent` getters. None are moved to 5d.

## Rulebook problems

rulebook: none.
