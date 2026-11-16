# Phase 4 U9b: differential fuzzing of the peer-wire parsers (Rust port vs upstream C++)

Tool input for the Phase 4 coordinator. Checked 2026-11-15/16, branch `port`, aarch64 Docker. Result in one line: **21455 inputs over 8 modes; the final run has 0 differences and 0 Rust crashes or hangs (release profile).** The harness did find two class-A defects earlier in the day (a dangling LTEP `v` view and the `tr_clientForId` table search); both were already known to other units and fixed by the time of the final run (U5b commit 7a83ee1, U9c working-tree change DEV clients.015). It re-found them independently, which is the evidence that the harness can see real defects. One upstream behaviour is worth a decision (class B: a peer can force a 512 MiB allocation, see B1). The Rust debug profile aborts only on the contract-breaking op streams of the `bitfield` mode (class D), never on wire input.

## How to run

```
scripts/difftest-peer.sh [--count N] [--session-count M] [--seed S] [--no-build] [--debug] [--debug-only] [--modes a,b]
```

Defaults: 3000 mutants per pure mode, 1500 per session-backed mode (`msgs`, `handshake`), seed 20261115. The run phase of the default run takes about 4.5 minutes (builds extra); `--debug` adds the Rust debug profile (about 17 minutes in all, most of it the `bitfield` mode restarting the driver after each assertion abort, so run it per mode with `--debug-only --modes ...` to stay inside a tool call). Log: `ci-logs/difftest-peer-p4.log` (summary table, difference classes with the first examples, Rust debug section). `ci-logs/difftest-peer-p4-before-fixes.log` is the earlier full run (before U9c's `clients` fix and before the `scrape` and outgoing-handshake additions): 45 of 3608 `clientid` inputs differ, nothing else. Work files under `target/difftest-peer/` (corpus, `out/<mode>.{cpp,rs,rsdbg}.out`), never committed. Rust target dir `/w/target/linux-u9b`; container name prefix `u9b-`.

| File | Role |
| --- | --- |
| `tools/difftest/cpp/driver_peer.cc`, `driver_peer_session.inc`, `build_peer.sh` | C++ driver built in `rusty-transmission/reference:4.1.4` against `/opt/transmission-build` (U0 recipe plus `-DNDEBUG`, as the reference). The `.inc` holds the two session-backed modes. |
| `tools/difftest/src/bin/difftest-peer.rs`, `src/bin/difftest_peer/session_modes.rs` | Rust driver on the `libtransmission` crate, same record format. Panics are caught and reported as `STATUS PANIC` plus `PANICMSG`. |
| `tools/difftest/gen_corpus_peer.py` | Deterministic corpus generator (reuses the benc codec and byte mutators of `gen_corpus.py`). |
| `tools/difftest/compare_peer.py` | Comparison, classification, log. `run_driver.py` (U1) runs the drivers in batches and turns a driver crash into a `STATUS CRASH` record. |
| `scripts/difftest-peer.sh` | Runner. |
| `tools/difftest/repro/{msgs-*,clientid-*,bitfield-*}.bin` | Minimal repros (below). They are driver inputs: `difftest-peer <mode> <file>`. |

Records are blocks `== name` ... `END` of `TAG value` lines. Both drivers keep records on a private copy of fd 1 (libtransmission logs to stdout). The session is created with DHT, LPD, uTP, port forwarding and RPC off, message level off, a fixed peer port.

## Seams used and why

The message parsers in `peer-msgs.cc` (`parse_ltep_handshake`, `parse_ut_pex`, `parse_ut_metadata`, `process_peer_message`, `is_message_length_correct`) are private to `tr_peerMsgsImpl`, so there is no pure-function seam for them. The seam that exists is `tr_peerMsgs::create(torrent, peer_info, io, peer_id, callback, data)`, which `peer-mgr.cc` uses after a handshake. Both drivers use it exactly like peer-mgr does, over a socketpair (the upstream `handshake-test.cc` technique), on a real session and a real torrent. The whole dispatcher is therefore compared, not a re-implementation. The handshake is driven through `tr_handshake` with a mediator, as `handshake-test.cc` does.

| Mode | Seam (C++ name, same on the Rust side) | What the record holds |
| --- | --- | --- |
| `compact` | `tr_pex::from_compact_ipv4/ipv6` (PEX `added`/`added6` and tracker `peers`/`peers6`, with `added.f` flags), `tr_address::from_compact_*`, `tr_port::from_compact`, `tr_socket_address::to_compact`, `compare`, `is_valid_for_peers(from)` for all 7 origins, `is_global_unicast`, `is_any`, `from_ipv4_mapped` | per peer: display name, type, port, validity flags, pex flags, per-origin validity, mapped address, order, re-encoded compact bytes; the single-address helpers and the bytes they consume |
| `bitfield` | `tr_bitfield` driven from raw bytes: `set_raw`, `set`, `unset`, `set_span`, `set_has_all/none`, `set_from_bools`, `\|=`, `&=`, `intersects`, `count(a,b)`, `raw`, `percent`, `is_valid` | the state after every op |
| `clientid` | `tr_clientForId` (peer id to client name), also with a 9-byte buffer | name strings |
| `mse` | `tr_message_stream_encryption::DH` (public key, shared secret from any 768-bit peer key, incl. 0, 1, P-1, P, P+1) and `Filter` (RC4 both directions, continued keystream) | keys, secret, ciphertexts |
| `announce` | `tr_announcerParseHttpAnnounceResponse` (compact `peers`/`peers6`, dict peers, `external ip`, intervals, errors) | every response field and the peer lists |
| `scrape` | `tr_announcerParseHttpScrapeResponse` (preloaded rows for three hashes) | rows, errors, min interval |
| `msgs` | `tr_peerMsgs::create` over a socketpair; BT messages 0-9, 13-17 and 20 (BEP 3, 5, 6, 10), ut_pex (BEP 11), ut_metadata (BEP 9), framing, on a torrent with metainfo or a magnet torrent | events delivered to the callback, choke/interest state, user agent, `have` bitfield, `tr_peer_info` state (seed, upload_only, utp, encryption, holepunch, port, pex flags, canonical priority), the swarm's known peers (`tr_peerMgrGetPeers`, both families), the bytes our side wrote back |
| `handshake` | `tr_handshake` on an incoming socketpair and on an outgoing loopback TCP pair (`tr_peerIo::new_outgoing`), clear, MSE, required/preferred modes, known and unknown info hashes | result (connected, peer id), the io's hash and reserved-bit flags (fext, ltep, dht), encryption, the bytes we wrote back |

Why `tr_peerIo::new_outgoing` and a loopback listener for outgoing handshakes: `tr_peerIo::create` (used by upstream's test) is `pub(crate)` in the Rust crate, and the `tests` module is `#[cfg(test)]`, so a driver in another crate cannot reach them. `new_outgoing` is public and gives the same outgoing code path.

Harness details that matter when reading results. Reads on a peer io are enabled by the bandwidth pulse (500 ms) in a real session; the drivers enable the io directly. Small writes (under 128 bytes) are flushed by that pulse too; the drivers call `flush_outgoing_protocol_msgs()` as the pulse would. The drivers wait until the session thread has consumed the input (FIONREAD on the io's end of the pair, then round trips through the session thread), then collect output until five quiet 2 ms rounds. For encrypted handshakes the stream is delivered in stages as in `handshake-test.cc` (the first 96 bytes, wait for our reply, then the rest), and the wait for the known reply (our Ya or Yb, our HASH) is lengthened so an unoptimised build does not race the 768-bit modular exponentiation. Each `msgs` input uses a fresh torrent (removed and re-created), so the peer pool and counters do not carry history between inputs. A rerun of `msgs` and `handshake` with the Rust release driver produced byte-identical output.

## Inputs

Seeds come from the specs and the upstream tests; the rest are bounded deterministic mutants (bit flips, byte replace/insert/delete, truncation, range duplication, splices, digit tweaks, and for benc payloads tree edits). Duplicates are removed, so unique inputs are fewer than seeds plus mutants.

| Mode | Seeds | Unique inputs | Notes |
| --- | --- | --- | --- |
| `compact` | 204 | 2746 | IPv4 and IPv6 lists of 0 to 120 peers, odd lengths, flag arrays too long/short/missing, 60 special addresses of each family (loopback, private, CGNAT, link-local, multicast, test nets, 6to4 relay, Teredo, v4-mapped, class E, broadcast, ports 0/1/65535), edited length fields |
| `bitfield` | 132 | 3029 | 22 bit counts from 0 to 65535, random op streams of up to 30 ops |
| `clientid` | 810 | 3608 | every prefix of the 131-entry table with random tails, the 47 ids and expected-name strings of `clients-test.cc`, 80 random ids |
| `mse` | 63 | 2947 | random keys, the degenerate peer keys above, 3 degenerate private keys, data of 0 to 1000 bytes |
| `announce` | 64 | 2968 | compact/dict peers, odd lengths, big and negative ints, `failure reason`, `warning message`, `tracker id`, `external ip` |
| `scrape` | 63 | 2685 | rows for known, zero, wrong-length keys, nested/odd shapes, `flags` |
| `msgs` | 460 | 1900 | 400 random plausible sessions (all message types, BEP 10 handshakes with `m`, `metadata_size`, `p`, `v`, `yourip`, `ipv4`, `ipv6`, `reqq`, `upload_only`, `e`; ut_pex; ut_metadata), plus 60 explicit BEP 9/6 sessions (metadata complete, bad hash, short, too long, wrong total, rejects, requests with and without metainfo, fast-extension sets). Mutants: structure-aware edits of the benc inside LTEP messages, id/length-prefix edits, frame drop/dup/swap/splice, byte mutations, reserved-bit and torrent-kind flips. |
| `handshake` | 99 | 1572 | plaintext handshakes (reserved-bit combinations, known/unknown/zero hash, our own peer id, wrong name length or text, trailing messages), the recorded incoming and outgoing MSE streams of `handshake-test.cc` in all three encryption modes, staged and unstaged; mutants of all of these, both directions |

Outcome mix on the C++ side (so the corpus is not trivially one outcome): `compact` 2141 with peers, 594 empty, 11 too short; `announce` 2707 ok, 261 failures; `scrape` 2472 ok, 213 failures; `msgs` 1106 ok, 794 where the peer msgs object reported an error (errno 90 EMSGSIZE and 34 ERANGE); `handshake` 175 connected, 903 rejected, 494 still pending (truncated input). Of the handshakes, 27 incoming and 9 outgoing encrypted ones connected (the recorded streams yield the peer ids that `handshake-test.cc` expects), as did 107 incoming and 32 outgoing plaintext ones. Coverage in `msgs` (inputs with the event or state): 997 delivered a peer port from an LTEP handshake, 146 bitfield events, 114 have events, 216 fast-extension events, 144 inputs left IPv4 peers and 65 IPv6 peers in the swarm pool (PEX and LTEP `ipv4`/`ipv6`), 223 inputs made us write metadata messages, 13 magnet-torrent inputs completed the metadata download through ut_metadata.

## Results (release profile vs the reference)

| Mode | Inputs | Agree | Differ | Rust crashes or hangs | Rust panics | C++ crashes |
| --- | --- | --- | --- | --- | --- | --- |
| compact | 2746 | 2746 | 0 | 0 | 0 | 0 |
| bitfield | 3029 | 3029 | 0 | 0 | 0 | 0 |
| clientid | 3608 | 3608 | 0 | 0 | 0 | 0 |
| mse | 2947 | 2947 | 0 | 0 | 0 | 0 |
| announce | 2968 | 2968 | 0 | 0 | 0 | 0 |
| scrape | 2685 | 2685 | 0 | 0 | 0 | 0 |
| msgs | 1900 | 1900 | 0 | 0 | 0 | 0 |
| handshake | 1572 | 1572 | 0 | 0 | 0 | 0 |

Rust debug profile (`debug_assertions` and overflow checks on) against the Rust release output: identical for every mode except `bitfield` (1907 of 3029 abort), class D below. `msgs` (1900) and `handshake` (1572) are identical in the debug profile, so no wire input trips an assertion.

## Difference classes

| Class | Count | Repro | Cause | Status |
| --- | --- | --- | --- | --- |
| A1 (Rust bug, already known) | showed in 2 of 2 early `msgs` runs, every record with an LTEP handshake | `tools/difftest/repro/msgs-ltep-v-dangling-view.bin` (flags byte `04`, no wire bytes) | `peer_msgs.rs` `send_ltep_handshake` passed `&[TR_NAME, b" ", USERAGENT_PREFIX].concat()` (a temporary `Vec`) to `tr_variantDictAddStrView`, which stores a non-owning view; the `Vec` was freed before the handshake was serialised. Upstream passes a string literal. Observed on the wire: C++ `1:v18:Transmission 4.1.4`, Rust `1:v18:` + `8426afaa0a000000197799e949705983` (16 garbage bytes, the freed chunk's allocator metadata) + `2e34` (the `.4` that survived). | Fixed by U5b (7a83ee1, F-U5-2, DEV peer_msgs.462, static string). The repro no longer shows garbage on the fixed source (the effect needed the freed chunk to be reused, so it was heap-state dependent: it showed in the first two builds of the driver and not in later ones). I searched `crates/` for the same pattern (`StrView` or `unmanaged_string` of a temporary): this was the only site. |
| A2 (Rust bug, already known) | 45 of 3608 `clientid` inputs (28 `-WT`, 6 `M..`, 11 `Q..`) | `clientid-wt-prefix-table.bin` (`-WT0001-...`: C++ `BitLet 0.0.0.1`, Rust `-WT0001-`), `clientid-queen-bee-prefix-table.bin` (C++ `Queen Be` fallback, Rust `Queen Bee`) | The `Clients` table holds prefix pairs (`-WT`/`-WT-`, `M`/`Mbrst`, `Q`/`QVOD`), so it is not partitioned for the truncating `Compare`; `std::equal_range` (libstdc++ mid-point search) and the Rust two-`partition_point` translation then answer differently. Upstream bug in the table plus a replacement of an unspecified-result algorithm. | Same defect as U9a A2. Fixed by U9c (5e6e3b4, `shim::equal_range`, DEV clients.015). The final run was made on a working tree that contained that change (committed meanwhile) and has 0 differences, so the change is confirmed by an independent corpus (3608 ids). |
| B1 (upstream behaviour, same on both sides) | several corpus inputs (`msgs`, magnet profile with a `have` index near 2^32) | `msgs-have-ffffffff-magnet.bin` (flags `01`, then `Have 0xFFFFFFFF`) | On a torrent without metainfo `have_` has bit count 0; `Have` calls `have_.set(index)` with no bound, and `tr_bitfield::set` grows the byte array to cover the index: about 512 MiB for 0xFFFFFFFF. C++ and Rust both do it and agree on the record. A remote peer can therefore make a magnet-link torrent allocate up to 512 MiB per connection. | Not a port defect. Not in `UPSTREAM_BUGS.md`; suggest adding it (kind: unbounded allocation from peer input). The drivers print large bitfields as length plus FNV-1a for this reason. |
| C (harness artefacts, all fixed) | n/a | n/a | (1) C++ `put()` used a 512-byte buffer and truncated long hex lines, so C++ records lost their `END`; now sized dynamically. (2) Replies under 128 bytes are flushed by the bandwidth pulse, so output collection raced: now `flush_outgoing_protocol_msgs()` plus quiet rounds. (3) A 512 MiB bitfield was hex-dumped into a 1 GiB string and the Rust record was lost; now capped. (4) Encrypted handshakes need the stream in stages and the debug build needs seconds for the modular exponentiation: staged delivery plus waiting for the known reply (96 of 1572 debug handshakes differed before this). (5) While this unit ran, the workspace manifest globbed `tools/*`, so another unit's Cargo-less `tools/<x>` directory broke every `cargo` call; I built with a scratch manifest and left `Cargo.toml` and `Cargo.lock` alone (U9c's D-173 later made the members explicit). | Closed. |
| D (Rust debug profile only, not a difference from C++) | 1907 `bitfield` inputs, assertions at `bitfield.rs:660` (1547), `:678` (267), `:896` (85), `:690` (8) | `bitfield-debug-assert-set-raw-length.bin` (7-bit field, `set_raw` of 4 bytes: C++ and Rust release both report count 11 > size 7) | Faithfully translated `TR_ASSERT`s of `bitfield.cc` fire when the op stream breaks a caller contract: `set_raw` with a byte count that does not match the bit count, or `set` past the end. `peer-msgs.cc` keeps the contract (it checks the payload length against the piece count, and sizes the bitfield from the payload when there is no metainfo), and the `msgs` mode shows no debug difference. | As in U1: only in assert-enabled builds, and only for callers outside the contract. |

Class-A count for the coordinator: **2 found, both already fixed or being fixed by another unit; 0 open that are not already covered by U5b or U9c.**

## Seams not reachable, and why

| Seam | Why not |
| --- | --- |
| LPD announce parsing (`parseAnnounceMsg` in `tr-lpd.cc`) | Lives in an anonymous namespace; the public entry needs multicast UDP sockets and a mediator on a real session. |
| UDP tracker packets (`announcer-udp.cc`) | Parsing is inside the announcer's UDP class (anonymous namespace), reachable only through live UDP sockets. |
| DHT messages, uTP packets | Parsed inside third-party `dht.c` and libutp, not in ported code. |
| `tr_pex::from_variant` / `to_variant` (resume peers) | Not peer-wire; would need a resume-file harness (U4 covers the disk side). |
| `Piece`, `Request`, `Cancel`, `Reject` handling with real data | `msgs` delivers them and compares the effects, but a paused torrent with no data never has active requests or pieces to serve, so `read_piece_data`, block writes, `GotBlock` and `GotRejected` are only reached on their reject paths. A seeding torrent plus a downloading peer pair would need file fixtures; U5's swarm runs cover the live path (Rust to Rust, Rust to C++). |
| Handshake over uTP | libutp socket type; `utp-enabled` is off in the session. |
| `tr_peerIo::create` and the `tests` fixtures | `pub(crate)` / `#[cfg(test)]` in the Rust crate (see above); outgoing handshakes go through `new_outgoing` and loopback TCP instead. |
| Timer-driven behaviour (`send_ut_pex` every 90 s, request timeouts, keepalives) | Fires only from timers; `pulse()` is called once per input when flag bit 4 is set, which covers `fill_output_buffer`, metadata replies and block requests. |

## Open items for the coordinator

- Decide on B1 (bound the `Have` index, or keep upstream behaviour and register the upstream bug).
- `scripts/difftest-peer.sh` is not wired into CI; it needs both Docker images and takes about 5 minutes.
- Not covered: `scrape` multi-hash batches beyond three rows, `tr_peerMsgs` under bandwidth limits, a peer that sends data faster than the session reads (the harness waits for each input to be consumed).
