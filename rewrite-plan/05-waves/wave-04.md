# Wave 4: `tr-engine` Peer Subsystem (`peer`, MSE/PE, Wire, uTP & Webseed)

## Wave Summary

- **Goal**: Implement `ENGINE_RULES` `#11` (`peer`) in `crates/tr-engine`: peer registry, rarest-first/endgame wishlist,
  rechoke + `50s` optimistic unchoke, `ut_pex`, BT + 768b MSE/PE handshakes, stateful peer wire + `12 MiB` upload cap,
  pure-Rust LEDBAT uTP + `12 MiB` cap, unified `PeerIo` pump (`utp_read_drained`), and HTTP webseeds.
- **Depends On**: `W3-C1` (see [wave-03.md](wave-03.md), [task-dag.json](task-dag.json)).
- **Totals**: `7` cards (`1A + 5B + 1C`), `27` `.rs` files (`5,045` LOC), `0` non-Rust files, MaxWidth = `4`
  (`W4-B1..B4` parallel in `peer/`, `peer/handshake/`, `peer/wire/`, `peer/utp/`, joining at `W4-B5`).
- **`ENGINE_RULES` & `Cargo.toml`**: `peer` (`#11`) may import
  `seams, stats, spawner, disk, net, bandwidth, torrent, discovery::blocklist`; `tokio` is allowed only in
  `peer::{io, handshake/*, wire/*, utp/mux, webseed}`; `peer::utp` imports `seams, net` only. `W2-A1` already declared
  full `tr-engine/Cargo.toml` deps, so NO `W3..W5` card edits `Cargo.toml` or `Cargo.lock`.
- **Wave Exit Gates**:
  - `T0` (per card): `cargo xtask tier t0 --card <ID>` (`fmt`, `clippy --all-targets -D warnings`, card test, `check`,
    `check-dag --through-card <ID>`).
  - `T1` (wave exit): `cargo xtask tier t1` (workspace `fmt`/`clippy`/`test` incl. `peer_handshake_mse` and
    `utp_loopback`, `xtask check`, `check-dag --through-card W4-C1`, `audit`).
  - `T2`: None owned by `W4` (uTP/MSE/peer behaviors feed `W5-C1` and `W7-C1` `difftest`/`swarm`).
- **Main Risks**: `R-03` (MSE/uTP parity: `1402`/`1232` MTU, variable SACK, `utp_read_drained`), `R-07` (`arm64`/`amd64`
  ABI), `R-09` (`UdpMode::Relay` vs `Kernel` UDP tested in `utp_loopback`) in
  [risks-questions.md](../07-decisions-risks/risks-questions.md).

---

## Task Cards (`W4-A1`..`W4-C1`)

### `W4-A1` — `peer`, `peer/handshake`, `peer/wire` & `peer/utp` Contracts

- **Wave / Phase / Role / LoE**: `W4` / `A` / `Arch` / `med` | **Depends On**: `W3-C1`
- **Modifies**: `crates/tr-engine/src/lib.rs` | **Owns (non-Rust)**: *(none)*
- **Read-Only Inputs**: [02-architecture.md](../02-architecture.md),
  [tree-engine.md](../02-architecture/tree-engine.md), [protocols.md](../01-upstream/protocols.md)
- **Owns (.rs)** (`4` files, `560`L):
  - `crates/tr-engine/src/peer/mod.rs` (`115`L)
  - `crates/tr-engine/src/peer/handshake/mod.rs` (`190`L)
  - `crates/tr-engine/src/peer/wire/mod.rs` (`115`L)
  - `crates/tr-engine/src/peer/utp/mod.rs` (`140`L)
- **Objective & Edge Cases**: Register `#[doc(hidden)] pub mod peer;` in `lib.rs` and export clean sub-module contracts
  for `W4-B1..B4` 4-way parallel work. Define `PeerAddr`, `TransportKind::{Tcp, Utp}`, `64`-pending handshake cap with
  `30s` timeout, `12 MiB` global uTP in-flight cap (`utp/mod.rs`), and peer-wire state interfaces (`wire/mod.rs`).
- **Verify (T0)**: `cargo check -p tr-engine --tests --offline`

### `W4-B1` — Peer Registry, Wishlist, `50s` Optimistic Choke & `ut_pex`

