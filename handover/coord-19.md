# COORD 19 handover (track A, cell A19, D-2500..D-2509), 2026-11-18

## State
Cell A19 is integrated: `port` fast-forwarded d0dc8467 -> ab35363c under target/port.lock (released), plus logs commit e926f577. Branch A19 = ab35363c. Unit branches A19-{DHT,SES,GM,BUG-16m,TOOLS,LC} left (content on port; A19-GM's shim commit was cherry-picked). Worktrees target/wt/A19* kept (sources only; all their build dirs deleted per D-640). target/wt/A19-GM-base: detached at 36509ac (BUG-42 before run), can go. D-2500..D-2509 used.

## Done (on port; unit notes docs/audit/batches/A19/*.md)
- GM owed Miri evidence. The A11 duplicate-libevent link failure no longer occurs (HK-14). A new harness gap was found: since UNS-25, openssl calls OPENSSL_init_ssl, so every sha/rand test was classed ffi. Fixed with one shim in scripts/miri-native/shims.c (D-2508).
  - BUG-03: requestOverFullyRequestedPieceDoesNotUnwrapEmptySet clean under SB and TB.
  - BUG-42: IPCacheTest_onResponseIPQuery clean under SB and TB (TB needs MIRI_TIMEOUT=3000). On base 36509ac it was UB under SB (ci-logs/gm-A19-base-ip_cache_test-sb.log).
  - BUG-16c: SessionAltSpeedsTest_canSchedule was UB under SB and TB. Fixed in this cell: the alt-speeds object now owns Box<dyn Mediator> (SESSION-B11; D-2507). It is now clean. Logs: ci-logs/gm-A19-cell-*.log and gm-A19-BUG-16m-after-*.log.
- BUG-43a: one raw-root owner pattern for EvTimer, tr_dht and tr_lpd (DHT-UDP-B2). B3 (mediators owned) for tr_dht and tr_lpd: the session mediator fields were removed. GR is Miri-only, and Miri does not run these tests (FFI function pointer).
- BUG-43b:
  - B4: clamps; tr_dht__API unsafe fn; slice handle_message/add_pex; tr_udp_core::sendto(&[u8], &sockaddr_storage), which derives the length from the family.
  - B8: errno; B9: event_add failure closes the socket; B11: getpeername.
  - Clamp tests fail before.
- BUG-17 SESSION-B8: the session id is returned by value. SessionTest_sessionIdValueSurvivesExpiry fails before.
- Fix-ups: difftest lib_dht.rs adapted to the new API; `//|` lines restored (line-check); SAFETY notes added.

## Gates
- G0 on the rebased head: ci-logs/ci-A19-final2.log CI PASSED, 1018/0/12, unsafe TOTAL 3726 (port C18 3720). Growth accepted: dht_test +7, timer_test +2 (D-2503, D-2509).
- Before the rebase:
  - GRPC rpc-diff-A19-cell2-report.log: 252 differing / 28 classes = baseline.
  - GS 14/14 PASS: swarm-A19-cell-*.log.
  - GPe gpe-A19-cell.log = C16.
  - GL GL-A19-cell2.log: 34 = A11 baseline.

## Next / open (deferred hunks, all need other tracks' files)
- announcer_udp.rs mediator `sendto` raw signature (track B).
- port_forwarding.rs parts of DHT-UDP-B2/B3 and the utils_ev.rs guard `new`/`reset` as unsafe fn (track C).
- session.rs `alt_speed_mediator_` field is now unused by alt_speeds_ (left in place).
- TB17's session.rs commits are not yet on port. Track B must rebase over A19's session.rs hunks: the BUG-17 sessionId by value, the dht/lpd mediator fields removed, session.580-582 and 590.
- DHT-UDP-B7 (read-error log) is still untested. The GM rows for dht_test and lpd_test stay FFI-blocked.
- BUG-24 then BUG-25 (D-639) wait for torrent.rs and peer_mgr.rs.

## Gotchas
- Copying $MAIN/target/linux with `cp -c` hangs on dataless files: seed worktrees with `rsync -a` from another worktree's target instead.
- `cp -cR $MAIN/upstream/. <wt>/upstream/` copies the submodule's `.git` file, and then `git status` and `git diff` fail in that worktree. Use `git add <paths>` and `git diff --name-only`. devcheck then needs a scratch dir with upstream symlinked.
- miri.sh appends to target/linux-nightly/miri-results.tsv and miri-results-tb.tsv: move both aside before each run, or the summaries are cumulative.
- Deviation ids: check other tracks' branches before picking. TB17 holds session.560-569; A19 used 580-582 and 590.
- line-check needs every `//|` line exactly as upstream: workers must never edit `//|` lines when adapting tests. count-unsafe wants a `// SAFETY:` line directly above each `unsafe`, including `unsafe fn` (a `/// # Safety` doc does not count).
- The disk filled once mid-cell and stopped Docker (`orb start` restored it). Check for >= 20 GiB free first (D-640).
