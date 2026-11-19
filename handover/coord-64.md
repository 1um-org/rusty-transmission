# COORD 64 handover (track B, cell B64, D-7000..D-7099), 2026-11-19

## State
- Cell B64 INTEGRATED: `port` fast-forwarded 1ed564b9 -> 652a6d74 (16 commits, port did not move during the cell), gate record D-7090 in 009db2f1, this handover after. Records D-7000, D-7010, D-7020, D-7090. Next free D-7001..D-7009, D-7021+. D-681 co-author check empty. inflight-B.txt cleared.
- Gates (D-7090): G0 ci-logs/ci-B64r.log 1417/0/12 summed (B60r 1376), unsafe 2116 -> 2063, MISSING 0, devcheck 0; GPe = A59r; GL = B60 (remote 580/574/6); GRPC = B60; GS 22/22; cached docker-ci PASS both platforms; amd64-tests 1414/1/12 on 9e6df11d (the one stale source-scan test, fixed in ac9b6b19, re-run 5/5); GM 0 UB but every row stops at Miri `unsupported: fcntl 0x25`.

## Done (notes docs/audit/batches/B64/*.md)
- RW-15a (D-7000), partial by design: tr_peerMgr owns swarms by torrent id (owner type keeps the Box::into_raw address so tr_peer::swarm stays valid), torrent.rs raw `swarm` field gone (`swarm_ptr()` lookup), remove_swarm(id) after doomed, wishlist mediator is a borrowed view (BUG-11c rest in peer_mgr.rs). peer_mgr.rs stays 1:1; 215 -> 209; 4 golden tests rw15a_regress. Review FIX (PD-8 growth in torrent.rs, unbounded-lifetime fn, stale SAFETY, aliasing) -> fixed -> ACCEPT.
- RW-24 (D-7010): remote.rs on the `curl` crate (Easy2; byte-exact URL/USERAGENT/USERPWD/NETRC_FILE via set_bytes_opt), declared rewritten (last-1to1 1187d130; SET_OPTS table, send_request, bounded flush), tr-curl-sys crate removed (libtransmission utils.rs/announcer_http.rs on curl_sys; link test re-homed in crates/utils/tests/rw24_curl_link.rs). Crate: curl 0.4.51 + curl-sys, vendored since RW-09, system libcurl (user ruling 3). remote.rs 64 -> 5, real removals. 36 goldens (auth incl. 401 challenge, refused). PORT-01 remote.rs rows done. DEV remote.1624-1627 new, 361/403 withdrawn, others rewritten. Two review rounds.
- BUG-72 (D-7020): webseed Drop takes the session lock (RecursiveRawGuard) before stop() and the peer clear; on_partial_data_fetched also takes it (test-only inline-mediator path). Regression test bug72WebseedDropWaitsForACallbackThatIsPublishing fails before / passes after (gr-B64-BUG72-*.log). DEV webseed.013, UPSTREAM_BUGS note (webseed.cc:192), unit entry in PLAN-units-bugs.md.

## Next / rest
- RW-15b/c: tr_swarm still holds raw `tor` and `manager`; remove_swarm session/manager derefs; facade signatures; tr_peerMgrAddPex raw tor.
- RW-24 deferred: typed enum Opt, send_request -> Result, print_field/fmt_limit; session-id header through List::append(&str) (DEV remote.1624). tools/u10d/Cargo.lock is stale (lists tr-curl-sys and drops/gains other crates on regenerate): needs its own regenerate unit.
- webseed: Fetch step does not re-check liveness (wasted request, not a race). No Miri evidence for webseed/peer_mgr session tests: Miri stops at fcntl 0x25 during session setup (owed item stays).
- schedule-3 rows of these units not edited (docs COORD).

## Cleanup (D-665)
Free disk 115 GiB at wave start, 104 GiB after (docker-ci images/build cache are shared; nothing of B64 left). Worktrees B64, B64-gate, B64-RW15A, B64-RW24, B64-BUG72 removed; scratch target/b64-* removed; no swb or B64 containers/images. Branches deleted after landing: B64 652a6d74, B64-BUG72 ca166c6d, B64-RW15A dff732d2, B64-RW24 0a944558 (cherry-picked, ids differ). Briefs kept: target/sched/b64-toolkit.md, b64-gates.md, b64/rw24-review1.md. Not ours, left alone: target/wt/B31, target/heavyB.lock.

## Gotchas
- tools/difftest/tests/lib_regress.rs has source-scanning tests of remote.rs (remote_361): a rewrite of remote.rs must adapt them; it is C61-held, edited as a forced one-test ripple.
- Paperwork miscounts: a worker said DEV rows were missing when they existed; verify with grep before acting.
- macOS case-insensitive FS: golden file names differing only in case (req_s/req_S) collide.
