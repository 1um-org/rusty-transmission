# COORD 60 handover (track B, cell B60), wave closed

State: cell B60 (RW-09, RW-10, RW-20 rest second part, bug25 test isolation) is on `port` at 14b9c10f (fast-forward under target/port.lock, released). D- block D-6600..D-6699: used D-6600, D-6601, D-6602, D-6610, D-6690. inflight-B.txt: idle. D-681 co-author check before integrating: empty.

Done:
- RW-09 (D-6601): web.rs on the `curl` crate (curl 0.4.51, curl-sys 0.4.91, socket2 0.6.5, default features off, system libcurl via pkg-config; vendored curl, curl-sys, libz-sys, schannel, socket2, windows-sys). tr-curl-sys drops `links = "curl"` (remote.rs keeps it until RW-24). `tr_web::create` returns Box; compat `FetchOptions::new` (4-arg) and `FetchResponse::user_data` gone; `onBlocklistFetched` wrapper gone (its test kept on `onBlocklistFetched_owned`). PORT-01 web.rs rows done (typed setters). String options byte-exact via `set_bytes_opt`. web.rs declared rewritten (last-1to1 cc24c5dd). Unsafe web.rs 170 -> 10 (about 151 removed, 8 concentrated in Share/MediatorRef). DEV web.601/603/604/605/607/610/611; web.001-028 withdrawn (027/028 re-recorded as 610/611).
- RW-10 (D-6602): webseed.rs rewrite: task slab, `Core` (mutex-guarded live set, limiter, bandwidth) for the curl thread, steps run after the borrow, `request_blocks` defers steps via the session queue. Declared rewritten (last-1to1 eba5bb3c). Unsafe 92 -> 13 (about 64 removed, about 18 concentrated in accessor blocks, 3 new: two Send impls, the queue call). web.rs `CurlThreadCallback` Send impl gone. One review fix round (curl-thread data race, re-entrant `&mut`).
- RW-20 rest, second part (D-6610): deferred event dispatch after the tier borrow (same order; DEV announcer.660: callbacks see the finished tier), safe publish helpers, `torrent_announcer_of`, `#[cfg(test)]` transport seam + stop-flush and re-entry goldens, no raw `unique_lock` in announcer.rs. announcer.rs 133 -> 102, real removal, 0 in macros.
- bug25 (D-6600): the two bug25 tests in announcer_udp.rs hold `global_state_lock()`; cause: `--test-threads=N` overrides the forced RUST_TEST_THREADS=1 and the AnnouncerUdpTest fixture moves the clock. Before 16/16 failed, after 30/30 passed under filter `announcer_udp` at --test-threads=4 (ci-logs/gr-B60-bug25-*.log).
- Gates (D-6690): final G0 ci-logs/ci-B60r.log on 742688e5 CI PASSED 1376/0/12 summed, unsafe 2116 (B60 alone 2577 -> 2308), devcheck 0. GL = C58-RW08r, GRPC 2944/254/29 = C58-RW08, GS 17/17 (swarm-B60-*), docker-ci cached PASS arm64 + amd64 (docker-ci-B60-5994bd8e.log); after the A59 rebase GS 7/7 (swarm-B60r-*).

Next / rest:
- RW-20 rest: id-keyed `HashMap<tor_id, TorrentAnnouncer>` (needs the `torrent_announcer` field in torrent.rs), raw receivers of announce/scrape/flushCloseMessages/upkeep (transport callback redesign), `*mut tr_torrent` of add/reset/remove; multiscrape/tierAnnounce walk `*mut tr_tier` lists.
- webseed: Drop runs without the session lock (a curl callback past the liveness check can publish while Drop frees: take `RecursiveRawGuard` around `stop()` and the pointer clear; upstream-inherited window, needs a BUG unit); Fetch step does not re-check liveness (wasted request after ban/drop); no Miri webseed test; `request_blocks` trait path still enters with the peer manager's `&mut` (steps now deferred).
- web.rs: optional `view()` pub(crate) in web_utils.rs removes the `parsed.host` unsafe; `WebMediator::run` in session.rs still wraps in `AssertSend`.
- remote.rs curl (RW-24, track C) and the PORT-01 remote.rs rows.

Cleanup (D-665): free disk 111 GiB at wave start, 117 GiB after. Worktrees B60-RW09, B60-RW20, B60 removed; copy root target/gate-B60 removed; no swb containers or images left. Branches deleted after landing: B60 14b9c10f, B60-RW09 dc17d4d2, B60-RW20 fa17489a (cherry-picked/rebased onto port; code diff to port is only the web.610/611 tags added in the record fix-up). Not ours, left alone: target/wt/B31 and target/heavyB.lock.

Gotchas:
- A fixer's edit of DEVIATIONS.md was refused by a permission prompt; the haiku paperwork worker wrote the rows instead (normal flow).
- docker-ci needs a real upstream/ in the worktree (Dockerfile copies upstream/web/public_html): first run failed, log kept as docker-ci-B60-fail1-noupstream.log.
- A gate worker ran two swarm loops on PROJ=swb at once: 7 false failures; reruns alone passed. Tell gate workers: one swarm run at a time.
- Keep-both merges of record files can duplicate a DEV row (announcer.660): run devcheck after every rebase.
