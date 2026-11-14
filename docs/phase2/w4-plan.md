# Phase 2 Wave 4: P0 plan (reach analysis of the wave-4 tests)

Scope: the six wave-4 gtest files in `tests/libtransmission/` (LEDGER `tests/...` rows with wave 4), the 16 wave-4 modules (LEDGER wave 4 rows not done; `peer-mse` excluded, it is done), and the sub-wave order 4a..4g proposed in `handover/phase-2-wave-3.md` ("Proposed sub-wave split"). Upstream is `upstream/` at tag 4.1.4 (commit `a6d907d9e`). Method: the same as `docs/phase2/w3-plan.md`: read each test's fixture and the upstream bodies it reaches (`upstream/libtransmission/`), the `#include` graph of the wave-4 modules, and the existing forward stubs in `crates/libtransmission/src/stubs/`. Wave status from `LEDGER.csv`, decisions D-021, D-022, D-023, D-052, D-060, D-073. No cargo run; no file edited besides this one.

Summary:
- **Five of six tests are schedulable in wave 4**: `completion-test` (4a), `session-alt-speeds-test` (4a), `peer-mgr-wishlist-test` (4e), `net-test` (4f, moved from 4g), `tr-peer-info-test` (4f).
- **`announcer-test` is RE-WAVE to W5.** It executes `tr_announcerParseHttpAnnounceResponse` and `tr_announcerParseHttpScrapeResponse`, which are defined in `announcer-http.cc` (wave 5, sub-wave 5a). Pulling `announcer-http` forward was rejected (see section 1).
- **The 4a..4g order holds** (each sub-wave needs only earlier sub-waves, done waves, or forward stubs), with amendments A1-A6 in section 3. Recorded for the COORD as D-074.
- Stub consequence: the `session` and `torrent` stubs are opaque today and wave-4 modules name about 27 distinct session members and about 50 distinct torrent members at compile time. No wave-4 test runs any of them (section 1), so this is compile-time stub growth, not a test risk.

## 1. Run-time reach per test

Fixture: all six use `libtransmission::test::TransmissionTest` (`test-fixtures.h`), which runs `tr_lib_init()` (`utils.cc:794`; W1 and W2 code only, as in W3). None uses `SessionTest` (`test-fixtures.h:315`). Each test's run-time path is listed below. "Stub at run time" means a W5 or W4-later body would execute; none of the five schedulable tests reaches one.

