# Comparative Benchmarks, Fuzzing, 24h Soak & Manual Real-Torrent

This document specifies the **Tier-3 (`T3`)** release-only scalability, fuzzing, soak, and manual acceptance gates in
`crates/tr-harness/src/{bench,soak,real_torrent}.rs` and `fuzz/fuzz_targets/*.rs`. For tier cadence, invariant
ownership, and `W9-C1` zero-edit rules, see [../06-verification.md](../06-verification.md); for runtime resource
ceilings, see [../02-architecture/enforcement-budgets.md](../02-architecture/enforcement-budgets.md).

---

## 1. Dual-Arch Comparative `bench` (`amd64` + `arm64`)

`tr-harness bench` (`crates/tr-harness/src/bench.rs`) measures `transmission-daemon` against **BOTH required
release-blocking baselines** natively on **`linux/amd64` and `linux/arm64` hosts** (never under QEMU emulation; QEMU
is strictly for `W0` `tls-floor`) with **`0` architecture skips**:
1. C++ `4.1.4` oracle (`rusty-transmission/reference:4.1.4`, `RelWithDebInfo`, `-DNDEBUG`, `--entrypoint`).
2. Pinned `port` (`rusty-transmission/port:ab9000611`), built in `W0-B5`'s online phase from a `detached git worktree`
   of `ab9000611` with `upstream/` @ `a6d907d9e` (since `port:docker/daemon/Dockerfile` copies
   `upstream/{third-party,web/public_html}` and `upstream` is a gitlink) via `docker build --build-arg`
   `GIT_COMMIT=ab90006112d72e49cbbc2ffedbdd89f549486b93 --build-arg GIT_DIRTY=false -f docker/daemon/Dockerfile`
   `-t rusty-transmission/port:ab9000611 .`.

- **`--port-image` Default, OCI Verification & `--waive-port-bench` (`Q-09`)**: `--port-image <ref>` defaults to
  `rusty-transmission/port:ab9000611` in both `cargo xtask tier t3` and `tr-harness bench`; `bench` verifies OCI label
  `org.opencontainers.image.revision == ab90006112d72e49cbbc2ffedbdd89f549486b93` and records the local OCI digest in
  stdout/JSON report. Passing `--waive-port-bench` (valid only under a pre-`W9` recorded `Q-09` user release waiver,
  [risks-questions.md](../07-decisions-risks/risks-questions.md)) skips ONLY `port@ab9000611` comparison columns — C++
  `4.1.4` and all absolute thresholds remain binding on both `amd64` & `arm64` (`0` arch skips) — emits a
  `PORT_BENCH_WAIVED` notice referencing `Q-09` in stdout/JSON (`0` files written in `W9-C1`), and exits **`0`** when
  all remaining bars pass.
- **Execution Protocol**: `1` untimed warmup + `7` rotating runs alternating C++ `4.1.4` / `port@ab9000611` / rewrite,
  pinned limits `--cpus 2 --ram-mib 2048`, `1 Hz` `/proc/<pid>/{status,stat,fd}` sampling.
- **Stability Gate**: If coefficient of variation **`CV > 5%`** on any primary metric, `bench` aborts and reruns all
  `7` runs — max 3 CV > 5% reruns (4 total attempts; hard-fail exit 1 if 4th attempt exceeds CV > 5%).
- **Final Binding Acceptance Bars & RSS Reconciliation**: All numeric thresholds below are **final binding acceptance
  bars**. Steady-state `12 / 44 / 66 MiB` RSS caps (`4 MiB` active `cache_size_mbytes` default; Scenario B = `50`
  active torrents, steady transfer, `4 MiB` cache) are distinct from the `64+12+12 MiB` (`64 MiB` `BlockPool` +
  `12 MiB` uTP in-flight + `12 MiB` upload credit) worst-case burst allocation ceilings.

