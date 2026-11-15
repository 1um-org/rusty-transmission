# Phase 2 Wave 5 WIP (COORD)

Read OPERATING_RULES.md, `handover/coord-brief-wave-5.md`, this file, handover/phase-2-wave-4.md ("What Wave 5 needs"), handover/phase-2-wave-3.md ("Wave 5" split), PLAN.md §3/§4/§5, DECISIONS.md D-073.., docs/phase2/w5-briefs.md (once written). Branch `port`. Wave 5 only (last wave); do not start Phase 3. Start state: b4591e7 (W4 closed); brief committed 48dccc6.

## Scope
LEDGER rows not translated (43 rows, 31.3k upstream lines): modules torrent-ctor, tr-udp, announcer-http, resume, torrent (.h 1453 + .cc 2718), session (.h 1509 + .cc 2321), rpcimpl (.h 55 + .cc 2986), rpc-server (.h 212 + .cc 1045), daemon (.h/.cc/-posix), utils create/edit/show/remote (remote 3650); 20 tests (announcer, announcer-udp, api-compat, blocklist, file, handshake, lpd, makemeta, move, open-files, platform, rename, resume, rpc, session, settings, torrent-magnet, torrent-metainfo, torrent-queue, torrent, torrents) + `tests/utils/run_transmission_show.cmake`.
Absorbed deferrals: all tests moved to W5 by D-023/D-052/D-069/D-074 (announcer-test, api-compat-test, blocklist/open-files/lpd, makemeta, torrent-metainfo, torrent-queue, torrents); `test_fixtures.rs` SessionTest path; 5 stub files / 333 forward-stub items (session 158, torrent 149, torrent_ctor 21, announcer_http 4, rpcimpl 1) must all be gone at wave end (Phase 3 needs zero stubs); W4 "W5 must" items (handover/phase-2-wave-4.md: torrent_announcer before tr_announcerAddBytes, D-081 raw receivers for set_global_address/unique_lock, D-097(i) tr_torrentPeersFree box slice, DEV session.004, D-102(c) Option<Box> callbacks, D-089 signature); LEDGER stale row: net.cc/.h tests_pass (net-test passed in 4f).

## Plan (provisional until P0 lands; final split recorded below as D-105)
Pipeline per sub-wave as W4 (D-073): T (parts ≤ ~450 upstream lines, header/class-body parts first, D-090) → COORD reassembly + line-check (D-051) → TT (different agents) → BF → R (3-4 reviewers per 3k+ file) → RF (sonnet/low for callback-heavy files: session, torrent, rpc-server, announcer-http) → VR + evidence → LEDGER → wip → commit.
Provisional order (handover/phase-2-wave-3.md amended): 5a torrent-ctor, tr-udp, announcer-http (+announcer-test) · 5b resume · 5c torrent · 5d session · 5e rpcimpl · 5f rpc-server · 5g/5h test batches · 5i programs (daemon, create, edit, show, run_transmission_show) · 5j remote. Tests are placed by P0 at the earliest sub-wave after which nothing they execute is a stub (D-052).

## Workstreams
| ID | Task | Model | Status | Output |
|---|---|---|---|---|
| ENV | check hung container e4f761f48c61, cargo.lock / cargo2.lock, target/linux usability | haiku/low | in flight | docs/phase2/w5-build/ENV.md |
| P0 | W5 reach analysis: tests vs modules/stubs, pass-list counts, include order, stubs per sub-wave | haiku/low | in flight | docs/phase2/w5-plan.md |
| P0S | split points (≤ ~450 lines) for the libtransmission W5 modules | haiku/low | in flight | docs/phase2/w5-splits.md |

## Sub-wave status
(none closed yet)

## Lessons carried from W4
- haiku ~250-330k tokens per 350-450-line part; never bundle more. Run header/class-body parts first (D-090). Plan RF on sonnet/low for callback-heavy files (D-075(e)). Briefs: explicit `model`, foreground only, `timeout` on every test command, pathspec commits with the project trailer (D-096), report file required else full report in the reply, DEV id ranges per task, no sub-agent spawning by workers.
