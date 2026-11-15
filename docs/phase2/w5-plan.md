# Phase 2 Wave 5: P0 plan (reach analysis of the wave-5 tests)

Scope: the 21 wave-5 gtest files in `tests/libtransmission/` with LEDGER `translated=no`, the `tests/utils/run_transmission_show.cmake` driver, the 21 untranslated wave-5 modules (LEDGER wave 5 rows, `translated=no`), and the five stub files in `crates/libtransmission/src/stubs/`. Upstream is `upstream/` at tag 4.1.4 (commit `a6d907d9e`). Method: as in `docs/phase2/w4-plan.md`: fixtures from `upstream/tests/libtransmission/test-fixtures.h`, the upstream W5 bodies each test reaches (`upstream/libtransmission/`, `upstream/daemon/`, `upstream/utils/`), `#include` lines of the W5 modules, and the stub files. Decisions D-021, D-022, D-023, D-030, D-037, D-052, D-074 and D-020 apply. No cargo run; no file edited except this one.

Caveat on method: run-time reach is a static reading of the test body, the fixture `SetUp`/`TearDown` and the W5 functions those reach, checked by identifier greps and direct reads of the entry points. It is not a coverage run. Where a path could not be settled by reading (torrents-test, torrent-queue-test), the verdict says so and names the check the build-fix must make.

## Summary

- **Only 4 of the 21 test files can run before session.cc is real.** `makemeta-test` (no W5 reach), `announcer-test` (parse functions only, `announcer-http.cc`), `torrent-queue-test` and the `TorrentsTest` part of `torrents-test` (torrent.h/torrent.cc only). Placements in section 5.
- **Fifteen test files use a `SessionTest` fixture (117 pass-list cases) and cannot run before `rpc-server` is real (sub-wave 5f).** Every `SessionTest` `SetUp` calls `tr_sessionInit`, and the `tr_session` constructor builds a `tr_rpc_server` (`session.cc:2286`, `rpc-server.cc:970`). This is a fixture effect: several of these bodies run only W1-W4 code (platform, lpd, open-files, torrent-metainfo). The W3 handover table put most of them in 5e (a test batch placed before rpc-server exists). That placement is wrong; see A7.
- **`makemeta-test` is not a `SessionTest`.** D-052 and the LEDGER note on the `makemeta.cc` row say it is. The file says `class MakemetaTest : public SandboxedTest` (`makemeta-test.cc:34`). Its run-time reach is W2 code only. Amendment A2.
- **`announcer-udp-test` needs session.cc at run time**, through `tr_peerIdInit` (`session.cc:185`, six calls). It is 5d, not 5a. A3.
- **Stub plan:** the five stub files (333 items) go away one per sub-wave: `torrent_ctor` and `announcer_http` in 5a, `torrent` in 5c, `session` in 5d, `rpcimpl` in 5e. One new stub is needed, `stubs/rpc_server.rs`, created in 5d (session.cc calls it) and deleted in 5f. `stubs/` is empty after 5f. The programs add no stubs.
- **Pass list:** 617 keys = 367 (W1-W4, done) + 191 (W5 `libtransmission-test`) + 6 (W5 `ctest-script`, transmission-show) + 53 (`libtransmission-app-test`, out of scope per D-020). After W5: 564 keys in scope (558 + 6).
- **Sub-waves:** 18 slots (provisional list had 10): six module sub-waves 5a-5f, nine test sub-waves (5a-T, 5c-T, 5d-T1, 5d-T2, 5e-T, then 5g-5j), and three program sub-waves 5k-5m. Renumbering of the wip's provisional 5g-5j is in A10.

## 1. Run-time reach per W5 test

Fixture facts from `test-fixtures.h`: `TransmissionTest` (`:121`) only calls `tr_lib_init()` in `SetUpTestSuite`. `SandboxedTest` (`:194`) adds a sandbox directory. `SessionTest` (`:315`) `SetUp` (`:538-543`) calls `sessionInit` (`:320`), which calls `tr_sessionInit` (`:343`) and so reaches session.cc, the `tr_rpc_server` constructor, and the udp core. `TearDown` calls `tr_sessionClose` (`:531`). Helpers `zeroTorrentInit` (`:378`) and `torrentInitFromFile` (`:462`) reach `tr_ctorNew` (torrent-ctor.cc, 5a), `tr_torrentNew` (torrent.cc, 5c) and `tr_torrentVerify` (`:486`, torrent.cc).