| Metric | Scenario / Scope | Final Binding Acceptance Bar (`amd64` & `arm64`) |
|---|---|---|
| **RSS (Idle)** | Scenario A (idle daemon, `0` torrents) | `<= 12 MiB` AND `<= 1.05x` `port@ab9000611` |
| **RSS (Active)** | Scenario B (`50` active tor, steady, `4 MiB` cache) | `<= 44 MiB` AND `<= 1.05x` `port@ab9000611` |
| **RSS (Peak)** | Scenario C (`100` tor, `200` peers) | `<= 66 MiB` (`64+12+12M`) AND `<= 1.05x` `port@ab9000611` |
| **OS Threads** | All scenarios (`/proc/<pid>/status`) | `<= 6` (`1` reactor + `3` `DiskPool` + `2` `DnsProcPool`) |
| **Open FDs** | All scenarios (`/proc/<pid>/fd`) | `<= 346` (`200+7+64+32+32+11`) |
| **CPU Time** | Active transfer & RPC workload | `<= 1.15x` C++ `4.1.4` AND `<= 1.10x` `port@ab9000611` |
| **`dh768` Handshake** | `crypto-bigint` `U768` modpow (`D-177`) | `<= 0.25 ms` per keypair + shared secret |
| **Shutdown Stop** | `SIGTERM` save-first flush | `<= 8.0s` (inside `10s` `stop_grace_period`) |
| **Transfer Rate** | Sustained swarm throughput | `>= 0.85x` C++ `4.1.4` AND `>= 0.95x` `port@ab9000611` |
| **RPC Latency** | `session_get` / `torrent_get` (`p95`) | `<= 15 ms` AND `<= 1.10x` `port@ab9000611` |
| **Artifact Size** | Stripped binary / `debian:trixie-slim` image | `<= 8.5 MiB` binary, `<= 95 MiB` image |

---

## 2. `13` `tr-fuzz` LibFuzzer Targets (`fuzz/fuzz_targets/*.rs`)

`fuzz/` (`785`L total, `edition = "2021"`, excluded from workspace) exercises `tr-codec` pure sync decoders. Rule
`fuzz-unsafe` (`F-19`) bans any explicit `unsafe` token across **`100%` of `fuzz/**/*.rs`**.

- **Pure-Rust Runner (`cargo xtask tier t3`, `xtask/src/check.rs`)**: Runs all `13` targets sequentially with pinned
  **`nightly-2026-11-10`**, deterministic **`-seed=20261115`**, and **`>= 1,000,000` runs** per target (`0`
  crashes/OOMs/timeouts), identical to [ci-gates.md](./ci-gates.md). `xtask/src/check.rs` captures each target's exit
  status and **`stderr`**, parses libFuzzer's final `Done <N> runs in ...` summary line from **`stderr`**, **hard-fails
  if exit status != 0 OR summary missing OR `N < 1_000_000`** (catching early `-max_total_time` termination), and
  **propagates every failure across all `13` targets** (unit-tested in `xtask/src/check_tests.rs`):

```sh
cargo xtask tier t3 [--port-image <ref> | --waive-port-bench]
# Invokes per target across all 13 targets sequentially:
cargo +nightly-2026-11-10 fuzz run <target> -- -seed=20261115 -runs=1000000 \
  -max_total_time=3600 -timeout=5 -rss_limit_mb=1024 -max_len=16777217
```
- **Seed Corpora**: `22` files in `upstream/tests/libtransmission/assets/` + `14` files in
  `upstream/tests/utils/assets/` + `crates/tr-harness/data/`.

