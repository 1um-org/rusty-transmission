# Phase 4 U10c: why the Rust daemons use about 3.5x the CPU of the reference in the soak

Tool input for the coordinator. Run 2026-11-16 on the host used for the soak (aarch64 Docker VM, OrbStack kernel 7.0, 10 CPUs), without touching the running soak (`soak-*`, `target/soak*` not read except `samples.csv`). Rust binary: `target/linux-u10c/release/transmission-daemon` (HEAD `706cdd5`, default release profile plus `CARGO_PROFILE_RELEASE_DEBUG=true`; the soak binary was built from slightly older sources, the code path is the same). Reference: `rusty-transmission/reference:4.1.4` (RelWithDebInfo). Own compose project `u10c` (`scripts/u10c.sh`, same compose file and settings as the U5 swarm, dead-end route so uTP works, PEX on, uTP on, encryption preferred, tracker interval 30 s), containers `u10c-*`, torn down at the end. Raw data: `ci-logs/u10c/*.json` (per window and per daemon), `ci-logs/u10c/flat-*.txt` (profiles), `ci-logs/u10c/bench*` (micro-benchmarks).

## 1. Answer

**One class-A defect explains the gap:** the Diffie-Hellman exponentiation of the MSE (encrypted peer) handshake runs on `shim::wide::powm`, whose modular reduction `shim::wide::rem` is a bit-by-bit long division. One 768-bit `powm` takes **4.1 to 4.4 ms** in Rust against **0.21 ms** for the upstream header (`third-party/wide-integer`, same operation, g++ -O2) and 0.037 ms for OpenSSL `BN_mod_exp`: about 20x slower than upstream. It runs on the single session thread (event loop), twice per encrypted connection. In the profile of the worst case it is **90.5 % self time** (`rem`) and 91.4 % inclusive (`powm`). Everything else costs the same as upstream: idle, per-RPC and per-byte CPU are equal or lower in Rust. The extra CPU is therefore **per connection attempt** (per handshake), not idle, per-torrent, per-byte or per-RPC.

## 2. Measurements (CPU seconds per minute, utime+stime of pid 1, 100 Hz ticks)

