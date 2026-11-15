# Phase 2 Wave 4 handover (core protocol)

Branch `port`. Start a1676d8 (W3 closed), end at the commit that adds this file. Decisions D-073 to D-103. Per-task log: `handover/phase-2-wave-4-wip.md`. Plan: `docs/phase2/w4-plan.md` (D-074), briefs `docs/phase2/w4-briefs.md` plus the per-sub-wave common briefs in `docs/phase2/w4-notes/T4*-common.md` and `docs/phase2/w4-reviews/R4*-common.md`.

## Exit criterion: met

Wave 4 exit = every wave-4 module and test line-checked, compiling, passing its translated tests, and reviewed; each sub-wave closed in turn (OPERATING_RULES "Sub-waves"). All seven sub-waves are closed:

| Sub-wave | Modules / tests | Closed | Final verification |
|---|---|---|---|
| 4a | session_id, stats, session_alt_speeds, torrent_queue, torrents, completion; completion-test, session-alt-speeds-test | D-077 | VR4a |
| 4b | peer_io, webseed | D-082 | VR4b-3 |
| 4c | handshake, torrent_magnet | D-086 | VR4c-2 |
| 4d | peer_msgs | D-090 | VR4d-2, VR4d-3 |
| 4e | peer_mgr_wishlist; peer-mgr-wishlist-test | D-094 | VR4e |
| 4f | peer_mgr; net-test, tr-peer-info-test | D-099 | VR4f, VR4f-2 |
| 4g | announcer_common, announcer, announcer_udp | D-103 | VR4g |

Pipeline per sub-wave: translators (parts of ≤ ~450 upstream lines, COORD reassembly + line-check, D-051) → test translators (different agents) → build-fix → reviews → review-fix (sonnet for aliasing) → verification + evidence → LEDGER, wip, commit.

## Evidence (final, VR4g 8c5070f; logs `ci-logs/*-p2w4-4g-final.log`)

- `scripts/ci.sh` equivalent (`ci-inner.sh` in target/linux2, D-092): **CI PASSED** (fmt, build, clippy `-D warnings`, tests, line-check, count-unsafe).
- `cargo test --workspace`: **544 passed / 0 failed / 9 ignored** (W3 end: 421/0/9).
- `tools/pass-compare` vs `reference/pass-list.txt`: **367 expected / 367 passed / 0 failed / 0 missing**, 7 extra. Wave 4 added 74 pass-list cases: CompletionTest 16, SessionAltSpeedsTest 3, PeerMgrWishlistTest 41, NetTest 31, PeerInfoTest 2 (the 7 AnnouncerTest cases were re-waved to W5, D-074 A1).
- `scripts/count-unsafe.sh`: unsafe 2521 / SAFETY 2510 / MISSING 0.
- `scripts/count-stubs.sh`: 5 stub files / 333 forward-stub items.
- LEDGER: all 38 wave-4 rows (32 module rows incl. the P1 peer-mse rows, 6 test rows incl. the P1 crypto-test) are reviewed = `yes`; announcer-test moved to wave 5 (D-074).

## Stubs

Superseded and deleted in W4: `stubs/torrents.rs` (4a), `stubs/peer_io.rs` (4b), `stubs/torrent_magnet.rs` (4c), `stubs/peer_mgr.rs` (4f), `stubs/announcer.rs` (created 4f, deleted 4g).

Remaining (`crates/libtransmission/src/stubs/`): `session.rs`, `torrent.rs`, `torrent_ctor.rs`, `rpcimpl.rs` (all W5), `announcer_http.rs` (`tr_tracker_http_announce/scrape`, created 4g, superseded in 5a). Every W4 stub group has a `compile` DEV row and tags (D-098(4)). Stub items reachable from W4 code at run time but not by any scheduled test (D-022 honest failure): `tr_session::uploadSlotsPerTorrent`, `blocklist`, `set_global_address`, `tr_torrent::peer_limit`, `torrent_announcer`, the `tr_tracker_http_*` pair, and others listed in VR4f/R4f-4 K3 and R4g-3 C4.

## Open issues and carried items

