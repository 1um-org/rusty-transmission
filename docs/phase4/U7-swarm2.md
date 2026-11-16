# Phase 4 U7: swarm scenarios part 2 (magnet, encryption, uTP/TCP, trackers, PEX, LPD, DHT, web seeds)

Run 2026-11-16 on the U5 swarm (host macOS, Docker Compose, aarch64 images, Rust daemon = `target/linux/release` rebuilt by U5b, 3 887 960 bytes, built 22:51; reference = `rusty-transmission/reference:4.1.4`). Tool input for the coordinator. Every scenario ran **twice** from a fresh stack (`PROJ=u7 SWARM_ROUTE=1 scripts/swarm.sh <scenario>`; the second run has the log suffix `-run2`). Logs: `ci-logs/swarm-p4-u7-<scenario>[-run2].log` (driver output with one `EVIDENCE` line per round, tracker log, daemon logs, container exit states). The network is `internal: true` in every log (`# network u7_swarm internal=true`). No public name resolves (`dht.transmissionbt.com` returns NXDOMAIN inside the daemons) and the dead-end route (U5 2.4) goes to the tracker container, which does not forward.

## 1. Summary

- **30 scenarios, 60 runs, 60 PASS, 0 findings against the Rust daemon.** Every pair that includes a Rust daemon behaves exactly like the same pair of reference daemons: same connect/no-connect, same encryption, same transport, same peer sources. Both directions (Rust seeds / Rust leeches, Rust initiates / Rust responds, Rust is the PEX source / receiver / found peer) were run, with reference-only and Rust-only controls.
- F-U5-1 (`RefCell already mutably borrowed`) did **not** occur in any of the 60 runs (all 300 container exit states are `exit=0`, no `panicked` in any log); F-U5-2 (garbage client name) did **not** occur: every `client_name` of every peer of every run is `Transmission 4.1.4`.
- Two points where the brief's expectation differs from what the reference does (the reference is the spec, Rust matches it): (1) required against tolerated is **not** always incompatible, see 3.2; (2) DHT cannot work with four daemons alone, see 3.7. Neither is a Rust bug.
- Things added: `docker/swarm/compose.yml` (services `webseed`, `dhtlab`; driver mounts the four config volumes at `/cfgs/<daemon>`; `driver` depends on the two new services), `tools/swarm/webseed.py`, `tools/swarm/dhtlab.py`, `tools/swarm/scen_u7.py`, and an additive knob `allow=` in the tracker admin (`tools/swarm/tracker.py`, restricts which peers a requester IP is handed; needed for PEX and for fixing who dials in the encryption cells). `scripts/swarm.sh` was not touched by U7 (U8 added `PROJ`). `scenarios.py` imports `scen_u7` (one line).

| scenario | what | rounds | run 1 | run 2 | duration (s) |
|---|---|---|---|---|---|
| `u7-magnet-rs-to-ref`, `-ref-to-rs`, `-ref-to-ref`, `-rs-to-rs` | magnet-only leecher, 4 payloads | 4 each | PASS x4 | PASS x4 | 59-63 |
| `u7-enc-mixed`, `u7-enc-control` | 3x3 encryption modes, leecher dials, rs1>ref1 + ref2>rs2 / ref1>ref2 + rs1>rs2 concurrently | 18 each | PASS | PASS | 120-180 |
| `u7-enc-mixed-seeddial`, `u7-enc-control-seeddial` | same, seeder dials | 18 each | PASS | PASS | 259-280 |
| `u7-transport-mixed`, `u7-transport-control` | 3x3 tcp / utp / both | 18 each | PASS | PASS | 210-232 |
| `u7-trk-rs-to-ref`, `-ref-to-rs`, `-ref-to-ref`, `-rs-to-rs` | UDP, HTTP compact, HTTP non-compact, UDP multi-file | 4 each | PASS x4 | PASS x4 | 50-53 |
| `u7-pex-rs-sends`, `-rs-receives`, `-rs-found`, `-ref-sends-rs-found` | three peers, tracker hides S from L | 1, 1, 2, 1 | PASS | PASS | 41-83 |
| `u7-lpd-rs-to-ref`, `-ref-to-rs`, `-ref-to-ref`, `-rs-to-rs` | no tracker, multicast | 1 each | PASS x4 | PASS x4 | 72 |
| `u7-dht-rs-to-ref`, `-ref-to-rs`, `-ref-to-ref`, `-rs-to-rs` | no tracker, local DHT lab | 1 each | PASS x4 | PASS x4 | 37-39 |
| `u7-dht-daemons-only` | literal variant, no lab (expected: no DHT peers) | 2 | PASS | PASS | 201 |
| `u7-ws-rs`, `u7-ws-ref`, `u7-ws-control` | web seed alone, web seed + peer | 3, 3, 2 | PASS | PASS | 33-43 |

