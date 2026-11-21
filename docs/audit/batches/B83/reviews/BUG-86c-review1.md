# BUG-86c review 1 (reviewer 85-R8, cell B83, COORD 85)

Commit 282188b7 on B83r (parent 31c0726e). Read-only review: no builds or tests run (D-19004). Read: the diff, rpcimpl.rs at the head, torrent.rs tr_torrentRemove / tr_torrentFindFromId / tr_torrents::remove, upstream rpcimpl.cc:236-445, :990, :1255-1265, :1418-1426, :1458, session-thread.cc:214-224, torrent.cc:780-789, the logs.

## Verdict: ACCEPT (three doc nits below, none blocking; paperwork can fold them in without another review)

## (1) Sweep and behaviour for torrents that are not removed
- Upstream has 13 getTorrents call sites (rpcimpl.cc:307, 318, 329, 340 queue-move; 351, 370 start/start-now; 389 stop; 409 remove; 425 reannounce; 442 verify; 990 torrent-get; 1261 torrent-set; 1423 set-location; 1458 rename-path) plus notifyBatchQueueChange :292-297. The port maps them all: queue_move (4 methods, RS-06a), start_torrents (2), stop, remove, reannounce, verify, set-location and torrent-set use getTorrentIds plus find_live_torrent per turn; torrent-get (877) and rename-path (1273) keep raw pointers. Both are correct: torrent-get only reads (make_torrent_info, no rpcNotify, no callback, no mutation); rename-path needs exactly one torrent and makes no loop (id plus hash gives 2 and is rejected, as upstream).
- Other loops over torrents in rpcimpl.rs: session-stats (1712) counts `is_running` over session.torrents() with no callback (read-only); torrent-get's `removedSince` reads ids only. Blocklist-update, port-test and free-space do not touch torrents. session-set does not walk a torrent list in rpcimpl.rs. Nothing missed.
- No behaviour change for a live torrent: ids_of keeps order (start_torrents sorts the pointers before taking ids, no turn has run yet, so the queue-position order is the upstream one); no dedupe, so a live repeated id resolves again and goes through the same `is_running` / `activity` / CanManualUpdate checks as upstream (torrent-start [id,id] starts once and notifies once, as upstream; verify [id,id] verifies and notifies twice, as upstream); notification order and kinds unchanged; replies are still SUCCESS with an empty map. queue_move passes the original pointer list to move_fn (no callback runs inside the move), so the move is unchanged. Ids are never reused (monotonic), and tr_torrents::remove clears by_id_ before the free (torrent.rs:4210), so a lookup after the free returns None, never a dangling pointer.
- torrent-remove's second lookup after the REMOVING/TRASHING notification is right: with NOREMOVE unset and the torrent still there, tr_torrentRemove runs as upstream.

## (2) id plus hash alias
Covered for real: bug86c_torrent_remove_id_and_hash_alias sends `[id,"<40-hex hash>"]`, getTorrents resolves the string through get__4, and the red log shows the same UAF (tr_isTorrent torrent.rs:3044 <- tr_torrentRemove :4621 <- rpcimpl.rs:459), so the alias did resolve to the same torrent.

## (3) Red and green
- Red (asan-B83-BUG86c-before.log): every one of the 9 tests, each in its own ASan process, stops at a heap-use-after-free at the site the fix guards: torrentRemove 459 (3 tests), tr_torrentVerify via torrentVerify, activity() via torrentStop, is_running via start_torrents, tr_torrentCanManualUpdate via torrentReannounce, set_location via torrentSetLocation, and for queue-move the test callback reading the freed torrent passed by notifyBatchQueueChange (exactly the defect: a freed pointer handed to the client).
- Green (-after.log): module 18 passed; each of the 9 alone passes; rc=1 is LEAK-EXIT+LEAK(harness), the known harness leak. gr-before/after: rpc_test 36+2 ignored, rw22 5, rs06 10, rs07b 2, rpcimpl:: 2 unchanged; bug86_regress 18.
- Callback: removes the torrent synchronously at its first notification after reading its id, as a client callback may (tr_sessionSetRPCCallback is the public embedder API); the tests assert exactly one callback hit (so the second turn really skipped the torrent), poll that the torrent is gone and that the reply is success. No hidden hang: on_session has a 20 s recv_timeout (panics), poll has a 10 s deadline. Per-test RPC_HITS slots are distinct and each test has its own fixture session.

## (4) Records
- UPSTREAM_BUGS UB-rpcimpl-remove-001: right. Upstream rpcimpl.cc:409-413 is the torrentRemove loop; run() runs inline on the session thread (session-thread.cc:216-219) and tr_torrentRemove passes the raw torrent to run_in_session_thread (torrent.cc:788), so the second turn reads freed memory. Same defect, so an UPSTREAM_BUGS row is the right home.
- DEV rpcimpl.509 (tag rpcimpl.rs:392, upstream rpcimpl.cc:409): right. It describes the per-turn lookup, no dedupe, success result, no new string, D-19032 ruling.
- DEV rpcimpl.508 locators 1097, 1216, 1227: checked, they match the three `[deviation: rpcimpl.508]` tags at the head.

## (5) Unsafe +2 (tests)
Justified. The two blocks in rpc_success call `tr_sessionSetRPCCallback`, an `unsafe fn` (session.rs:7631), to set and then clear the callback, each with a SAFETY comment. The only way to avoid them would be a new safe setter in production code, which is outside this unit. Production +0 (the new helpers use the existing safe torrent_ref and tr_torrentFindFromId).

## Nits (not blocking)
- N1 fixer note sweep table: the torrent-remove and torrent-stop loop lines are swapped (remove is at 476, stop at 461). The notifyBatchQueueChange loop is at 405 (417-419 is queue_move).
- N2 UPSTREAM_BUGS row `upstream:` locators: `:1261` is torrentSet (86b), not a method the sentence names; torrentSetLocation is `:1423`; notifyBatchQueueChange is `:292-297`, outside the `:307-442` range given. Suggest: "queue-move :307-342 with notifyBatchQueueChange :292-297, start/start-now :351/:370, stop :389, reannounce :425, verify :442, set-location :1423 (torrentSet :1261 is UB-torrent-001 / BUG-86b)".
- N3 sweep table: add one line for session-stats (1712, read-only count, no callback), so that the "every walker" claim also covers loops that do not call getTorrents.
- Optional test, not required by D-19033: one live-duplicate case (for example torrent-verify [id,id] with a callback that does not remove, expecting 2 hits) to pin "no dedupe, as upstream".