Entry chain for every `SessionTest` test (session.cc line numbers):
`tr_sessionInit` (`:582`) → `initImpl` (`:754`) → `setSettings` (`:784`, calls `rpc_server_->load` at `:793`, `udp_core_` made at `:886`) → constructor (`:2286` makes `rpc_server_`). `tr_sessionLoadSettings` calls `tr_rpc_server::Settings{}.save()` (`:474`). `tr_sessionClose` → `closeImplPart1` (`:1428`, `rpc_server_.reset()` at `:1438`, `tr_torrentFreeInSessionThread` at `:1466`).

So `SessionTest` needs: session.cc (5d), rpc-server.cc (5f, constructor and `load`), torrent-ctor.cc (5a), torrent.cc (5c), tr-udp.cc (5a, `tr_udp_core` ctor at `tr-udp.cc:161`), resume.cc (5b, reached by any torrent creation: `tr_torrent::init` calls `tr_resume::load` at `torrent.cc:952`). Those are all W5 bodies. Earliest sub-wave for every `SessionTest` test: **5f**.

| Test file (LEDGER row) | Fixture (file:line; test-fixtures.h) | W5 upstream bodies reached at run time (file:line) | Earliest sub-wave (D-052) |
|---|---|---|---|
| announcer-test.cc | `using AnnouncerTest = TransmissionTest` (`:20`; `:121`) | `tr_announcerParseHttpAnnounceResponse` (`announcer-http.cc:325`), `tr_announcerParseHttpScrapeResponse` (`:566`). No session, no torrent. | **5a** (A1) |
| announcer-udp-test.cc | `AnnouncerUdpTest : TransmissionTest` (`:52`) | `tr_peerIdInit` (`session.cc:185`, six calls; test includes `session.h` at `:36`). Rest of the test is W4 (`announcer-udp.cc`). | **5d** (A3) |
| api-compat-test.cc | `using ApiCompatTest = TransmissionTest` (`:15`) | `canConvertRpc` (`:1205`) → `api-compat.cc:956` → `JsonRpc::Error::to_string` (`rpcimpl.cc:59`; stub item `Error::to_string`). D-052 cites the call from test line 444. The other two cases are W2 only. | **5e** (A5) |
| blocklist-test.cc | `BlocklistTest : SessionTest` (`:21`; `:315`) | `tr_sessionInit`, `tr_sessionReloadBlocklists` and blocklist (W3). Whole-file fixture effect. | **5f** (A7) |
| file-test.cc | `FileTest : SessionTest` (`:51`) | Body is W1 file code only. Fixture effect. | **5f** (A7) |
| handshake-test.cc | `HandshakeTest : SessionTest` (`:52`) | Handshake W4; `tr_torrent` members and session (fixture). | **5f** (A7) |
| lpd-test.cc | `using LpdTest = SessionTest` (`:31`) | `tr_lpd` (W3) and session (fixture). | **5f** (A7) |
| makemeta-test.cc | `MakemetaTest : SandboxedTest` (`:34`) | `tr_metainfo_builder` (`makemeta.cc`, W2), `tr_variant`, `tr_announce_list` (W2). No `tr_ctor`, `tr_torrent` or session call in the body (`session.h` include at `:20` is for the `TR_NAME` macro; compile-time only). | **5a** (A2; no W5 dependency) |
| move-test.cc | `IncompleteDirTest : SessionTest` (`:33-34`), `using MoveTest = SessionTest` (`:157`) | `tr_torrentSetLocation`, `tr_torrentRemove`, `tr_torrentFindFile` (torrent.cc, 5c), session. | **5f** (A7) |
| open-files-test.cc | `using OpenFilesTest = SessionTest` (`:27`) | `tr_open_files` (W3), session (fixture). | **5f** (A7) |
| platform-test.cc | `using PlatformTest = SessionTest` (`:22`) | `tr_getDefaultDownloadDir`, `tr_getDefaultConfigDir`, `tr_getWebClientDir` (platform.cc, W1). Fixture effect only. | **5f** (A7) |
| rename-test.cc | `RenameTest : SessionTest` (`:34`) | `tr_torrentRenamePath`, `tr_torrentFindFile` (torrent.cc, 5c), resume (5b), session. | **5f** (A7) |
| resume-test.cc | `ResumeTest : SessionTest` (`:152`) | `tr_torrentNew`, resume.cc (5b), torrent-ctor (5a), session. | **5f** (A7) |
| rpc-test.cc | `using RpcTest = SessionTest` (`:31`) | `tr_rpc_request_exec` and rpcimpl (5e), `tr_rpc_server` (5f), session. | **5f** (A7) |
| session-test.cc | `SessionTest` (`test-fixtures.h:315`; the test's own fixture) | Bodies call `tr_sessionInit` (`session-test.cc:320`, `:386`) and `tr_sessionClose` (`:327`, `:388`) directly, plus `tr_session_alt_speeds`, `tr_rpc_server`, `tr_sessionLoadTorrents`. | **5f** (A7) |
| settings-test.cc | `using SettingsTest = TransmissionTest` (`:25`) | `tr_session::Settings::load/save` (inline, `session.h:404-423`) and `fixup_to_preferred_transports` / `fixup_from_preferred_transports` (`session.cc:960`, `:940`, called from `load` at `session.h:412-416`). | **5d** (A4) |
| torrent-magnet-test.cc | `using TorrentMagnetTest = SessionTest` (`:20`) | `zeroTorrentMagnetInit` → `tr_torrentNew` (torrent.cc, 5c), session. | **5f** (A7) |
| torrent-metainfo-test.cc | `using TorrentMetainfoTest = SessionTest` (`:31`) | `tr_ctorNew` (torrent-ctor, 5a), session (fixture). Body is W2 metainfo. | **5f** (A7) |
| torrent-queue-test.cc | `struct TorrentQueueTest : SandboxedTest` (`:20`) | `std::make_unique<tr_torrent>` with the inline constructor `torrent.h:175`; queue members (`torrent.h:656-661`, inline) and tr_torrent_queue (W4). No session needed unless an inline member reached at `torrent.h:737` runs (see A6). | **5c** (A6) |
| torrent-test.cc | `using TorrentTest = SessionTest` (`:15`) | `tr_torrentUseSessionLimits`, `tr_torrentsQueueMove*` (torrent.cc, 5c), session. | **5f** (A7) |
| torrents-test.cc | `TorrentsTest` (`:23`): `TransmissionTest`. `TorrentsPieceSpanTest` (`:311`): `SessionTest` | `TorrentsTest` (lines 1-310): setters and getters on `tr_torrent` (`tr_torrentSetSpeedLimit_KBps` `torrent.cc:237`, `tr_torrentUseSessionLimits` `:267`, `tr_torrentSetRatioMode` `:288`, …), torrents (W4). `TorrentsPieceSpanTest` (lines 311-319): session. | Part A **5c** (A6); part B **5f** (A6/A7) |
| (driver) tests/utils/run_transmission_show.cmake | n/a (CTest script, 60 lines) | runs `transmission-show` (`utils/show.cc`, W5 program) on the assets. | **5l** (show.cc) |

Why `SessionTest` tests wait for 5f, with the chain: `SetUp` always runs; the constructor always builds `tr_rpc_server` (`session.cc:2286`). A stub in `rpc_server` would be reached on every `SetUp`, so the honest failure of D-022 would fire in every case. The `test_fixtures.rs` `SessionTest` path (`crates/libtransmission/src/tests/test_fixtures.rs:627-684` `sessionInit`, `:742` `zeroTorrentInit`, struct and `Fixture` impl at `:1098-1119`) is translated in full. Its `SetUp` calls `tr_sessionInit` and the other session and torrent functions, which are forward stubs in `stubs/session.rs` and `stubs/torrent.rs`; those panic with `forward stub:`. That is the "SessionTest pending stubs" note in the LEDGER `test_fixtures.h` row. It is cleared by 5d (session), 5c (torrent) and 5f (rpc-server). The `TransmissionTest`-only fixtures are unaffected.

## 2. Pass-list counts

Keys are `<prefix>:<Suite>.<case>` in `reference/pass-list.txt` (617 lines). Counts from `grep` on the suite name against the source. `TEST_F` and `TEST_P` count the definitions; `INSTANTIATE` multiplies `TEST_P`; `DISABLED_` cases do not appear in the pass list.

| Test file | Suite(s) in pass list | Defs (TEST_F/TEST_P) | INSTANTIATE values | DISABLED_ | Pass-list keys | Sub-wave |
|---|---|---|---|---|---|---|
| announcer-test.cc | AnnouncerTest | 7 | - | 0 | 7 | 5a-T |
| announcer-udp-test.cc | AnnouncerUdpTest | 13 | - | 0 | 13 | 5d-T2 |
| api-compat-test.cc | ApiCompatTest | 3 | - | 0 | 3 | 5e-T |
| blocklist-test.cc | BlocklistTest | 2 | - | 0 | 2 | 5j |
| file-test.cc | FileTest | 19 | - | 0 | 19 | 5g |
| handshake-test.cc | HandshakeTest | 6 | - | 0 | 6 | 5i |
| lpd-test.cc | LpdTest | 4 | - | 3 | 1 | 5j |
| makemeta-test.cc | MakemetaTest | 13 | - | 0 | 13 | 5a-T |
| move-test.cc | IncompleteDir/IncompleteDirTest (TEST_P), MoveTest | 1 + 1 | 3 | 0 | 4 | 5j |
| open-files-test.cc | OpenFilesTest | 10 | - | 0 | 10 | 5j |
| platform-test.cc | PlatformTest | 8 | - | 0 | 8 | 5j |
| rename-test.cc | RenameTest | 3 | - | 0 | 3 | 5i |
| resume-test.cc | ResumeTest | 13 | - | 0 | 13 | 5i |
| rpc-test.cc | RpcTest | 20 | - | 2 | 18 | 5h |
| session-test.cc | SessionTest | 12 | - | 0 | 12 | 5h |
| settings-test.cc | SettingsTest | 31 | - | 0 | 31 | 5d-T1 |
| torrent-magnet-test.cc | TorrentMagnetTest | 2 | - | 0 | 2 | 5j |
| torrent-metainfo-test.cc | TorrentMetainfoTest | 13 | - | 0 | 13 | 5j |
| torrent-queue-test.cc | TorrentQueueTest | 3 | - | 0 | 3 | 5c-T |
| torrent-test.cc | TorrentTest | 5 | - | 0 | 5 | 5j |
| torrents-test.cc | TorrentsTest (4, part A), TorrentsPieceSpanTest (1, part B) | 5 | - | 0 | 5 | 5c-T (4), 5j (1) |
| run_transmission_show.cmake | ctest-script:transmission-show-* | n/a | n/a | n/a | 6 | 5l |

Totals: W5 `libtransmission-test` keys **191** (21 files; 0 extra cases beyond the table); W5 `ctest-script` keys **6**.

Reconciliation of the 617-line pass list:

| Group | Keys | Source |
|---|---|---|
| `libtransmission-test`, W1-W4 suites | 367 | 558 total minus 191 W5 keys (matches W4 handover: 367 expected) |
| `libtransmission-test`, W5 suites | 191 | table above |
| `ctest-script`, W5 (transmission-show) | 6 | `run_transmission_show.cmake` |
| `libtransmission-app-test` | 53 | out of scope per D-020 (`libtransmission-app` not in PLAN §1); not counted for W5 |
| **Total** | **617** | |

Keys not yet covered after W4: 191 + 6 = **197**. In-scope target at W5 end: 558 + 6 = **564**. The 53 app-test keys are not W5 work; the W3 handover table did not list them either.

The W3 handover says about 10.0k test lines for W5. Measured: 10,031 lines across the 21 files plus 60 lines for the cmake driver.

## 3. Include and compile order of the W5 modules

Compile-time needs from `#include` lines and the names each module uses. "Stub" means a D-022 forward stub is needed at compile time (`stubs/session.rs`, `stubs/torrent.rs`, `stubs/torrent_ctor.rs`, `stubs/announcer_http.rs`, `stubs/rpcimpl.rs`, and the new `stubs/rpc_server.rs` of 5d). All other names are done (W1-W4).

| Module (upstream lines) | Sub-wave | W5 names needed at compile time (sub-wave; real or stub) |
|---|---|---|
| torrent-ctor.h/.cc (265 + 212) | 5a | `torrent.h` (5c; stub `torrent.rs`); `session` (5d; stub `session.rs`, `session->downloadDir()` etc. at `torrent-ctor.cc:14-19`) |
| tr-udp.cc (324) | 5a | `session.h` (5d; stub `session.rs`); `tr_udp_core` type is defined here, `session.rs:40-55` holds a stub copy until 5a |
| announcer-http.cc (680) | 5a | `session.h` (5d; stub, `session->fetch`); `announcer-common.h`, `peer-mgr.h` (W4 real) |
| resume.h/.cc (56 + 1126) | 5b | `torrent.h` (5c; stub `torrent.rs`; resume.h includes it); `session.h` (5d; stub); `torrent-ctor.h` (5a real) |
| torrent.h/.cc (1453 + 2718) | 5c | `session.h` (5d; stub); `resume.h` (5b real); `torrent-ctor.h` (5a real); `announcer.h`, `torrent-magnet.h`, `peer-mgr.h` (W4 real) |
| session.h/.cc (1509 + 2321) | 5d | `rpc-server.h` (5f; NEW stub `rpc_server.rs`); `tr_udp_core` (5a real); `torrent.h`, `torrent-ctor.h` (5c, 5a real); `announcer.h`, `torrents.h` (W4 real); blocklist, tr-dht, tr-lpd, tr-utp, cache, ip-cache (W3 real) |
| rpcimpl.h/.cc (55 + 2986) | 5e | `session.h` (5d real); `torrent.h` (5c real); `torrent-ctor.h` (5a real); `announcer.h`, `peer-mgr.h` (W4); `api-compat.h`, `net.h`, `web.h`, `web-utils.h` (W2-W3). No stub. |
| rpc-server.h/.cc (212 + 1045) | 5f | `rpcimpl.h` (5e real); `session.h` (5d real); `net.h`, `serializer.h`, `utils-ev.h`, `web-utils.h` (W1-W3). No stub. |
| daemon/daemon.h, daemon.cc, daemon-posix.cc (62 + 1144 + 195) | 5k | `transmission.h` re-exports (D-037) of session, torrent, torrent-ctor and rpc items, all real after 5f; `tr-getopt`, `watchdir`, `timer-ev`, `quark` (W1-W3). `daemon-posix.cc` needs only `daemon.h`. |
| utils/create.cc, edit.cc, show.cc (303, 412, 479) | 5l | W1-W2 (`makemeta.h`, `torrent-files.h`, `announce-list.h`, `variant`, `torrent-metainfo.h`); show also `web.h`, `web-utils.h` (W3, W2). No W5 name used at run time (A8). |
| utils/remote.cc (3650) | 5m | `rpcimpl.h` (5e real); `api-compat.h`, `variant`, `file`, `tr-getopt` (W1-W2). Run-time libtransmission names are W1-W2 only. |

Cycles. There is no header-level cycle: `torrent.h` includes `session.h`; `session.h` does not include `torrent.h` (it includes `torrents.h`, W4, which does not include `torrent.h`); `rpc-server.h` includes no session or torrent header. Item-level cycles exist, resolved by order plus one stub:

1. **torrent ↔ resume.** `resume.cc` names `tr_torrent` members; `torrent.cc` names resume functions. Resolved by 5b before 5c: resume compiles against the `torrent.rs` stub, torrent then uses the real resume.
2. **torrent ↔ session.** `torrent.cc` names session members (stub `session.rs` until 5d); `session.cc` names torrent (real from 5c). One-way after 5d.
3. **torrent-ctor ↔ session.** `tr_ctor::tr_ctor` calls `session->downloadDir()` and similar (`torrent-ctor.cc:14-19`); `session.cc` names `tr_ctor` items. Resolved: 5a (ctor real, session stub), then 5d (session real).
4. **session ↔ rpc-server.** `session.cc` holds `tr_rpc_server` by `unique_ptr` and calls 20 of its members (`session.cc` `rpc_server_->…`); `rpc-server.cc` names session. Resolved by a new 5d stub (`stubs/rpc_server.rs`), real rpc-server at 5f.
5. **session ↔ tr-udp.** `tr-udp.cc` names session (stub until 5d); `session.cc` names `tr_udp_core` (real at 5a, moved out of `session.rs`).
6. **session ↔ announcer-http.** `announcer-http.cc` names `session->fetch` (stub until 5d); `announcer.cc` (W4) reaches `tr_tracker_http_*` (stub until 5a). Resolved: 5a, then 5d.
7. **rpcimpl ↔ session and rpcimpl ↔ rpc-server.** One-way: rpcimpl names session (5d before 5e); rpc-server names rpcimpl (5e before 5f); rpcimpl names no rpc-server item.

Run-time dependencies of the programs (for the 5k-5m placement): `daemon.cc` calls `tr_sessionInit`, `tr_sessionLoadTorrents`, `tr_sessionSetRPCCallback`, `tr_torrentNew`, `tr_ctorNew`; its run-time reach is session (5d) plus rpc-server (5f, through `tr_sessionInit`). `daemon-posix.cc` uses only `tr_daemon`. `create`, `edit` and `show` use W1-W3 code at run time (makemeta, variant, torrent-metainfo, web). `remote` uses W1-W2 at run time; it compiles against `rpcimpl.h`.

## 4. Stubs per sub-wave

Start state (`crates/libtransmission/src/stubs/`, `scripts/count-stubs.sh`): five files, 333 `forward stub:` items: `session.rs` 158, `torrent.rs` 149, `torrent_ctor.rs` 21, `announcer_http.rs` 4, `rpcimpl.rs` 1. All five are declared in `lib.rs:496-508` with `#[path = "stubs/…"]`.

| Sub-wave | Stub files deleted | Items moved or created | Stub after sub-wave |
|---|---|---|---|
| start | - | - | 5 files, 333 items |
| 5a | `torrent_ctor.rs` (21), `announcer_http.rs` (4) | `tr_udp_core` (struct, `sendto`, members) moves out of `session.rs:40-55` into the real `tr_udp.rs`; `session.rs` re-points to it (`udp_core_` at `session.rs:34` keeps the name) | session ~156 + growth, torrent 149 + growth, rpcimpl 1 |
| 5b | none | resume names torrent and session members: `torrent.rs` and `session.rs` grow | unchanged + growth |
| 5c | `torrent.rs` (149 + growth) | session members named by torrent.cc: `session.rs` grows. Set `torrent_announcer` before `tr_announcerAddBytes` (W4 carry, R4g-3 C4). `tr_torrentPeersFree` box slice (D-097(i)). `tr_torrent::unique_lock` takes the D-081 raw receiver (`torrent.h:198`). | session ~158 + growth, rpcimpl 1 |
| 5d | `session.rs` (all, incl. `tr_udp_core` remnants) | NEW `rpc_server.rs` stub: `tr_rpc_server` struct, constructor, `Settings::save`, and the 20 members named by `session.cc` (`load`, `port`, `set_enabled`, `set_password`, `whitelist` …). Session `unique_lock` real body (DEV session.004; D-081 receiver for `set_global_address`). | rpc_server ~24, rpcimpl 1 |
| 5e | `rpcimpl.rs` (1) | none | rpc_server ~24 |
| 5f | `rpc_server.rs` (~24) | none; `lib.rs:496-508` `#[path]` entries and the `stubs/` directory removed | **0 files, 0 items** |
| 5g-5m | none | none expected | 0 |

Counts with "+ growth" are measured per sub-wave by the build-fix role (D-022/D-037 rule: each report lists stub items added and removed). The "~24" for `rpc_server` is an estimate from the `session.cc` member list. Phase 3 needs `scripts/count-stubs.sh` to report 0 files and 0 items: that holds only after 5f plus the removal of the `#[path]` entries.

W4 carry-overs assigned to W5 sub-waves (from `handover/phase-2-wave-4.md` "What Wave 5 needs"):

- `torrent_announcer` set before `tr_announcerAddBytes` runs: 5c (`torrent.cc` init).
- D-081 raw receivers for `set_global_address` and `unique_lock` (D-097(c), D-103 C2): 5c for `torrent.h:198`, 5d for session.
- D-097(i) `tr_torrentPeersFree` box slice with `setme_count`: 5c.
- DEV session.004 (`stubs/session.rs` `unique_lock`): 5d, deleted with the stub.
- D-102(c) `Option<Box<…>>` callbacks in announcer-http: 5a.
- D-089 raw-pointer `tr_peerMgrGetNextRequests` signature: W4 signature kept, no W5 change.

## 5. Proposed test placement and amendments

Placement rule: each test batch goes in the earliest sub-wave after which nothing it executes is a stub (D-052). Batches are at most about 1.5k test lines. The batch line totals sum to 10,031 (21 files). Test translation is by a test translator, never the module translator of the same sub-wave (D-073).

| Slot | Tests (test lines; pass-list cases) | Batch lines | Cases | Earliest |
|---|---|---|---|---|
| 5a (modules) | torrent-ctor, tr-udp, announcer-http (1.5k upstream) | - | - | - |
| 5a-T | announcer-test (309; 7), makemeta-test (294; 13) | 603 | 20 | 5a |
| 5b (module) | resume (1.2k upstream) | - | - | - |
| 5c (module) | torrent h/cc (4.2k upstream) | - | - | - |
| 5c-T | torrent-queue-test (181; 3), torrents-test part A lines 1-310 (4) | 491 | 7 | 5c |
| 5d (module) | session h/cc (3.8k upstream; new stub `rpc_server`) | - | - | - |
| 5d-T1 | settings-test (611; 31) | 611 | 31 | 5d |
| 5d-T2 | announcer-udp-test (1253; 13) | 1253 | 13 | 5d |
| 5e (module) | rpcimpl h/cc (3.0k upstream) | - | - | - |
| 5e-T | api-compat-test (1364; 3) | 1364 | 3 | 5e |
| 5f (module) | rpc-server h/cc (1.3k upstream; deletes `rpc_server` stub) | - | - | - |
| 5g | file-test (1394; 19) | 1394 | 19 | 5f |
| 5h | rpc-test (941; 18), session-test (484; 12) | 1425 | 30 | 5f |
| 5i | resume-test (472; 13), rename-test (497; 3), handshake-test (523; 6) | 1492 | 22 | 5f |
| 5j | blocklist (124; 2), lpd (221; 1), move (196; 4), open-files (207; 10), platform (128; 8), torrent-magnet (92; 2), torrent-metainfo (271; 13), torrent-test (150; 5), torrents-test part B (9; 1) | 1398 | 46 | 5f |
| 5k | daemon h/cc + daemon-posix (1.4k upstream) | - | - | 5f |
| 5l | utils create, edit, show (1.2k upstream) + run_transmission_show.cmake (60) | - | 6 ctest keys | after show (A8) |
| 5m | utils remote (3.65k upstream, about 9 parts at the 450-line rule) | - | - | 5e (A8) |

Check: 603 + 491 + 611 + 1253 + 1364 + 1394 + 1425 + 1492 + 1398 = 10,031 (= the 21 files). Cases: 20 + 7 + 31 + 13 + 3 + 19 + 30 + 22 + 46 = 191.

Test batch sizes at the 1.5k limit: 5i (1492) is closest. Part counts for module sub-waves follow the W4 rule (≤ ~450 upstream lines per translator task); the exact cuts are the P0S task's (`docs/phase2/w5-splits.md`).

Amendments for the COORD (A1-A11):

- **A1. `announcer-test` → 5a-T.** Its W5 reach is the two parse functions (`announcer-http.cc:325`, `:566`) only. Earlier placement than the W4 plan and the wip (5e). LEDGER wave stays 5.
- **A2. `makemeta-test`: D-052 premise corrected, placed 5a-T.** `MakemetaTest` is `SandboxedTest` (`makemeta-test.cc:34`), not `SessionTest`. Its reach is W2 code only. The LEDGER note on the `makemeta.cc` and `makemeta.h` rows (wave 2, "no (makemeta-test is W5, D-052)") rests on the wrong premise and should be corrected. Wave 2 is closed, so the test runs in W5 (5a-T) as a no-dependency batch.
- **A3. `announcer-udp-test` → 5d-T2 (not 5a).** It calls `tr_peerIdInit` (`session.cc:185`) at run time (six calls). Its compile needs `session.h` (stub until 5d), which is consistent with the placement.
- **A4. `settings-test` → 5d-T1.** `Settings::load` and `Settings::save` (inline, `session.h:404-423`) call `fixup_to_preferred_transports` and `fixup_from_preferred_transports` (`session.cc:960`, `:940`).
- **A5. `api-compat-test` → 5e-T (confirms D-052).** `canConvertRpc` reaches `rpcimpl.cc:59` through `api-compat.cc:956`.
- **A6. `torrent-queue-test` and `torrents-test` part A → 5c-T; `torrents-test` split.** `torrents-test.cc` is split at line 310 (before the `TorrentsPieceSpanTest` declaration at `:311`): part A (`TorrentsTest`, lines 1-310, `TransmissionTest`) goes to 5c-T; part B (`TorrentsPieceSpanTest`, lines 311-319, `SessionTest`) goes to 5j. Caveat for both: `tr_torrent` members that call `session->` (`torrent.h:198` `unique_lock`, `:583-598` file paths, `:673-737` session queries) must not run on session-less torrents, which is how these tests build them (`std::make_unique<tr_torrent>`). The 5c build-fix must check the run path of each case; a case that reaches one moves to 5d-T1.
- **A7. Fifteen `SessionTest`-fixture files (117 cases) → 5g-5j, not 5e-5f.** The W3 table placed ten of them in 5e and four in 5f. All run `SetUp` → `tr_sessionInit` → session.cc → `tr_rpc_server` (`session.cc:2286`), so 5f is the earliest. This includes the fixture-only files (platform, lpd, open-files, torrent-metainfo, torrent-magnet, torrent-test, move, blocklist, file, handshake, rename, resume, rpc, session). Their bodies are W1-W4 code, but the fixture is fixed upstream; only the fixture decides this. The four batches (5g-5j) are needed because the sum is about 5.7k lines.
- **A8. Programs.** `daemon` (5k) after 5f: its run path is `tr_sessionInit` and the RPC server. `utils create`, `edit`, `show` and the cmake driver (5l) have no W5 name in their run path (identifier check: `tr_makeMetaInfo`, `variant`, `torrent-metainfo`, `tr_web`, `tr_getopt`), so they may run earlier, right after 5a, if the COORD wants the programs off the tail; the plan keeps them in 5l (provisional order). `utils remote` (5m) compiles against `rpcimpl.h`, so it waits for 5e; its run path is W1-W2 only.
- **A9. New forward stub `stubs/rpc_server.rs` in 5d, deleted in 5f.** Not in the W4 list. It holds the `tr_rpc_server` items that `session.cc` names (about 24 items). Covered by D-022/D-037, and it is the only stub created in W5.
- **A10. Sub-wave letters.** The wip's provisional 5g/5h (test batches), 5i (programs) and 5j (remote) become: test batches 5a-T, 5c-T, 5d-T1, 5d-T2, 5e-T, 5g-5j (SessionTest needs four batches of at most 1.5k test lines, not two); programs 5k (daemon), 5l (create/edit/show + cmake), 5m (remote).
- **A11. Stub order matches the module order.** The provisional order 5a-5f is confirmed: 5a torrent-ctor, tr-udp, announcer-http; 5b resume; 5c torrent; 5d session; 5e rpcimpl; 5f rpc-server. The cycles in section 3 need that exact order (resume before torrent, session before rpcimpl, rpcimpl before rpc-server). No reordering.

Handover notes:

- Verdicts for the COORD: `announcer-test` → 5a-T; `makemeta-test` → 5a-T (premise corrected, A2); `torrent-queue-test` and `torrents-test` part A → 5c-T; `settings-test` → 5d-T1; `announcer-udp-test` → 5d-T2; `api-compat-test` → 5e-T; the other 15 files (117 cases) → 5g-5j; daemon → 5k, create/edit/show/cmake → 5l, remote → 5m.
- LEDGER edits for the COORD: `makemeta.cc` and `makemeta.h` note (A2); `torrents-test.cc` split note (A6); `tests/libtransmission/test-fixtures.h` note (`SessionTest pending stubs`) clears at 5f.
- Each sub-wave build-fix lists the stub items it added and removed (D-022/D-037). The stub count after 5f must be 0 files and 0 items.
- The W3 handover's test batch table (5e and 5f) is superseded by section 5; its batch 5e included ten `SessionTest` files (blocklist, open-files, lpd, file, platform, move, rename, torrent-metainfo, torrent-magnet, torrent-test) that need rpc-server.