- **Wave / Phase / Role / LoE**: `W4` / `B` / `Engine` / `med` | **Depends On**: `W4-A1`
- **Modifies**: `crates/tr-engine/src/peer/mod.rs` | **Owns (non-Rust)**: *(none)*
- **Read-Only Inputs**: [01-upstream.md](../01-upstream.md), [protocols.md](../01-upstream/protocols.md),
  [enforcement-budgets.md](../02-architecture/enforcement-budgets.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Owns (.rs)** (`5` files, `980`L):
  - `crates/tr-engine/src/peer/mgr.rs` (`220`L)
  - `crates/tr-engine/src/peer/wishlist.rs` (`215`L)
  - `crates/tr-engine/src/peer/choke.rs` (`185`L)
  - `crates/tr-engine/src/peer/pex.rs` (`170`L)
  - `crates/tr-engine/src/peer/wishlist_tests.rs` (`190`L)
- **Objective & Edge Cases**: `mgr.rs` enforces `200` global / `50` per-torrent peer caps (`UB-peer_mgr-001`), BEP 40
  peer priority, and blocklist filtering. `wishlist.rs` selects rarest-first/endgame blocks (`<=32` window) with
  empty-set guard (`UB-peer_mgr_wishlist-001`). `choke.rs` runs `10s` rechoke pulse and `50s`-only optimistic unchoke
  rotation (`OptimisticUnchokeMultiplier = 4` immune passes, rotating on pass `5`, choking seed/upload-only peers).
  `pex.rs` emits `90s`/`50`-cap `ut_pex` diffs, drops `added6` when IPv6 is off (`VpnStrict`), and suppresses PEX on
  BEP 27 private torrents.
- **Verify (T0)**: `cargo test -p tr-engine wishlist_tests --offline`

### `W4-B2` — Plaintext BT & 768b DH/RC4 MSE Handshakes

- **Wave / Phase / Role / LoE**: `W4` / `B` / `Net` / `high` | **Depends On**: `W4-A1`
- **Modifies**: `crates/tr-engine/src/peer/handshake/mod.rs` | **Owns (non-Rust)**: *(none)*
- **Read-Only Inputs**: [protocols.md](../01-upstream/protocols.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Owns (.rs)** (`3` files, `560`L):
  - `crates/tr-engine/src/peer/handshake/bt.rs` (`160`L)
  - `crates/tr-engine/src/peer/handshake/mse.rs` (`215`L)
  - `crates/tr-engine/src/peer/handshake/handshake_tests.rs` (`185`L)
- **Objective & Edge Cases**: `bt.rs` implements the 68-byte BT handshake (`LtepFlag`, `FextFlag`, `DhtFlag`). `mse.rs`
  implements 768b Oakley DH (`tr-codec::crypto::dh768` `ConstMontyForm` `U768`, `D-177`) + RC4 (`drop1024`),
  `keyA`/`keyB` directionality (incoming decrypts `keyA`/encrypts `keyB`; outgoing swaps), `VC` 8-zero scan,
  `crypto_provide`/select modes, sending `PadA`/`PadB` in `0..=511` bytes and `PadC`/`PadD = 0`, and checking receive
  pad length as `usize <= 512` before `u16` framing (`UB-handshake-101/102`).
- **Verify (T0)**: `cargo test -p tr-engine handshake_tests --offline`

### `W4-B3` — Peer Wire State, `12M` Upload Cap, BEP 27 Drop & Zero-Copy `piece_io`

- **Wave / Phase / Role / LoE**: `W4` / `B` / `Engine` / `high` | **Depends On**: `W4-A1`
- **Modifies**: `crates/tr-engine/src/peer/wire/mod.rs` | **Owns (non-Rust)**: *(none)*
- **Read-Only Inputs**: [protocols.md](../01-upstream/protocols.md),
  [enforcement-budgets.md](../02-architecture/enforcement-budgets.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Owns (.rs)** (`5` files, `1,005`L):
  - `crates/tr-engine/src/peer/wire/inbound.rs` (`200`L)
  - `crates/tr-engine/src/peer/wire/outbound.rs` (`205`L)
  - `crates/tr-engine/src/peer/wire/ltep_state.rs` (`190`L)
  - `crates/tr-engine/src/peer/wire/piece_io.rs` (`215`L)
  - `crates/tr-engine/src/peer/wire/wire_tests.rs` (`195`L)
- **Objective & Edge Cases**: `inbound.rs` dispatches BT + Fast Ext + `100s` keepalive frames. `outbound.rs` queues
  outbound frames under the global `12 MiB` upload credit cap. `ltep_state.rs` enforces BEP 27 private rules: suppresses
  `DhtPort` send/recv (`DIFF-22`) and rejects/drops unsolicited `ut_metadata` **without parsing** (`DIFF-23`, fixing
  `upstream/libtransmission/peer-msgs.cc:1388-1391`). `piece_io.rs` handles request timeouts/cancel and zero-copy
  `bytes::Bytes` / `BlockPool` slice read/write.
- **Verify (T0)**: `cargo test -p tr-engine wire_tests --offline`

### `W4-B4` — Pure-Rust uTP (LEDBAT, `50ms` Tick, `1402`/`1232` MTU & Variable SACK)

- **Wave / Phase / Role / LoE**: `W4` / `B` / `Net` / `high` | **Depends On**: `W4-A1`
- **Modifies**: `crates/tr-engine/src/peer/utp/mod.rs` | **Owns (non-Rust)**: *(none)*
- **Read-Only Inputs**: [protocols.md](../01-upstream/protocols.md),
  [enforcement-budgets.md](../02-architecture/enforcement-budgets.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Owns (.rs)** (`6` files, `1,135`L):
  - `crates/tr-engine/src/peer/utp/mux.rs` (`195`L)
  - `crates/tr-engine/src/peer/utp/conn.rs` (`205`L)
  - `crates/tr-engine/src/peer/utp/reorder.rs` (`180`L)
  - `crates/tr-engine/src/peer/utp/congestion.rs` (`185`L)
  - `crates/tr-engine/src/peer/utp/pkt.rs` (`175`L)
  - `crates/tr-engine/src/peer/utp/utp_tests.rs` (`195`L)
- **Objective & Edge Cases**: `peer::utp` imports only `seams, net` (every `utp/*.rs` file `<=205`L). `mux.rs` runs CID
  demux over `DualUdpSockets` on the `50ms` `UtpInterval` tick, enforcing `12 MiB` global in-flight cap and invoking
  `utp_read_drained` on window reopen. `conn.rs` + `reorder.rs` handle SYN/FIN/RESET, retransmits, and RX reorder SACK
  generation. `congestion.rs` runs LEDBAT cwnd + RTT + binary MTU bisection (`mtu_ceiling - mtu_floor <= 16`). `pkt.rs`
  uses `1402`/`1232` MTUs and variable-length peer SACK masks from `selack_ptr[-1]` (`utp_internal.cpp:1993`).
- **Verify (T0)**: `cargo test -p tr-engine utp_tests --offline`

### `W4-B5` — Unified TCP/MSE/uTP `PeerIo` Pump & HTTP BEP 17/19 Webseeds

- **Wave / Phase / Role / LoE**: `W4` / `B` / `Net` / `high` | **Depends On**: `W4-B1`, `W4-B2`, `W4-B3`, `W4-B4`
- **Modifies**: `crates/tr-engine/src/peer/mod.rs` | **Owns (non-Rust)**: *(none)*
- **Read-Only Inputs**: [protocols.md](../01-upstream/protocols.md),
  [privacy-hardening.md](../02-architecture/privacy-hardening.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Owns (.rs)** (`2` files, `430`L):
  - `crates/tr-engine/src/peer/io.rs` (`215`L)
  - `crates/tr-engine/src/peer/webseed.rs` (`215`L)
- **Objective & Edge Cases**: `io.rs` drives exclusive-owner TCP/MSE/uTP socket I/O tasks, fixes `UB-peer_io-001`
  (`D-180`) by calling `utp_read_drained()` after rate-limited bandwidth drains, and eliminates `UB-peer_io-002/003`
  (`outbuf` index/pop + single-owner lifecycle), and rejects IPv6 `PeerAddr`/tracker `peers6` dials when IPv6 is off
  in `VpnStrict`. `webseed.rs` implements BEP 17/19 `Range` (`206`, `MaxConnections=4`, `120s` timeout, trailing-`/`
  URL join, `UB-webseed-001`) via `net::http_fetch` SSRF/proxy guards. `T0` passes non-zero `peer::` unit tests
  (`W4-B1..B4`), keeping the exact `12` inline `#[cfg(test)]` modules in `xtask` + `tr-harness` unchanged.
- **Verify (T0)**: `cargo test -p tr-engine peer:: --offline`

### `W4-C1` — Wave 4 Loopback Integration Suites (TCP/MSE Peer Exchange & uTP Transfer)

- **Wave / Phase / Role / LoE**: `W4` / `C` / `QA` / `med` | **Depends On**: `W4-B5`
- **Modifies**: *(none)* | **Owns (non-Rust)**: *(none)*
- **Read-Only Inputs**: [protocols.md](../01-upstream/protocols.md), [06-verification.md](../06-verification.md),
  [ci-gates.md](../06-verification/ci-gates.md)
- **Owns (.rs)** (`2` files, `375`L):
  - `crates/tr-engine/tests/peer_handshake_mse.rs` (`190`L)
  - `crates/tr-engine/tests/utp_loopback.rs` (`185`L)
- **Objective & Edge Cases**: `peer_handshake_mse.rs` verifies loopback TCP plaintext and RC4 MSE peer handshakes,
  piece exchange, BEP 27 private drop, `50s` optimistic rechoke, and loopback `peer::webseed` (`BEP 17/19` +
  `UB-webseed-001` via `net::http_fetch`) alongside TCP/MSE. `utp_loopback.rs` verifies real UDP loopback uTP transfer,
  `utp_read_drained` under rate limiting, `12 MiB` cap, and variable SACK loss recovery.
- **Verify (T0)**: `cargo test -p tr-engine --test peer_handshake_mse --offline`
