# BF5c: build-fix, sub-wave 5c (torrent) — sonnet re-dispatch

Method: followed docs/phase2/w5-build/BF5c-brief.md. The haiku WIP patch (lib.rs registration, tests/mod.rs, one `idle_seconds` fix) was reused. Syntax was iterated with `rustfmt --edition 2021 --check` until torrent.rs parsed, then `cargo check -p libtransmission --tests` (D-104 lock, container) until clean, then tests, clippy, CI. Translation-error fixes are not DEVs (D-093(a)).

## Changes per file (classification)

- `src/lib.rs`, `src/tests/mod.rs`: `torrent` registered; `torrent_queue_test` registered; `torrents_test` registered through `#[path = "../../parts/torrents_test.cc.01.rs.part"]` (D-110). Registration. Note: tests/mod.rs is gen-mods output; a regeneration must keep the `#[path]` line.
- `src/torrent.rs` syntax (translation errors): `mod script_helpers {` header missing (the namespace was flattened but its closing brace and `pub fn` use remained); one missing `}` in `freeTorrent` (`if !session->isClosing()`); one extra `}` in `tr_torrentNew`. Semantic translation errors: base-class calls `metainfo_.info_hash()/name()/set_name()/webseed()/webseed_count()/magnet()/announce_list()/info_hash_string()` are `.base.X()` (4 sites outside `metainfo_.`); default arguments written out (`set_dirty(true)`, `started_recently(.., 120)` in peer_mgr.rs); `piece_size(piece)` is `piece_size__2(piece)` (torrent.rs, peer_mgr.rs x2); `run_in_session_thread(closure, ())` (6 sites); `tr_logAdd*Tor!(.., __!(b"..").to_vec())` (5 sites); `as f32` / `.0` casts on `tr_direction`, `tr_peer_from`, `tr_eta`, `tr_priority_t`; `+=` on `CumulativeCount` is `operator_add_assign`; `max_connected_peers_ ... as u16`; `idleLimitMinutes() as u16`; `Some(..)` return in `idle_seconds`; `VerifyState` -> `tr_torrent__VerifyState`; `block_info()` passed without `&`; `info_hash_string().c_str()`; `tr_file_view` `{}` value as explicit zero struct (CORRECTION torrent.357); `tr_torrent::new` placeholder `files_wanted_`/`file_priorities_` read the null fpm (`file_count()` on null, panic in every test that builds a torrent): they now use a placeholder fpm built first (inside the torrent.011 deviation); imports added (`c_char`, `c_void`, `BTreeMap`, `torrent_queue`); `peer_id_` and `announce_key_` initialised (`tr_peerIdInit()`, `tr_rand_obj`); 25 missing `// SAFETY:` notes added.
- `src/torrent.rs` DEVs: torrent.550 (`name_c_` NUL-terminated name copy, D-106(b), set in `new`/`set_name`/`set_metainfo`), torrent.552 (`this_ptr` hoisted before the seven `emit` calls, E0499).
- `src/stubs/torrent.rs`: deleted. It held no session.h items (all torrent.h/torrent.cc), so nothing moved to stubs/session.rs. DEV torrent.001-009, peer_msgs.403, peer_mgr.652, peer_mgr.653, announcer.500 (their stub rows), resume.500, webseed.005: WITHDRAWN rows (devcheck form) plus one CORRECTION row.
- `src/stubs/session.rs`: DEV session.009: 33 tr_session members torrent.rs calls (unimplemented bodies); `tr_peerIdInit` (real body, needed by `tr_torrent::new`); `torrents()` becomes the non-const `&mut self -> &mut tr_torrents` overload (all callers are raw `(*session).torrents()`, so unchanged).
- `src/peer_mgr.rs`: DEV peer_mgr.656 (`left_until_done` through `*mut` cast of the const pointer, as torrent.202); default-arg and `piece_size__2` translation fixes.
- `src/resume.rs`, `src/inout.rs`, `src/webseed.rs`: D-108(b): `.sv()` on `file_subpath` removed (resume.rs 3 sites use the `&Vec<u8>` directly / `.as_slice()` for the `*const [u8]`; inout.rs `.as_slice()` in the tr_pathbuf parts; webseed.rs direct). Tags resume.500, webseed.005 removed; CORRECTION inout.003.
- `src/tests/torrent_queue_test.rs`: `use` lines added; the two `impl tr_torrent_queue__Mediator` blocks merged into one (E0119, translation error); 3 SAFETY notes. No test body or assertion changed. `parts/torrents_test.cc.01.rs.part`: `use crate::log::*;`.
- `DEVIATIONS.md`: locators of 178 active rows (146 stale at HEAD in torrent, resume, session, inout, webseed, peer_mgr, torrent_magnet, announcer modules: part-file paths mapped to src paths, lines set to the tag lines) re-derived by script; new rows session.009, torrent.550, torrent.552, peer_mgr.656; CORRECTION torrent.201, torrent.357, inout.003.