| Test file | Fixture (file:line) | Upstream functions executed (file:line) | Module(s), sub-wave | Verdict |
|---|---|---|---|---|
| announcer-test.cc | `TransmissionTest` (`announcer-test.cc:20`) | `tr_announcerParseHttpAnnounceResponse` (4 uses) and `tr_announcerParseHttpScrapeResponse` (3 uses): bodies at `announcer-http.cc:325` and `announcer-http.cc:566`; declared at `announcer-common.h:36,38` | `announcer-http` (W5, 5a, 680 lines, no stub yet) | **RE-WAVE to W5** (D-052 rule: executes a W5 body at run time). Schedule in the W5 test batch 1 (5e) after 5a. |
| completion-test.cc | `TransmissionTest` (`completion-test.cc:21`) | `tr_completion` predicate constructor (`completion.h:32`, used by the test's `TestTorrent::makeCompletion`, `completion-test.cc:30`) and its member functions in `completion.cc`. The torrent constructor `completion.cc:20-23` is not called. | `completion` (4a) | **SCHEDULE 4a** |
| net-test.cc | `TransmissionTest` (`net-test.cc:25`) | `tr_pex::from_compact_ipv4` and `from_compact_ipv6` (`peer-mgr.cc:1493`, `:1516`; declared `peer-mgr.h:621-630`); `tr_pex::to_compact` (`peer-mgr.h:606`, inline); `tr_address`, `tr_socket_address`, `tr_port` (`net.h`/`net.cc`, W2) | `peer-mgr` (4f); test includes `peer-mgr.h` at compile time | **SCHEDULE 4f** (amended from 4g). Its latest dependency is `peer-mgr` (D-023 rule), so it closes with 4f. |
| peer-mgr-wishlist-test.cc | `TransmissionTest` plus `PeerMgrWishlistTest::MockMediator` (`:21-24`) | `Wishlist` in full (`peer-mgr-wishlist.cc`, 651 lines, no tr_torrent body is called); `libtransmission::SimpleObservable` (`observable.h`, W1); `tr_salt_shaker`, `tr_rand_int` (`crypto-utils.h`, `utils.h`, W1) | `peer-mgr-wishlist` (4e) | **SCHEDULE 4e** |
| session-alt-speeds-test.cc | `TransmissionTest` plus `MockMediator` (`:17-22`) | `tr_session_alt_speeds` methods, `session-alt-speeds.cc` (92 lines, whole); `serializer`, `variant` (W2) | `session-alt-speeds` (4a) | **SCHEDULE 4a** |
| tr-peer-info-test.cc | `TransmissionTest` (`:22`) | `tr_peer_info::merge` (`peer-mgr.cc:138-257`); `update_canonical_priority` (`peer-mgr.cc:258`), reached from the inline `tr_peer_info` members (`peer-mgr.h:79`, `:137`, `:501`); `destroy_handshake` (`peer-mgr.h:292`) on `std::unique_ptr<tr_handshake>` (`peer-mgr.h:590`; `handshake.cc`, 4c). `tr_crc32c` (W1). | `peer-mgr` (4f), `handshake` (4c) | **SCHEDULE 4f** |

Why announcer-test is not pulled forward: `announcer-http.cc` (680 lines) has no other wave-4 consumer. Pulling it into 4g would add about 680 lines to the largest sub-wave (about 3.8k), move a W5 module into W4 only for seven parse cases, and make 5a smaller for no reason. D-052's pull-forward (`net`) was justified by many consumers across W2; this one is not. Re-waving costs nothing. The LEDGER `wave` for `announcer-test.cc` moves 4 to 5 (COORD edits LEDGER).

## 2. Pass-list counts

`reference/pass-list.txt` keys are `libtransmission-test:<Suite>.<case>`. Counts from `grep` on the suite names, compared with `TEST_F` lines in each file (no `TEST_P`, no `INSTANTIATE_`, no `DISABLED_` in any of the six):

| Test file | Suite | Pass-list cases | Defined (`TEST_F`) | DISABLED_ | Sub-wave |
|---|---|---|---|---|---|
| announcer-test.cc | `AnnouncerTest` | 7 | 7 | 0 | W5 (re-waved) |
| completion-test.cc | `CompletionTest` | 16 | 16 | 0 | 4a |
| net-test.cc | `NetTest` | 31 | 31 | 0 | 4f |
| peer-mgr-wishlist-test.cc | `PeerMgrWishlistTest` | 41 | 41 | 0 | 4e |
| session-alt-speeds-test.cc | `SessionAltSpeedsTest` | 3 | 3 | 0 | 4a |
| tr-peer-info-test.cc | `PeerInfoTest` | 2 | 2 | 0 | 4f |
| **Total** | | **100** | **100** | **0** | 93 in W4, 7 to W5 |

Defined and pass-list sets match exactly for all six suites: no defined case is missing from the pass list and no pass-list key in these suites is absent from the source. `AnnouncerUdpTest` cases also appear in the pass list; they belong to `announcer-udp-test.cc` (LEDGER wave 5, 5f), not to this set.

## 3. Include graph and sub-wave order

Compile-time wave-4 needs (`#include` and named items), per module. "stub" means a forward stub is needed at compile time (D-022). W1/W2/W3 names are done and not listed.

| Module (LEDGER rs) | Sub-wave | Wave-4 compile needs | Later-wave names (stub status) |
|---|---|---|---|
| session-id.h/.cc | 4a | none | none |
| stats.h/.cc | 4a | none | none |
| session-alt-speeds.h/.cc | 4a | none | none |
| torrent-queue.h/.cc | 4a | none | `tr_torrent` type, torrent-queue functions (`torrent.rs` has them) |
| torrents.h/.cc | 4a | none | `tor->id`, `obfuscated_hash_equals` on `tr_torrent` (torrent stub grows); `stubs/torrents.rs` exists and is superseded |
| completion.h/.cc | 4a | none | `tr_torrent::piece_is_wanted` (torrent stub grows); no test runs it |
| peer-io.h/.cc | 4b | bandwidth, peer-socket, peer-mse (done) | `session` members `preferred_transports`, `timerMaker`, `unique_lock`, `utp_context` (session stub grows); `stubs/peer_io.rs` exists and is superseded |
| webseed.h/.cc | 4b | peer-common (W3), web (W3), cache (W3); **`peer-mgr.h` (4f)** | `tr_peerMgrGetNextRequests` (peer_mgr stub, new item); session `cache`, `fetch`, `timerMaker`; `tr_torrentFindFromId` (exists) |
| handshake.h/.cc | 4c | peer-io.h (4b), peer-mse (done), clients (W2) | `tor->timer_maker` (torrent stub grows) |
| torrent-magnet.h/.cc | 4c | torrent-metainfo (W2) | `tor->magnet`, `on_have_all_metainfo`; session `queue_session_thread`; `stubs/torrent_magnet.rs` exists and is superseded |
| peer-msgs.h | 4d | peer-common, net (done) | none |
| peer-msgs.cc | 4d | peer-io.h (4b), torrent-magnet.h (4c), cache (W3), **`peer-mgr.h` (4f)** | `tr_peerMgrAddPex`, `tr_peerMgrGetPeers`, `tr_peerMgrGetNextRequests`, `tr_peer_info` (peer_mgr stub, new items); session 11 members (`active_speed_limit`, `advertisedPeerPort`, `allowsDHT`, `bind_address`, `cache`, `encryptionMode`, `global_address`, `maybe_add_dht_node`, `reqq`, `timerMaker`, `udpPort`) |
| peer-mgr-wishlist.h/.cc | 4e | observable, utils, crypto-utils, bitfield (W1) | `tr_torrent` as an opaque pointer only (`torrent.rs` exists) |
| peer-mgr.h | 4f | handshake.h (4c), blocklist (W3), net, variant | none beyond the above |
| peer-mgr.cc | 4f | peer-mgr.h, announcer.h (4g), webseed.h (4b), peer-msgs.h (4d), peer-io.h (4b), torrent-magnet.h (4c), torrents.h (4a), peer-mgr-wishlist.h (4e), handshake.h (4c) | `tr_announcerAddBytes`, `TR_ANN_UP/DOWN/CORRUPT` (announcer.h:98-103; **new announcer stub**); session 12 members (`add_downloaded`, `add_uploaded`, `advertisedPeerPort`, `blocklist`, `encryptionMode`, `global_address`, `peerLimit`, `timerMaker`, `top_bandwidth_`, `torrents`, `unique_lock`, `uploadSlotsPerTorrent`); about 40 `tor->` members |
| announcer-common.h | 4g | peer-mgr.h (4f), announcer.h (same sub-wave, header first), net, utils | declares `tr_tracker_http_*` and `tr_announcerParse*` (lines 32-38) without a W4 caller: no stub needed in W4 |
| announcer.h | 4g | peer-mgr.h (4f) | `tr_torrent_announcer` (own) |
| announcer.cc | 4g | announcer-common.h, announcer.h, announce-list (W2), web-utils (W2) | `tr_tracker_http_announce`, `tr_tracker_http_scrape` (**new announcer_http stub**); session 7 members (`advertisedPeerPort`, `announcer_`, `defaultTrackers`, `set_global_address`, `shouldScrapePausedTorrents`, `torrents`, `unique_lock`); 14 `tor->` members |
| announcer-udp.cc | 4g | announcer.h, announcer-common.h, peer-mgr.h (4f), net, web-utils (W2), tr-buffer, tr-strbuf | none |

Order check, sub-wave by sub-wave. Each one depends only on earlier sub-waves, done waves, or stubs:
- **4a** (session-id, stats, session-alt-speeds, torrent-queue, torrents, completion): no wave-4 dependency. Stubs: `torrent`, `session` (members only).
- **4b** (peer-io, webseed): peer-io needs no wave-4 module; webseed needs `peer-mgr.h`, which is 4f, so it compiles against a **peer_mgr stub** for `tr_peerMgrGetNextRequests`. Allowed by D-022. Not moved.
- **4c** (handshake, torrent-magnet): needs peer-io (4b). Done after 4b.
- **4d** (peer-msgs): needs peer-io (4b), torrent-magnet (4c), and `peer-mgr.h` (4f), which compiles against the **peer_mgr stub** (`tr_peerMgrAddPex`, `tr_peerMgrGetPeers`, `tr_peerMgrGetNextRequests`, `tr_peer_info`). Allowed by D-022. No wave-4 test runs peer-msgs (there is no upstream peer-msgs test; `tests/libtransmission/peer-msgs-test.cc` is a W1 placeholder, `PeerMsgs.placeholder`). Not moved.
- **4e** (peer-mgr-wishlist): no wave-4 dependency. Test `peer-mgr-wishlist-test` runs here.
- **4f** (peer-mgr): needs handshake (4c), peer-io (4b), peer-msgs.h (4d), torrent-magnet.h (4c), torrents.h (4a), webseed.h (4b), peer-mgr-wishlist.h (4e). Needs `announcer.h` (4g) for `tr_announcerAddBytes` and `TR_ANN_*`, which compiles against a **new announcer stub**, superseded in 4g. Tests `net-test` and `tr-peer-info-test` run here.
- **4g** (announcer-common.h, announcer.h, announcer.cc, announcer-udp.cc): needs peer-mgr.h (4f). `announcer.cc` names `tr_tracker_http_announce/scrape` (W5), which needs a **new announcer_http stub**. No wave-4 test runs here.

Amendments (for the COORD's D-074):
- **A1.** `announcer-test` removed from wave 4 and re-waved to W5 (see section 1). The W5 test batch 1 (5e) takes it after 5a.
- **A2.** `net-test` moves from 4g to 4f (its latest dependency is `peer-mgr`; D-023 rule). 4g keeps announcer only.
- **A3.** `peer-msgs` (4d) becomes four translator tasks (header + three `.cc` parts), not two.
- **A4.** `peer-mgr` (4f) becomes five translator tasks (header + four `.cc` parts), not two or three.
- **A5.** `announcer` (4g) becomes three `.cc` parts (not two). `announcer-udp.cc` (912 lines) becomes two parts; it is above the 870-line size haiku proved (D-053), so one task would need sonnet.
- **A6.** Stubs, not reordering, resolve the compile-time forward references (webseed to peer-mgr, peer-msgs to peer-mgr, peer-mgr to announcer). Each is an allowed D-022 forward stub.

Sub-wave sizes after amendments (upstream lines, header + source): 4a about 1.6k (6 modules, tests `session-alt-speeds-test` 151 and `completion-test` 508); 4b about 1.8k; 4c about 1.7k; 4d about 2.4k (4 tasks); 4e about 0.74k plus `peer-mgr-wishlist-test` (2,625 lines, four test parts); 4f about 3.6k (5 tasks) plus `net-test` (977, one task) and `tr-peer-info-test` (161); 4g about 3.2k (7 tasks).

## 4. Split points

Parts follow the ≤ ~800-line bound from the brief. They are cut only at top-level or member-function boundaries. The COORD reassembles parts with `cat`, in order, and runs `line-check` on each part and on the joined file (D-051). A part that is not the first one needs no includes of its own; it compiles only after reassembly.

**announcer.cc** (1,834 lines; 3 parts; ranges are inclusive):
- P1 `1-661`: includes, `namespace` (`StopsCompare`, `tr_scrape_info`), `class tr_announcer_impl` (`:120`), `tr_announcer::create` (`:238`), `tr_tracker` (`:247`), `tr_tier` (`:364`), `tr_torrent_announcer` (`:569`).
- P2 `662-1235`: `publish_helpers` (`:662-737`), `tr_announcer_impl::addTorrent` (`:742`), `announce_helpers` (`:776-977`: `tier_*`, `on_announce_error` `:877`, `torrentAddAnnounce` `:967`), `onAnnounceDone` (`:979`), `startTorrent`/`manual`/`stopTorrent`/`TorrentCompleted`/`ChangeMyPort`/`AddBytes` (`:1171-1210`), `removeTorrent` (`:1211`).
- P3 `1236-1834`: `on_scrape_done_helpers` (`:1236-1316`, includes `on_scrape_error` `:1256`), `onScrapeDone` (`:1318`), `multiscrape` (`:1407`), `compareAnnounceTiers`/`tierAnnounce`/`scrapeAndAnnounceMore` (`:1487-1610`), `upkeep` (`:1611`), `tr_announcerTrackerCount`/`tr_announcerTracker` (`:1734-1778`), `resetTorrent` (`:1779`).

**peer-mgr.cc** (2,856 lines; 4 parts; the `tr_swarm` class is cut at a member boundary):
- P1 `1-706`: includes, `HandshakeMediator` (`:65-132`), `tr_peer_info::merge` (`:138`), `update_canonical_priority` (`:258`), `CompareAtomsByUsefulness` (`:324-364`), `class tr_swarm` public members (`:367-706`).
- P2 `707-1444`: `tr_swarm` private members (`:707-1004`, from `private:` at `:707`), `WishlistMediator` methods (`:1006-1147`), `struct tr_peerMgr` (`:1148-1272`), `tr_peer::tr_peer` (`:1276`), `tr_peerMgrNew`/`Free`/`GetNextRequests` (`:1286-1324`), `handshake_helpers` (`:1325-1443`).
- P3 `1445-2198`: `tr_peerMgrAddIncoming` (`:1445`), `tr_peerMgrAddPex` (`:1473`), `tr_pex::from_compact_ipv4/6` (`:1493`, `:1516`), `tr_pex::to_variant`/`from_variant` (`:1539`, `:1554`), `get_peers_helpers` and `tr_peerMgrGetPeers` (`:1599-1696`), `tr_swarm::on_torrent_started/stopped` (`:1697-1709`), `tr_peerMgrAddTorrent` (`:1710`), availability (`:1719-1750`), `tr_swarmGetStats` (`:1751`), `tr_peerMgrGetDesiredAvailable` (`:1771`), `tr_peerMgrWebseed` (`:1813`), `peer_stat_helpers` and `tr_peerMgrPeerStats` (`:1823-1952`), `update_interest_helpers` (`:1953-2011`), `rechoke_uploads_helpers` (`:2015-2197`).
- P4 `2199-2856`: `tr_peerMgr::rechoke_pulse` (`:2199`), `disconnect_helpers` (`:2228-2393`), `reconnect_pulse` (`:2396`), `peer_info_pulse_helpers` (`:2437-2473`), `peer_info_pulse` (`:2476`), `bandwidth_helpers` and `bandwidth_pulse` (`:2527-2575`), `connect_helpers` (`:2576-2812`), `make_new_peer_connections` (`:2815`), `HandshakeMediator::set_utp_failed` (`:2847-2856`).

**peer-msgs.cc** (2,210 lines; 3 parts):
- P1 `1-799`: includes, `BtPeerMsgs`, `LtepMessages`, `MetadataMsgType`, constants (`:175-191`), `peer_request`, `tr_incoming`, `ReadResult`, `class tr_peerMsgsImpl` (`:295`), and the namespace-scope function ending at `:798`.
- P2 `800-1424`: `protocol_send_message_helpers` (`:800-888`), `protocol_send_message` (`:891`), `protocol_send_bitfield` (`:905`), `protocol_send_keepalive` (`:925`), `parse_ltep` (`:939`), `parse_ut_pex` (`:976`), `send_ut_pex` (`:1025`), `send_ltep_handshake` (`:1126`), `parse_ltep_handshake` (`:1228`), `parse_ut_metadata` (`:1370`).
- P3 `1425-2210`: `process_peer_message` (`:1425`), `read_piece_data` (`:1676`), `client_got_block` (`:1744`), `did_write` (`:1770`), `can_read` (`:1782`), `got_error` (`:1866`), `pulse` (`:1873`), `maybe_send_metadata_requests` (`:1885`), `maybe_send_block_requests` (`:1902`), `check_request_timeout` (`:1925`), `is_valid_request` (`:2067`), `max_available_reqs` (`:2129`), end of anonymous namespace (`:2166`), `tr_peerMsgs` constructor/destructor/`create` (`:2168-2210`).

**peer-mgr-wishlist-test.cc** (2,625 lines; 4 test parts; cut before a `TEST_F`):
- P1 `1-611`: includes, `PeerMgrWishlistTest` fixture and `MockMediator` (`:21-202`), tests `doesNotRequestPiecesThatAreNotWanted` (`:203`) to `prefersNearlyCompletePieces` (`:536`).
- P2 `612-1277`: `prefersRarerPieces` (`:612`) to `gotRejectResetsBlock` (`:1215`) and `gotRejectResortsPiece` begins at `:1278` (P3).
- P3 `1278-1900`: `gotRejectResortsPiece` (`:1278`) through `unalignedTorrent` (`:1846`, closes at `:1899`).
- P4 `1901-2625`: `unalignedTorrentPartiallyCompletedPiece` (`:1901`) to the last test (`:2568`).

Part sizes are 611, 666, 623 and 725 lines (test-side). The brief's ~650 translator guideline (D-073) is exceeded by 10-20 percent on nine parts; that is within the 870-line size haiku proved (D-053), so the parts keep the ≤ ~800 bound as briefed.

## 5. Stubs per sub-wave

Current stubs (`crates/libtransmission/src/stubs/`): `peer_io.rs`, `peer_mgr.rs` (has `tr_pex`, `tr_swarm`, `tr_swarmGetStats` only), `rpcimpl.rs`, `session.rs` (struct has 4 fields: `cache`, `utp_context`, `utp_timer`, `udp_core_`), `torrent.rs` (free functions, `tr_torrent` struct), `torrent_ctor.rs`, `torrent_magnet.rs`, `torrents.rs`.

| Sub-wave | Stub superseded (deleted, consumers re-pointed) | Stub created or extended |
|---|---|---|
| 4a | `stubs/torrents.rs` | `torrent.rs` (members `id`, `obfuscated_hash_equals`, `piece_is_wanted`); `session.rs` none yet |
| 4b | `stubs/peer_io.rs` (W3 `tr_utp.rs` re-points to the real module) | `session.rs` (new: `preferred_transports`, `timerMaker`, `unique_lock`, `fetch`; `cache` and `utp_context` already exist); new `peer_mgr.rs` item `tr_peerMgrGetNextRequests` |
| 4c | `stubs/torrent_magnet.rs` | `torrent.rs` (`timer_maker`, `magnet`, `on_have_all_metainfo`); `session.rs` (`queue_session_thread`) |
| 4d | none | `peer_mgr.rs` (`tr_peerMgrAddPex`, `tr_peerMgrGetPeers`, `tr_peer_info`); `session.rs` (11 members, see section 3) |
| 4e | none | none (`torrent.rs` type only) |
| 4f | `stubs/peer_mgr.rs` (real module; the W3 `tr_dht.rs` consumer re-points) | new `announcer.rs` stub (`tr_announcerAddBytes`, `TR_ANN_UP/DOWN/CORRUPT`); `torrent.rs` (about 40 members for peer-mgr.cc); `session.rs` (12 members) |
| 4g | `stubs/announcer.rs` (the 4f stub) | new `announcer_http.rs` stub (`tr_tracker_http_announce`, `tr_tracker_http_scrape`), superseded in 5a; `torrent.rs` (14 members for announcer.cc); `session.rs` (7 members) |

The `session` and `torrent` stubs are not superseded in wave 4 (both are W5). They grow only by the members named above. Every member is compile-time only: none of the six tests reaches a stub body at run time (section 1), which is why the only stub-reaching test (`announcer-test`) is re-waved.

## Handover notes

- Verdicts for COORD: `announcer-test` RE-WAVE to W5 (5e after 5a); `completion-test` and `session-alt-speeds-test` SCHEDULE 4a; `peer-mgr-wishlist-test` SCHEDULE 4e; `net-test` and `tr-peer-info-test` SCHEDULE 4f.
- LEDGER edits for the COORD: `announcer-test.cc` wave 4 to 5; `net-test.cc` split note from 4g to 4f (wave stays 4).
- Each sub-wave build-fix must list in its report which stub items it added and which it removed (D-022/D-037).
- Pass-list in scope for W4: 93 of 100 cases; the 7 `AnnouncerTest` cases move to W5.
- The re-waved `announcer-test` needs `announcer-http` (5a) to be closed before its own sub-wave (5e) starts.