| # | Target (`fuzz/fuzz_targets/...`) | LOC | Covered `tr_codec` Surface |
|---:|---|---:|---|
| 1 | `bencode.rs` | 55 | `bencode::{decode, decode_prefix, encode}` depth (`512`/`32`/`8`) & round-trip |
| 2 | `metainfo.rs` | 65 | `.torrent` parser, `sanitize_subpath` (`_`/`_.`/`_..`), `makemeta` |
| 3 | `magnet.rs` | 55 | Magnet URI (`btih`/`btmh`) & BEP 9 metadata codecs |
| 4 | `resume.rs` | 60 | `.resume` decoder, corrupt-field migration, `UB-resume-150` bounds |
| 5 | `json_rpc.rs` | 65 | JSON-RPC 2.0 single/batch (`[] -> -32600`), `float_roundtrip`, state files |
| 6 | `compat.rs` | 65 | `Tr4 <-> Tr5` `212` `RPC_KEYS` + `139` `SESSION_KEYS` translator |
| 7 | `bt_wire.rs` | 60 | BitTorrent peer wire frame codec (BEP 3/6/fast-ext, `Bitfield`) |
| 8 | `ltep.rs` | 65 | LTEP handshake, `ut_pex`, `ut_metadata` (`1M`/`32M` caps) |
| 9 | `tracker_udp.rs` | 55 | BEP 15 UDP tracker packet decoder |
| 10 | `dht_msg.rs` | 60 | BEP 5/32 DHT KRPC `ping`/`find_node`/`get_peers`/`announce_peer` |
| 11 | `blocklist.rs` | 55 | Blocklist `.bin` v3 and text/CIDR range parsers, `gzip` cap |
| 12 | `clients.rs` | 50 | `20`-byte peer-ID client identification across `131` rules |
| 13 | `wildmat_url.rs` | 75 | `wildmat` (`ABORT`), `tzif`, `psl`, `upnp_xml`, `ValidChars` `url` (`web-utils.cc:200`) |

---

## 3. `24h` In-Process `soak` (`UdpMode::Relay`)

`tr-harness soak` (`crates/tr-harness/src/soak.rs`) runs `tr-engine` in-process over **`UdpMode::Relay`** (requiring
**`0` `CAP_NET_ADMIN`** and **`0` `tc netem`**) for a continuous **`24h`** stress run:

- **Workload**: `100` active torrents, `200` simulated peers, `16` concurrent RPC clients, `200k`-entry blocklist,
  deterministic fault injection every **`15m`** (UDP drop/reorder/jitter, tracker timeouts, verify/pause/resume,
  speed/group limit shifts, `set_location`), sampled every **`10s`**.

| Signal | Final Binding Acceptance Bar | Hard-Fail Threshold |
|---|---|---|
| **RSS Linear Slope** | `<= 0.20 MiB/h` (least-squares over 24h & tail 6h) | `> 0.25 MiB/h` |
| **RSS Start-to-End Delta** | `<= 8 MiB` | `> 8 MiB` |
| **RSS Peak** | `<= 66 MiB` steady-state (`4 MiB` cache; `64+12+12M` burst) | `> 66 MiB` |
| **OS Threads** | `<= 6` | `> 6` |
| **Open FDs** | `<= 75` steady-state, `<= 346` peak | `> 346` peak |
| **Shutdown Stop** | `<= 8.0s` save-first flush on `SIGTERM` | `> 8.0s` |
| **Integrity & Stability** | `0` panics, `0` SHA-256 errors, `0` `corrupt_ever` | Any panic / hash error |

---

## 4. Manual User-Only `real-torrent` (`NEVER` CI)

`tr-harness real-torrent` (`crates/tr-harness/src/real_torrent.rs`) performs live public BitTorrent acceptance
verification (`D-19090`/`D-19091`):

- **Execution Boundary (`NEVER` CI)**: Live public peer/tracker traffic is strictly **manual user-only** on release
  candidates. CI remains 100% offline/hermetic and invokes `--local-selftest` only inside `docker-smoke` Step 7.
- **Default Sintel Corpus**:
  - Torrent: `sintel.torrent` (`129,302,391` B, `11` files, `128 KiB` pieces)
  - Infohash: `08ada5a7a6183aae1e09d831df6748d566095a10`
  - `.torrent` SHA-256: `4c8fdad0414b4767546a0f92fe3d660a66edc32471874e7a1cfa97120317b84a`
- **Pass Criteria**: `corrupt_ever == 0`, `have_valid == total_size`, per-file **SHA-256 identical to C++ `4.1.4`**,
  and process **exit `0`**.