Every PASS round also includes the base checks: seeder verified, leecher SHA-256 of all files equal to the source, no missing or extra files, `percent_done` 1, `have_valid` = total, `error` 0, `corrupt_ever` 0 (rounds that must complete). Rounds that must not connect check that no side ever lists a peer, `downloaded_ever` 0.

## 2. How the new scenarios work (for the next unit)

- `scen_u7.xfer(sw, spec, seeders, leechers, ...)`: one round of a payload from `PAYLOADS7` (class `XPayload`: a `Payload` whose .torrent is rewritten outside the info dictionary: no announce URL, `url-list` web seeds, DHT `nodes`; the info-hash is asserted unchanged). Options: `magnet=True` (leecher added with `magnet:?xt=urn:btih:..&dn=..&tr=..` only), `expect="complete"|"none"|"maybe"`, hooks `pre_leech(ctx)`, `add_fn(ctx)` (staggered adds), `post(ctx)` (extra checks). It samples `torrent_get` with `peers`, `peers_from`, `webseeds_sending_to_us`, `metadata_percent_complete`, `tracker_stats` every 0.2 s and keeps per peer address: `flag_str` values seen, `is_utp`, `is_encrypted`, `is_incoming`, max `bytes_to_client`/`bytes_to_peer`, first-seen time. One `EVIDENCE` JSON line per round goes to the driver log.
- `run_cells()`: runs a grid of setting combinations, two pairs concurrently (disjoint daemons and payloads); the tracker's `allow=` knob makes exactly one side learn the other from the tracker, so who dials is deterministic (see 3.2).
- New services: `webseed` (Range-capable file server on the driver's `work` volume, counters on `/_stats`, per-connection rate limit via `/_admin/set?rate=`), `dhtlab` (see 3.7).
- Settings API facts found: the encryption modes over RPC are `required`, `preferred`, `allowed` (`allowed` is the settings.json "tolerated", value 0); `tcp_enabled` is **read-only** over RPC (upstream `rpcimpl.cc` registers no setter, identical in Rust: `session_set tcp_enabled=false` silently does nothing); the transports are selected with `preferred_transports` (`["tcp"]`, `["utp"]`, `["utp","tcp"]`), which also updates the read-only flags.

## 3. Results per scenario

### 3.1 Magnet links (ut_metadata)

Setup: seeder has the .torrent, leecher gets only the magnet link (with the tracker as `tr=`), TCP, tracker is the only peer source. Payloads: `m_tiny` (1000 B), `m_one` (1 MiB), `m_multi` (5 files, nested, 0-byte, 1-byte, non-ASCII name, 64 KiB pieces), `m_manyfiles` (420 files with 50-character names, info dictionary about 34 KB, so the metadata crosses three 16 KiB ut_metadata pieces). Checks: `metadata_percent_complete` 1, torrent name resolved, `total_size` equals the payload, `peers_from.from_tracker` >= 1 at the leecher, then the usual file verification.

| direction | runs | result | metadata complete after (s, 4 payloads) | completion (s) |
|---|---|---|---|---|
| rs1 seeds, ref1 magnet | 2 | 8/8 rounds PASS | 1.6-2.9 | 12.9-13.3 |
| ref1 seeds, rs1 magnet | 2 | 8/8 | 2.1-3.1 | 12.6-14.1 |
| ref1 seeds, ref2 magnet (control) | 2 | 8/8 | 1.9-3.1 | 12.5-13.6 |
| rs1 seeds, rs2 magnet (control) | 2 | 8/8 | 2.1-3.1 | 13.0-14.1 |

The three-piece metadata (`m_manyfiles`) is the slowest in all four pairs (about 3.1 s) and passes in both directions. The 10 s start-up latency of U5 (rechoke) dominates the completion time.

### 3.2 Encryption modes

Setup: seeder mode x leecher mode in {required, preferred, allowed(=tolerated)}, 9 cells; one round per cell (256 KiB payload, one per pair so the two concurrent pairs never share an info-hash). Two pairs run concurrently: in `u7-enc-mixed` rs1>ref1 (Rust seeder answers, reference leecher dials) and ref2>rs2 (reference seeder answers, Rust leecher dials); `u7-enc-control` has ref1>ref2 and rs1>rs2. The `-seeddial` variants turn it round (the leecher is handed no peers, the seeder learns the leecher from its announce, forced with `torrent_reannounce`, and dials). Without the `allow=` knob the outcome of a cell is a race (whichever side learns the other first dials, and the initiator's mode decides, see below); that was the first thing found while building this.

Outcome per cell, identical for all four pairs in all four scenarios and in both runs (E = encrypted, plain = `is_encrypted` false and no `E` flag, none = never connected in 20 s, checked on both sides):

| leecher dials: seeder (rows) x leecher (cols) | required | preferred | allowed |
|---|---|---|---|
| required | E | E | **none** |
| preferred | E | E | plain |
| allowed | E | E | plain |

| seeder dials: seeder (rows) x leecher (cols) | required | preferred | allowed |
|---|---|---|---|
| required | E | E | E |
| preferred | E | E | E |
| allowed | **none** | plain | plain |

Rule (reference and Rust alike): the connection is encrypted unless the **initiator** is in mode `allowed`, which starts in plaintext, falls back to nothing, and is accepted in plaintext by a `preferred` or `allowed` responder and rejected by a `required` responder (no connection, and no retry with encryption within 20 s). So the incompatible combination is "allowed initiator against required responder", not "required against allowed" in both directions: an allowed responder with a required initiator connects, encrypted. Seeder and leecher agree on `is_encrypted` in every connected cell; `flag_str` contains `E` iff encrypted. Results: `u7-enc-mixed` PASS 18/18 in both runs, `-control` 18/18, `-mixed-seeddial` 18/18, `-control-seeddial` 18/18; the 6 "none" cells per scenario pass on both sides.

### 3.3 uTP-only and TCP-only

Setup: 3x3 of transports (`tcp` = `preferred_transports ["tcp"]`, `utp` = `["utp"]`, `both` = `["utp","tcp"]`), leecher dials, same two-pair layout as 3.2 (`u7-transport-mixed`, `u7-transport-control`). Evidence per cell: leecher and seeder `is_utp`, `flag_str`. The `T` flag appears iff `is_utp`; both ends agree.

| seeder (rows) x leecher (cols) | tcp | utp | both |
|---|---|---|---|
| tcp | tcp (no `T`) | **none** | tcp after about 31 s |
| utp | tcp | utp (`T`) | utp |
| both | tcp | utp | utp |

Identical for all four pairs in both runs (PASS 18/18 each). Notes: (1) a `utp`-only daemon still accepts TCP (the TCP listener opened at start stays open when the transports are changed at run time, same in both implementations), so utp-seeder + tcp-leecher connects over TCP; a true "TCP disabled" daemon needs `tcp-enabled: false` in `settings.json` at start, which the swarm does not do per cell. (2) tcp-seeder + `both` leecher: the leecher tries uTP first, the seeder never answers, and the leecher falls back to TCP after the uTP connect timeout, 30.5-31.7 s in all 8 runs of the final set (reference and Rust). During development this cell once did not connect within 90 s in both implementations, so it is declared `maybe` (if it connects it must be TCP; the outcome is recorded). (3) A uTP connection occasionally took 30 s instead of 1 s in development runs (`ref2>rs2 utp/both`, `ref1>ref2 both/both`), in the reference as much as in Rust (cause not investigated: a 30 s stall is the uTP connect timeout; both implementations alike, so not a Rust difference), and did not occur in the final runs.

### 3.4 Trackers: UDP (BEP 15), HTTP compact, HTTP non-compact

Setup: payloads `tr_udp` (`udp://tracker:6969/announce`, 1 MiB), `tr_compact` (`http://.../announce`, the daemons send `compact=1`), `tr_noncompact` (`/announce-noncompact`, the tracker answers BEP 3 dictionaries whatever was asked), `tr_udp_multi` (2 files, 64 KiB pieces, UDP). Seeder then leecher, uTP off, route on (UDP). Checks per leecher: the tracker log shows announces only over the expected protocol with the expected `compact` flag and events `started` then `completed`; `peers_from.from_tracker` >= 1; `tracker_stats.last_announce_succeeded` and `last_announce_peer_count` >= 1.

| direction | runs | result | notes |
|---|---|---|---|
| rs1 seeds, ref1 leeches | 2 | 4/4 rounds PASS each | |
| ref1 seeds, rs1 leeches | 2 | 4/4 each | Rust parses the compact, dictionary and UDP answers |
| ref1 > ref2 (control) | 2 | 4/4 each | |
| rs1 > rs2 (control) | 2 | 4/4 each | |

Every round: leecher `peers_from.from_tracker` 1, last announce succeeded with 1 peer, protocol and `compact` as expected (UDP rounds log `compact=True`, non-compact rounds `compact=False`), `completed` event received. Scrape: succeeded over UDP and HTTP compact in every pair; for the non-compact torrent it fails in all four pairs (404): the daemons derive `/scrape-noncompact` from `/announce-noncompact` and the swarm tracker has no such path; a limitation of the test tracker, identical for both implementations, not checked as a verdict.

### 3.5 PEX

Setup (`pex_enabled` on, 8 MiB payload, S upload-limited to 400 kB/s so that B is still downloading and connected to S when L arrives): three peers of one torrent: S (seeder), B (leecher, added first), L (leecher, added once B downloads from S). The tracker admin `allow` makes S see only B, L see only B, B see S and L, so L can learn S only from B's `ut_pex`. Checks: the tracker never returned more than 1 peer to L or S (log); L's `peers_from.from_pex` >= 1; L is connected to S (flag `X` = PEX source) although the tracker never told it; S sees an incoming connection from L; L received bytes from S; all complete and verified.

| roles (S, B, L) | Rust role | runs | result | L added at (s) | L from S (bytes, 1st run) |
|---|---|---|---|---|---|
| ref1, rs1, ref2 | PEX source B | 2 | PASS | 10.5 | 3 506 176 |
| ref1, ref2, rs1 | PEX receiver L | 2 | PASS | 10.5 | 3 719 168 |
| rs1, ref1, ref2 | found seeder S | 2 | PASS | 10.5 | 3 588 096 |
| rs1, rs2, ref1 | B and S Rust, L reference | 2 | PASS | 11.0 | 3 588 096 |
| rs1, ref1, rs2 | reference B tells Rust L about Rust S | 2 | PASS | 10.3 | 3 473 408 |

In all five: `peers_from` at L = `from_pex` 1 and `from_tracker` 1 (B), at S = `from_incoming` 2; the connection L<-S shows `flag_str` `EX`/`KEX`/`DEX`. A reference-only control is not possible with two reference daemons (needs a third); the all-reference behaviour is the first three rows with the Rust daemon in the other roles.

### 3.6 LPD

Setup: no tracker in the .torrent, `lpd_enabled` on, DHT/PEX off, 4 MiB; the stack uses the dead-end route (needed for any UDP in libtransmission, U5 2.4); multicast `239.192.152.143:6771` on the bridge. Checks: `peers_from.from_lpd` >= 1 on at least one side, no tracker/DHT/PEX source, the tracker never saw the torrent, leecher connected to seeder, verified completion.

| direction | runs | result | completion (s) | LPD source (`from_lpd` 1 at) |
|---|---|---|---|---|
| rs1 > ref1 | 2 | PASS, PASS | 71.8 / 71.2 | the seeder (Rust) learned the leecher |
| ref1 > rs1 | 2 | PASS, PASS | 71.6 / 71.9 | the seeder (reference) learned the Rust leecher |
| ref1 > ref2 (control) | 2 | PASS, PASS | 71.4 / 71.3 | the seeder |
| rs1 > rs2 (control) | 2 | PASS, PASS | 71.3 / 71.6 | the seeder |

In every final run the seeder hears the leecher's LPD announce, adds it as an LPD peer and dials it (the leecher sees an incoming connection, flags `EI`/`DEI`); `from_tracker`, `from_dht`, `from_pex` stay 0. The time is the same in all four pairs, about 60 s until the discovery plus the 10 s rechoke: the Rust LPD timers match the reference. (During development, runs on a long-lived stack completed in 51-61 s; the discovery moment depends on when the LPD timers of the two daemons fire, so allow 120 s.)

### 3.7 DHT

**Finding about the test setup (not a Rust issue).** The brief asked for a local bootstrap node that is one of the daemons. libtransmission cannot use the DHT that way: `tr-dht.cc` `swarm_status()` reports `Broken` unless the routing table has at least 4 good nodes and more than 8 good+dubious nodes, and `on_announce_timer()` does not announce or search while `Broken` (line 330). The swarm has four daemons, so at most three other nodes exist. Proven with the literal variant `u7-dht-daemons-only`: all four daemons run DHT with `dht.bootstrap` listing the other daemons; after 60 s the seeder has not announced and a leecher added then finds nothing in 40 s (`from_dht` 0, not connected), for ref1>ref2 and for rs1>rs2, in both runs: same for Rust and reference.

**What was built instead.** `dhtlab` (`tools/swarm/dhtlab.py`): one container with 12 virtual DHT nodes (UDP 7001-7012) speaking real KRPC (ping, find_node, get_peers with tokens and `values`, announce_peer with token check, `implied_port`), plus a JSON stats page. The driver writes `dht.bootstrap` ("`dhtlab <port>`" lines, the documented file read at DHT start, see `tr-dht.cc:534`) into each daemon's config directory (`/cfgs/<daemon>`, the config volume) and then switches `dht_enabled` on over RPC. The lab hands out the daemons it has seen in its find_node/get_peers answers, so the daemons also query each other and are real DHT nodes. Flow: all four daemons DHT on; the seeder announces (`announce_peer` stored by the lab); only then is the leecher added; it must find the seeder through `get_peers`. Checks: leecher `from_dht` >= 1, no tracker/LPD/PEX source, lab counters show an `announce_peer` and a `get_peers` answered with values, all four daemons known to the lab, tracker never saw the torrent, leecher connected, verified completion.

| direction | runs | result | seeder announced after (s) | lab counters (1st run) |
|---|---|---|---|---|
| rs1 > ref1 | 2 | PASS, PASS | 26.5 / 28 | announce_peer 6, get_peers 20 (10 with values), find_node 16, ping 36 |
| ref1 > rs1 | 2 | PASS, PASS | 25.5 / 26 | 6 / 23 (12) / 15 / 36 |
| ref1 > ref2 (control) | 2 | PASS, PASS | 26.6 / 27 | 5 / 21 (10) / 14 / 36 |
| rs1 > rs2 (control) | 2 | PASS, PASS | 25.5 / 26 | 7 / 22 (11) / 16 / 36 |

The lab is a test double for the rest of the DHT, so what is verified is each daemon's DHT client and node behaviour (bootstrap file, routing table fill, search, tokens, announce, values parsing, answering queries), not Kademlia routing at scale. The lab queries came only from the four daemons (`daemons seen` 4).

### 3.8 Web seeds (BEP 19)

Setup: `webseed` service serves `/work/payloads` (the driver's payload directory) over HTTP with Range support; the torrents carry `url-list = http://webseed:8080/<payload>/`. (a) web seed alone: no seeder, the leecher must complete from the web seed only (`ws_one` 6 MiB single file, `ws_multi` 5 files with nested directories, a 0-byte file, a 1-byte file, a non-ASCII name; 64 KiB pieces); (b) web seed + peer: `ws_mixed` (24 MiB, 3 files) with the web seed limited to 150 kB/s per connection and the peer limited to 2000 kB/s, so both must contribute. Checks: the server counted bytes to the leecher, only the leecher's address requested, no 404 (URL layout right: for multi-file torrents `<base>/<torrent name>/<path>`), `webseeds_sending_to_us` >= 1 at some point; alone: the server delivered at least the payload size, the leecher never had a peer connection and all `peers_from` are 0; with a peer: web bytes and peer bytes both > 0 and together >= 90 % of the payload.

| scenario | leecher | round | runs | result | web seed bytes to leecher | from peer |
|---|---|---|---|---|---|---|
| `u7-ws-rs` | rs1 | alone `ws_one` | 2 | PASS, PASS | 6 291 456 (263 requests) | none |
| | rs1 | alone `ws_multi` | 2 | PASS, PASS | 8 004 596 (129) | none |
| | rs1 | web + ref1 `ws_mixed` | 2 | PASS, PASS | 6 029 312 | 19 236 515 |
| `u7-ws-ref` | ref1 | alone `ws_one` | 2 | PASS, PASS | 6 291 456 (264) | none |
| | ref1 | alone `ws_multi` | 2 | PASS, PASS | 8 004 596 (155) | none |
| | ref1 | web + rs1 `ws_mixed` | 2 | PASS, PASS | 6 127 616 | 19 138 211 |
| `u7-ws-control` | ref1 | web + ref2 | 2 | PASS, PASS | 6 094 848 | 19 039 907 |
| | rs1 | web + rs2 | 2 | PASS, PASS | 6 094 848 | 19 039 907 |

Rust and reference request the web seed the same way (same bytes served, request counts within noise: 263/264 for the single file). Time to complete alone: 4-8 s; with the limited web seed plus the peer about 20 s in all four pairs.

## 4. Findings

None against the Rust daemon in U7. Observations (not findings): the required/allowed encryption asymmetry (3.2), `tcp_enabled` read-only over RPC and the TCP listener that stays open (3.3), the 30 s uTP fallback (3.3), the DHT needing at least 9 nodes (3.7), the test tracker lacking a `scrape-noncompact` path (3.4). F-U5-1 and F-U5-2 were not reproduced with the rebuilt binary.

## 5. Limits

- Each cell/round was run twice per direction (60 scenario runs); intermittent faults rarer than about 1 in 50 could be missed. PEX has no pure-reference control (needs a third reference daemon).
- DHT uses the lab for the nodes the four daemons cannot supply; LPD, PEX, web seeds, trackers use only real daemons.
- The encryption/transport grids use a 256 KiB payload and judge connection and encryption/transport flags, not throughput; speed is covered by U5.
- Sampling is every 0.2 s: a connection shorter than that would not show (none of the negative cells saw any).
