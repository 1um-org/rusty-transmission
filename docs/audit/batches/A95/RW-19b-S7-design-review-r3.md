# RW-19b S7 design addendum r3: closure check (A95, reviewer 95-RD7c opus; no code run)

Reviewed: `RW-19b-S7-design.md` r3 (86749596) against review r2 `RW-19b-S7-design-review-r2.md` (37278154, N1-N10),
the code at e0d5c7b0 (no `crates/` change between e0d5c7b0 and 86749596), D-19050 (DECISIONS.md, port 085a5251) and
`target/sched/inflight-A.txt` (S7 line "D-19050, S7e E1"). Lines are of e0d5c7b0, `crates/libtransmission/src/` unless
named; "a:" = line of the addendum r3.

## Verdict: ACCEPT
N1-N7 closed, N8-N10 closed. No new defect. One editorial item (E-1, below), no re-review needed for it.

## Must-fix N1-N7
| N | result | evidence |
|---|---|---|
| N1 | closed | a: 138-156: E1 = SetFileDLs +2, queued fn +1, fold +2, `init_files_wanted` block +1, rpcimpl +1 = **+7** (m +6); E2-E5 and the r1 by-id row as in r2; carried into sec. 0, 4 (S7 +25 / +22 m) and 7 |
| N2 | closed | a: 134-137 gives the protector reason. Callers checked: resume.rs:236-237 `load_dnd(.., tor: &mut)` and torrent_ctor.rs:699/701 `init_torrent_wanted(&self, tor: &mut)` both call `tor.init_files_wanted(..)` with a live `&mut`; the corrected line numbers in a: 301 are right |
| N3 | closed | F5 appears only as "not taken" (a: 18, 154, 294); D-19045 refinement in the header (a: 7-9); sec. 7 is rulings; F9 reads S7a-S7e (a: 214-218). D-19050 matched: form B (Q2), bool for `start_torrents` +1 (Q5), BUG-91 wave 3 out of S7 (Q4, K9), BUG-92 fixed in S7d (Q6), S7a-S7e each own commit and review (Q3) |
| N4 | closed | see "BUG-92" below |
| N5 | closed | G24f now reaches the seed branch: `tr_torrentSetDownloadDir` :5459-5460 calls `set_download_dir(path, true)`; with files moved (bug86 :196-240 setup, mtimes now-7200) and `date_added_ = now - 3600`, `is_new_torrent_a_seed` passes the mtime test (:4741 `last_modified_at >= date_added_` false) and the first-piece check (zero data is the real data; bug86 :193-240 reaches this branch today). Base order: head writes `date_done_ = tr_time()` (:6662, `is_done()` after SEED) and then :7453 writes `date_added_`: (true, 1). M24f: the store runs first and the head overwrites it with `tr_time()` != now-3600: (false, 1), killed. The counting callback does not remove, so the torrent goes to fixture teardown live |
| N6 | closed | G24g: same seed branch in `on_metainfo_completed` (:4796-4808), reachable as bug86_regress.rs:328-363 shows. `date_added_` has two writers only (torrent.rs:4900 `init`, :8088 resume `load_date_added`); the `tr_torrentSetMetainfoFromFile` -> `use_metainfo_from_file` (torrent_magnet.rs:401) -> `set_metainfo_raw` path calls neither, so the closure's `now - 3600` survives to the store. Base (true, 1); M24g (store above the inlined recheck) is overwritten by the head's `tr_time()`: (false, 1), killed |
| N7 | closed | B is built from `ubuntu-20.04.4-desktop-amd64.iso.torrent`: present in `upstream/tests/libtransmission/assets` (the `LIBTRANSMISSION_TEST_ASSETS_DIR` of shim/gtest.rs:16-19), info hash v1 f09c8d08.. (torrent_metainfo_test.rs:793), size 3.4 GB with no data in the sandbox (TR_LEECH, no verify), while `zeroTorrentInit` adds the generated files-filled-with-zeroes metainfo: different hash, no duplicate. APIs exist: `tr_ctorNew(&tr_session)` torrent_ctor.rs:710, `set_metainfo_from_file` :614, `tr_ctorSetPaused` :816 |

### BUG-92 (N4) form and tests
- rpcimpl `start_torrents` :421-437: re-find with `find_live_torrent` (:385, safe, `tr_torrentFindFromId`) after the
  start, before `rpcNotify` :433: a torrent freed by its own start gives `None`, so no freed pointer reaches the client.
  0 unsafe. Only STARTED is notified on this path (rpcNotify callers checked), so B92a's callback sees no other event.
- session.rs `on_queue_timer` 5155-5174: ids collected inside the existing :5161 block (closure in an unsafe block, 0),
  per id one block that looks up, starts and looks up again (the S7d block already booked for the now-`unsafe`
  `tr_torrentStartNow`), `continue` on null before the callback. This also covers later candidates freed by an earlier
  candidate's callback (K10). 0 extra; S7d +6 stands.
- B92a / B92b are concrete: fixture, forced `TR_LEECH`, removing completeness callback, a callback that reads the
  pointer it gets, the call (rpc `torrent-start`; `tr_session::on_queue_timer` :5138 after C frees the only slot), the
  snapshot (0 hits, gone via `torrents_.get(id)`). On base both read freed memory (start runs inline on the session
  thread, the removal frees inside the call, as G24k/bug86 show): heap-use-after-free, so they fail on base. With the fix
  no freed pointer is passed or read, and the sec. 5 hygiene (own statics, callbacks reset in the closure, removed
  torrent never given to teardown or `torr()`, `tr_ctorFree`, no leak/forget) makes them ASan-clean by construction.
  Both live in bug86_regress.rs (no tests/mod.rs line). Record and UPSTREAM_BUGS rows named (a: 173-175).

## Should-fix N8-N10
| N | result | evidence |
|---|---|---|
| N8 | closed | sec. 5 hygiene paragraph (a: 225-230) covers every golden and B92a/b |
| N9 | closed | sec. 6 is the single source at e0d5c7b0 and after S5; S7d has session.rs(5160-5176) and rpcimpl.rs(419-442); NOT line "session.rs except 5160-5176"; inflight-A lines 7-12 are republished from it (S7e line identical) |
| N10 | closed | `do_idle_work` rest row (DEV torrent.590) in S7e, closed in S8 next to `stop_mut` (a: 158-162) |

## Rulings in the text
D-19050: matched (N3 row). S7e = E1 (+7 booked) ruled in this wave: the design content is E1 exactly (a: 138-149, sec.
4 S7e +7), and inflight-A records "S7e E1".

E-1 (editorial, not a finding): the text still marks E1 "pending OWNER ruling (above +6)" (a: 21, 129, 149, 212, 280,
283). With the ruling given, those markers read "ruled E1 (+7, m +6)" with the decision number once the OWNER records
it in DECISIONS.md (D-19050 there still says S7e "+2 to +3"). No design change; the S7e coder takes E1 as written.

Counts re-checked: S7a-S7d +18 booked (+16 m), Δt +87 (3 + 5 + 64 + 15), 78 test lines changed; S7e +7 (+6 m), Δt +5;
S7 +25 (+22 m), Δt +92, 83 lines.