## Carries

- D-108(b): done (above).
- D-108(c): torrent.rs has no `impl tr_variant__Val` (the three blocks stay in resume.rs:532, 645, 664); no duplicates.
- R4g-3 C4: `torrent_announcer` is set in `tr_torrent::init` at torrent.rs:~4770 (`announcer_.addTorrent`), after `session->addTorrent(this)` (~4610), the same order as upstream torrent.cc:932, 1029; no announce-bytes path runs earlier in torrent.rs.
- D-097(i): `tr_torrentPeersFree` rebuilds the box slice with `peer_count` (DEV torrent.353, torrent.rs:~5640).
- D-081: `tr_torrent::unique_lock(this: *const tr_torrent)` is a raw-receiver unsafe fn delegating to `tr_session::unique_lock((*this).session)` (torrent.rs:~458).

## A6 table (D-105): session-less torrents in the tests

| case | reaches `session->`? |
|---|---|
| TorrentQueueTest.addRemoveToFromQueue | no (`tr_torrent::new`, `init_id`, `id`, queue add/get_pos/remove) |
| TorrentQueueTest.setQueuePos | no (same + `set_pos`) |
| TorrentQueueTest.toFromFile | no: `store_filename()` uses `torrent_filename()` / `magnet_filename()` (empty dir argument, torrent.rs:1147-1170), not `torrent_file()` |
| TorrentsTest.invalidArgsAreLogged | no: every call is on a null torrent and ends in `tr_return_*_if_fail(tr_isTorrent(..))` |
| TorrentsTest.simpleTests, rangedLoop, removedSince | no (`tr_torrents` container, `init_id`, `info_hash`, `magnet`) |

All 7 pass. `tr_torrent::torrent_file/magnet_file/resume_file` (use `session->torrentDir()`, unimplemented stub) are not reached.

## Evidence

- `ci-logs/ci-run-p2w5-BF5c.log`: CI PASSED (fmt, build, clippy -D warnings, test, line-check, count-unsafe).
- `ci-logs/cargo-test-p2w5-BF5c.log`: 571 passed / 0 failed / 9 ignored (564 + 7 new).
- `ci-logs/pass-compare-p2w5-BF5c.log`: 395 expected, 394 passed, 0 failed, 1 missing (`TorrentsPieceSpanTest.exposesFilePieceSpan`, D-110), 7 extra.
- count-unsafe: unsafe 2981, SAFETY 2974, MISSING 0. count-stubs: 2 files (stubs/rpcimpl.rs, stubs/session.rs), 198 items.
- devcheck (`tools/devcheck.py`, the form that also reads one-pipe `WITHDRAWN` rows): 287 active rows, 0 bad. The unmodified script reports 13 NOFILE for rows withdrawn earlier in the one-pipe `WITHDRAWN id | reason` form (peer_mgr.001, torrents.001, peer_mgr.35x/.40x, peer_mgr.655, announcer.502, ...), which it does not parse; not new.

## Notes for review

1. Remaining `c_str()` gaps (DEV torrent.352, 501): error message (torrent.rs ~5231), the two file-subpath names in `tr_torrentFile`, `hash_string`, `comment`, `creator`, `source` in `tr_torrentView`, and `szold/sznew` in rename: pointers into non-NUL-terminated Rust strings. Only `name_c_` was added. D-106(b) needs one NUL-terminated copy each.
2. DEV torrent.552: the `emit` calls take `this_ptr` while a signal field is `&mut` borrowed; observers that re-enter the torrent via the pointer are an aliasing question (Stacked Borrows), left for the RF.
3. `tr_torrent::new` builds a `Box` through `Box::into_raw`/`from_raw` with dangling-pointer placeholders (torrent.011); `files_wanted_` placeholder points at a stack fpm that is dropped at return (replaced before; no deref afterwards).
4. `torrents()` stub is now `&mut self`; 5d must keep both overloads.
5. torrents_test `#[path]` registration will be lost if gen-mods regenerates tests/mod.rs.