Windows of 120 to 185 s, all four daemons in the same window (`tools/u10c/measure.py`; the daemons' only thread that works is the session thread, `threads=3`). `ref1`/`rs1` are the daemons holding the seeds, `ref2`/`rs2` the other side.

| scenario | ref1 | rs1 | ref2 | rs2 | Rust/ref |
|---|---|---|---|---|---|
| p0 idle, no torrents (185 s) | 0.029 | 0.033 | 0.036 | 0.036 | 1.1 to 1.0 |
| p2a: 20 idle seeding torrents (2 MiB each) on ref1 and rs1 only, no RPC (153 s) | 0.094 | **0.636** | 0.020 | 0.024 | **6.8** (idle daemons without torrents: 1.2) |
| p2b: same, RPC polling every 2 s (`session_stats` + `torrent_get` of 19 fields for all torrents, on all four) (122 s) | 0.113 | 0.550 | 0.034 | 0.039 | 4.9 (polling adds nothing measurable to either) |
| p2c: same as p2a with perf-stat probes on `DH::publicKey`/`setPeerPublicKey` (153 s) | 0.125 | 0.660 | 0.031 | 0.035 | 5.3 |
| p2d/p2e: same, `encryption` tolerated / preferred (153 s) | 0.071 / 0.094 | 0.456 / 0.546 | 0.020 / 0.027 | 0.016 / 0.031 | 6.4 / 5.8 |
| p4: 20 torrents seeded on ref1+rs1, leeched at 5 kB/s by ref2+rs2 (about 58 connected peers each, polling every 2 s) (153 s) | 0.157 | 0.595 | 0.141 | 0.235 | 3.8 (seeders), 1.7 (leechers) |
| p3a: one 256 MiB torrent, seeders ref1+rs1 limited to 2000 kB/s, leechers ref2+rs2 (95 s transfer), CPU seconds for the whole window | 2.18 | 1.86 | 2.85 | 2.27 | 0.85 / 0.80 |
| p3b: same, unlimited (14 s transfer, 256 MiB to each leecher), CPU seconds in the window | 1.67 | 1.13 | 1.54 | 0.97 | 0.68 / 0.63 |

Reading: no idle overhead (p0), no RPC overhead (p2a vs p2b), no per-byte overhead (p3: Rust is cheaper; `peer_io::write_bytes`, kernel I/O and `tr_ioTestPiece` dominate its transfer profile, `ci-logs/u10c/flat-rs1-transfer.txt`). The gap appears when torrents exist that keep making connections: with 20 torrents seeded on two daemons that are both seeds, the tracker hands each daemon the other one on every announce, every attempt opens an (encrypted) connection that is dropped after the handshake. That is also what the soak does all day (28 torrents, PEX on, 50 peers). Seeders with only seeds around them are the worst case (6.8x); a long transfer dilutes the effect (soak: 3.5x).

Connection count is the same in both implementations (perf uprobes on `DH::publicKey`/`setPeerPublicKey`, 120 s, same state): **rs1 88 + 85, ref1 109 + 91** calls. rs1 (p2c, 153 s) 145 + 135 calls x 4.25 ms = 1.2 s of its 1.69 s CPU. So Rust does not connect more often; each handshake is 20x more expensive.

Setting `encryption` to tolerated on all four daemons reduces the cost only partly (p2d: rs1 0.46 against 0.55 to 0.66): a perf call-chain on rs1 in that mode still shows incoming uTP handshakes entering `DH::publicKey`/`setPeerPublicKey` (the cause, for example a peer retrying with encryption after a plain attempt, was not investigated), so it is no workaround.

## 3. Micro-benchmark of the DH arithmetic (`ci-logs/u10c/bench*`)

| implementation | one 768-bit modular exponentiation with a 160-bit exponent |
|---|---|
| Rust `shim::wide::powm` (through `peer_mse::DH::publicKey` / `setPeerPublicKey`, release) | **4.12 ms / 4.41 ms** (n = 200 each) |
| upstream `math::wide_integer::powm` (header from `upstream/third-party/wide-integer`, g++ -O2 -DNDEBUG, limb type uint64 for the 768-bit key as in `peer-mse.cc`) | 0.213 ms (n = 300) |
| OpenSSL `BN_mod_exp` (libcrypto of the dev image) | 0.0365 ms (n = 2000) |

Per handshake there are two (one `publicKey`, one `setPeerPublicKey`): 8.5 ms Rust, 0.43 ms upstream, on the one event-loop thread, so a burst of connections also stalls all network I/O of the daemon for that long.

## 4. Profile (perf record -F 499 -g, 90 s on the idle seeder rs1 in the p2c state, 336 samples; `ci-logs/u10c/flat-rs1-churn.txt`)

perf works in a privileged sidecar container joined with `--pid container:u10c-rs1-1` and the binary mounted at the same path (`docker/u10c/Dockerfile.prof`: dev image plus linux-perf). Rust symbols demangled with `c++filt -s rust` (`tools/u10c/flat.py`).

Top 15 by self time:

| % | frame |
|---|---|
| 90.5 | `libtransmission::shim::wide::rem` (`crates/libtransmission/src/shim/wide.rs:248`) |
| 5.1 | [unknown] (kernel / unresolved) |
| 0.9 | `libtransmission::shim::wide::mul` |
| 0.6 | `peer_msgs::tr_peerMsgsImpl::add_next_block` |
| 0.3 each | `peer_io::tr_peerIo::event_disable`, `alloc::raw_vec::do_reserve_and_handle`, `handshake::tr_handshake::can_read`, `event_queue_remove_timeout`, `web_utils::tr_urlParse`, `epoll_ctl`, `UTPSocket::check_timeouts`, `timer_ev::EvTimer::start_single_shot`, `Vec<(i32, tr_socket_address)>::from_iter`, `drop_glue<Box<tr_bandwidth>>` |

Top 15 by inclusive time (callers up to the thread start left out where trivial):

| % | frame |
|---|---|
| 98.8 | `event_base_loop` / `session_thread::tr_session_thread_impl::session_thread_func` |
| 97.9 | `event_process_active_single_queue` |
| 91.4 | `shim::wide::powm::<768, 160>` |
| 90.5 | `shim::wide::rem` |
| 89.9 | `peer_io::tr_peerIo::can_read_wrapper` |
| 89.6 | `handshake::tr_handshake::can_read` |
| 69.6 | `timer_ev::EvTimer::onTimer` |
| 68.8 | `peer_mgr::tr_peerMgr::bandwidth_pulse` |
| 64.9 | `peer_io::tr_peerIo::try_read` (TCP path) |
| 64.0 | `bandwidth::tr_bandwidth::allocate` |
| 46.1 | `peer_mse::DH::publicKey` (via `handshake::send_public_key_and_pad`) |
| 45.2 | `peer_mse::DH::setPeerPublicKey` |
| 26.2 | `tr_udp::event_callback` / `utp_process_udp` (uTP path into the same handshake) |
| 25.6 | `peer_io::tr_peerIo::utp_init::utp_on_read` |

Reference daemon in the same state (`ci-logs/u10c/flat-ref1-churn.txt`, 46 samples only because it needs so little CPU): `math::wide_integer::powm` 30 % inclusive (`eval_divide_knuth` 26 %), `tr_handshake::send_ya`/`read_yb` 15 % each. Without the DH frames the two daemons use the same CPU (Rust: 336 - 307 = 29 samples in 90 s; reference: 46 - 14 = 32 samples in 90 s).

For a transfer (rs1 seeding at 1.5 MB/s, `flat-rs1-transfer.txt`, 554 samples in 60 s): kernel block I/O completion and `peer_io::tr_peerIo::write_bytes` (socket write) lead; `peer_msgs::add_next_block` -> `torrent::check_piece` -> `inout::tr_ioTestPiece` (first read of each piece is hash-checked) is 38.6 % inclusive; `shim::wide::rem` 2.2 %. No hotspot that differs from upstream.

## 5. Findings

| id | class | finding | fix proposal |
|---|---|---|---|
| F-U10c-1 | **A (real defect)** | `shim::wide::rem` (`crates/libtransmission/src/shim/wide.rs:248`) reduces modulo with a bit-by-bit shift-and-subtract (1536 iterations of a limb-wise shift, compare and subtract per call), and `powm` (`:276`) calls it, plus a fresh `Vec` per `mul`/`rem`, 240 times per exponentiation. Upstream counterpart: `math::wide_integer::powm` -> `eval_divide_knuth` (`peer-mse.cc:100`, `:109`; DEV peer_mse.007/.008 record the replacement but not the speed). 20x slower than upstream, 4.25 ms on the session thread per call, 8.5 ms per MSE handshake; this is 90 % of the daemon's CPU whenever peers connect and the whole 3.5x soak difference. | In order of preference: (1) replace `powm` body by OpenSSL `BN_mod_exp` through `tr-openssl-sys` (already linked, crypto is OpenSSL by owner decision; 0.037 ms, 115x faster, reuse is allowed for a RULEBOOK 5.5 replaced library; keep the `UintWide` API and the known-answer tests `dh_known_answers`, `powm_small_cases`); or (2) keep pure Rust but reduce with Knuth algorithm D on `u64` limbs (u128 intermediates), or Montgomery multiplication (the prime is odd), without per-step allocation: expected parity with upstream (about 0.2 ms). Add a regression test with a time bound (for example 200 `publicKey` calls under 1 s in release). Expected effect: rs1 in p2a from 0.64 to about 0.1 s/min (the ratio to the reference falls to about 1), and the soak's Rust daemons to about the reference's CPU. |
| F-U10c-2 | B (faithful) | First read of a piece for upload verifies it (`check_piece` -> `tr_ioTestPiece`), 38 % of the seeder's time during a transfer. | None: upstream behaviour (`peer-msgs.cc add_next_block`, `torrent.cc:1996`), the reference does the same. |
| F-U10c-3 | B | Idle RSS 14 MiB against 6 MiB (not CPU). | Not investigated here; Rust std/allocator and the shim `Global` tables; no action for this unit. |
| (none) | - | No busy loop, no mis-set timer (idle 0.03 s/min on both), no per-RPC cost (polling every 2 s with all fields adds nothing), no debug-only code compiled in (the release build behaves like the reference outside the DH). | - |

Verification note for the fix: the deterministic check is the micro-benchmark `ci-logs/u10c/bench-rust-main.rs` (crate `bench-Cargo.toml`, path dependency on `crates/libtransmission`) and the p2a window (`scripts/u10c.sh up`, `drv seed 20 ref1,rs1`, `python3 tools/u10c/measure.py p2a 150`).

## 6. Method and how to repeat

```
docker build -t u10c-prof -f docker/u10c/Dockerfile.prof docker/u10c        # perf, gdb, eu-stack, c++filt
CARGO_PROFILE_RELEASE_DEBUG=true scripts/dev.sh env CARGO_PROFILE_RELEASE_DEBUG=true CARGO_TARGET_DIR=/w/target/linux-u10c cargo build --release -p daemon -p utils
scripts/u10c.sh up                                  # project u10c: tracker ref1 ref2 rs1 rs2, baseline settings
scripts/u10c.sh drv seed 20 ref1,rs1                # 20 seeds on ref1 and rs1
python3 tools/u10c/measure.py p2a 150 --interval 10 # CPU per daemon and thread over the window
docker run --rm --privileged --pid container:u10c-rs1-1 -v $PWD/target/linux-u10c/release:/rt:ro -v $PWD:/w u10c-prof \
  sh -c 'perf record -F 499 -g -p 1 -o /w/target/u10c/perf/rs1.data -- sleep 90; python3 /w/tools/u10c/flat.py /w/target/u10c/perf/rs1.data 15'
scripts/u10c.sh down
```
Counting calls: `perf probe -x /rt/transmission-daemon -a dhpub=<mangled DH::publicKey>` then `perf stat -e probe_transmission:dhpub -p 1`; for the reference a raw uprobe on `/proc/1/root/usr/local/bin/transmission-daemon:<symbol offset>` through `tracefs/uprobe_events` (a copy of the binary has another inode and never fires). Probes were removed afterwards.

Caveats: single runs per window (no repeats; the p2 variants a to e repeat the same state five times and agree within 0.45 to 0.66 s/min for Rust and 0.07 to 0.13 for the reference); the comparison is on one aarch64 host; the first p3a attempt timed out because the 5 kB/s download limit of p4 was still set on the leechers (driver bug, fixed, rerun reported); the soak itself was not sampled beyond its `samples.csv` (CPU grows linearly there: rs1 1.8 s/min in the first half hour and 2.06 s/min over two hours, ref1 0.5 and 0.56 s/min).