- **Hung container / D-092:** builds and evidence since BF4e use `target/linux2` and `cargo2.lock` with `timeout 1500` on every test command. At COORD3's last check (`docker ps`) container e4f761f48c61 was no longer listed; W5 may verify and return to target/linux, or keep linux2.
- **Phase 4 Miri list** (Stacked Borrows, non-re-entrant or latent): D-077 residuals (tr_rand_obj POD, session_alt_speeds outer frames); 4b R-P1, RS-3 (log.rs); D-097(h) (`rebuild_webseeds` user data, `Wishlist::new(&mut self.wishlist_mediator)`); D-102(k) / R4g-1 C5 (`Box<Self>` retag in announcer ctors); D-103 (`&mut dyn tr_announcer_udp` receivers, `maybe_send_request`, request-level `&mut self` in announcer_udp).
- **W5 must:** set `tr_torrent::torrent_announcer` before `tr_announcerAddBytes` runs (R4g-3 C4); give `tr_session::set_global_address` and the session/torrent `unique_lock` the D-081 raw receiver (D-097(c), D-103 C2); rebuild the `tr_peerMgrPeerStats` box slice in `tr_torrentPeersFree` with `setme_count` (D-097(i)); supersede `stubs/session.rs` `unique_lock` real body (DEV session.004, D-098(1)); keep `tr_scrape_response_func`/`tr_announce_response_func` as `Option<Box<…>>` in announcer-http (D-102(c)); the D-089 raw-pointer `tr_peerMgrGetNextRequests` signature is used by webseed and peer_msgs.
- **DEVIATIONS.md:** ~50 active pre-W4 DEV rows have no code tag (list in `docs/phase2/w4-reviews/RF4g-2-applied.md`); inert WITHDRAWN rows still name deleted part files (append-only). For the Phase 3 end-to-end review. RF4g-2 re-anchored 521 DEV and 6 UB locators project-wide (VR4g spot-checked 20+).
- **Rulebook 1.5 candidates** (not folded in; RULEBOOK changes are the orchestrator's): D-084, D-097(f)/(i) (R4.10 single `}`, R4.15 in-place transform, R4.16 `x__p`, function-local `static constexpr` as `let`), D-102(f)/(g)/(k) (TR_ASSERT on reference parameters, range-for needing a sibling borrow, cross-module virtual body forwarder, local reference alias tag), the `std::partial_sort` form of D-097(e). `shim::AsyncFuture::is_ready` was added with a COORD approval (D-102(i)).
- **Harness behaviour:** several haiku reviewers' harnesses refused to write report files; the COORD stored their replies (R4a-1, R4f-4, R4g-1..3). Some haiku workers used a model-specific commit trailer (D-076, D-085, D-096); history was not rewritten.

## What Wave 5 needs

- Sub-wave split as proposed in `handover/phase-2-wave-3.md` ("Wave 5", 5a-5f), amended: announcer-test joins 5e after 5a (D-074 A1); refine every translator task to ≤ ~450 upstream lines (W4 lesson: haiku costs ~250-330k tokens per 350-450-line part; never bundle more); split torrent (4.2k), session (3.8k), rpcimpl (3.0k) into ~9, ~9 and ~7 parts; run header and class-body parts first (D-090); plan review-fix on sonnet/low for the callback-heavy files (session, torrent, rpc-server, announcer-http); expect 3-4 reviewers per 3k+-line file.
- A P0 reach analysis like `docs/phase2/w4-plan.md` for the W5 tests (blocklist, open-files, lpd, handshake, announcer, announcer-udp and the session/torrent/rpc tests) against the stubs that remain; Phase 3 needs zero stubs.
- W5 remaining scope (LEDGER wave 5, not translated): 43 rows, ~21.3k module lines (session, torrent, torrent-ctor, resume, tr-udp, announcer-http, rpcimpl, rpc-server, daemon, utils create/edit/remote/show) and ~10.0k test lines.
- Worker briefs should keep: explicit `model` (haiku default), foreground-only builds with `timeout`, pathspec commits with the project trailer, "report file required, else full report in the final reply", DEV id ranges per task, and no sub-agent spawning by workers.
