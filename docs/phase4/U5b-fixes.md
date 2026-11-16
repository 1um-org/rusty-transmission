# Phase 4 U5b: fixes for F-U5-1 and F-U5-2

Run 2026-11-16 (host macOS, Docker, aarch64 images). Tool input for the coordinator. Findings are in `docs/phase4/U5-swarm.md` section 6. Evidence: `ci-logs/swarm-p4-*-u5b*.log` (driver output, tracker, daemon logs, container exit states).

## 1. F-U5-2: garbage LTEP `v` (client_name)

**Cause (confirmed by reading the code).** Upstream `peer-msgs.cc:1201`: `tr_variantDictAddStrView(&val, TR_KEY_v, TR_NAME " " USERAGENT_PREFIX);`, a string-literal concatenation, so the view the variant stores (`tr_variant::unmanaged_string`, a `string_view` alternative) points at static storage. The Rust port had `tr_variantDictAddStrView(Some(&mut val), TR_KEY_v, &[TR_NAME, b" ", USERAGENT_PREFIX].concat())` (`peer_msgs.rs:2796`): `unmanaged_string` stores `val as *const [u8]`, the temporary `Vec` was freed at the end of the statement, so the stored view dangled and the bencoded handshake was serialised from freed heap.

**Change.** `crates/libtransmission/src/peer_msgs.rs:2796-2798`, `// [deviation: peer_msgs.462]` (category `compile`): a function-local `static LTEP_V: std::sync::OnceLock<Vec<u8>>`, filled once with the same `[TR_NAME, b" ", USERAGENT_PREFIX].concat()` and passed as the view; the `// <original line>` comment is kept. `TR_NAME` and `USERAGENT_PREFIX` are separate `&[u8]` consts, so a `'static` byte string literal cannot be built from them without a const concat; `OnceLock` gives the same lifetime as the literal (process lifetime, one allocation).

**Other instances searched, none found.** Every place that stores a view or raw pointer to something that must outlive the call was checked:
- `tr_variantDictAddStrView` / `tr_variantListAddStrView`: the only non-test caller is `peer_msgs.rs` (this fix).
- every `tr_variant::unmanaged_string(...)` call (daemon, api_compat, resume, rpcimpl, serializer, remote): arguments are literals/constants, quark strings, interned strings, or members of a live torrent/settings object that outlive the local variant (same as upstream); `variant_benc.rs:297` / `variant_json.rs:197` view the parser input (the existing `[gap]`).
- every `.concat()`/`bformat!`/`format!` in non-test code (list: `remote.rs:126,3600,4176`, `session.rs:6725,6734,7939,7957,7970`, `torrent_metainfo.rs:565`, `tr_lpd.rs:301`, `makemeta.rs:1004`): all produce owned values (`Vec`, owning `try_emplace`/`new__2`, a `Path` used within the call). `makemeta.rs:1004` (`created_by`) goes through the owning `try_emplace`, not a view.
- every `*const [u8]` field: `tau_tracker` (interned announce URL), `AnnounceHandler.log_name_`, `tr_session__init_data.config_dir` (blocking call, parameter outlives it), `tr_tracker_event.text` (stack local, synchronous callback), `torrent.rs:5092,5103`, `resume.rs:924-944` (torrent subpaths): all point at data that outlives the holder.
- libcurl options that do not copy: `CURLOPT_POSTFIELDS` is already bound to a local (`remote.362`), `CURLOPT_HTTPHEADER` slist is freed at cleanup, `CURLOPT_USERAGENT/URL/USERPWD/COOKIE/PROXY` copy.

## 2. F-U5-1: `RefCell already mutably borrowed` in `tr_bandwidth::clamp`

**Cause confirmed.** Threads touching the session's `top_bandwidth_.band_`:
- session (libevent) thread: `bandwidth_pulse` -> `allocate` -> `phase_one` -> `flush` -> `try_write`/`try_read` -> `clamp` (borrow), `notify_bandwidth_consumed`, plus RPC (`session_stats`, torrent rate fields), all on the session thread.
- daemon main thread: the libevent timer `periodic_update` (daemon.cc:388-391, 459-463; one-second `status_ev` created at daemon.cc:1006) -> `tr_daemon::report_status` (`daemon.cc:444-457`) -> `tr_sessionGetRawSpeed_KBps(my_session_, ...)`. Upstream `session.cc:1418-1422`: `return session->top_bandwidth_.get_raw_speed(0, dir).count(KByps);` with no marshalling to the session thread and no lock. `get_raw_speed` is `const` but writes the mutable rate cache (`get_speed` updates `cache_`/`cache_time_`; `bandwidth.h:142-146`, member `mutable std::array<Band, 2> band_` at `bandwidth.h:271`). Upstream therefore reads cross-thread, a benign data race.
- The Rust `bandwidth.002` mapping (`band_` is a `RefCell`, `get_raw_speed` does `borrow_mut()`) turns that race into a runtime error: the daemon thread's `borrow_mut()` on the top bandwidth overlaps a session-thread `borrow()` in `clamp` (frame 3 of the abort: parent chain peer -> torrent -> session), or the reverse (the session thread's `clamp` hits the daemon thread's live `borrow_mut()`, the observed abort); the panic in the extern "C" timer callback is `panic in a function that cannot unwind` (abort, exit 133). The timing of a one-second timer against a busy pulse explains the intermittent rate (1-in-3 to 5-in-5 depending on traffic). Confirmed by the fix below removing the abort in 10 of 10 runs; I did not run the "no report_status" experiment because the fix makes it unnecessary.

**Decision.** Upstream does not marshal, so there is nothing to mirror. Marshalling the read onto the session thread in Rust (`run_in_session_thread` plus a blocking wait from the daemon timer) would add a blocking wait to the daemon's main loop (shutdown deadlock risk: the session thread may be stopping) and change daemon.cc/session.cc structure. The smallest sound change is a lock: the cross-thread read is a short critical section on a field that already needs interior mutability.

**Change.** `crates/libtransmission/src/bandwidth.rs`: `band_` is `std::sync::Mutex<[tr_bandwidth__Band; 2]>` (field line 507, ctor 677), `// [deviation: bandwidth.006]` stacked under the existing `bandwidth.002` tag on both lines. Every access takes `lock().unwrap()`: the const getters (237, 252, 290, 347, 382), `clamp` (1016, 1018, 1025, each guard a temporary dropped before the next lock, and clamp never holds a guard across the recursive parent call), and the `&mut self` methods that used `get_mut()` (setters 268, 326, 364; `allocate`/`phase_one` block 805; `notify_bandwidth_consumed` 1047, where the guard lives to the end of the function and the parent is a different Mutex, locked after the child, never the reverse, and the daemon thread only locks the top object, so no lock-order cycle). The `&mut self` methods lock too (rather than keeping `get_mut()`) because `notify_bandwidth_consumed` writes `raw_`/`piece_`, the fields the daemon thread's `get_speed` writes. `DEVIATIONS.md`: `DEV bandwidth.006` (category `compile`) and `CORRECTION bandwidth.002`. No `unsafe` touched, no SAFETY notes needed. `RefCell` is `!Sync`, `Mutex` makes `top_bandwidth_` safe to read from the daemon thread; upstream's race on the rate cache is gone as a side effect.

**Other cross-thread `RefCell`/`Cell` access.**
- `peer_io.rs`, `session.rs`: no `RefCell`/`Cell` at all. `bandwidth.rs`: the only other `RefCell` is the `thread_local!` urbg (per thread, never shared).
- Daemon main-thread calls into libtransmission (`daemon.rs`): `tr_sessionGetRawSpeed_KBps` (fixed here), `tr_sessionSet`/`tr_sessionReloadBlocklists`/`tr_sessionClose` (marshal to the session thread upstream), `tr_sessionGetConfigDir`, `tr_sessionConfigDirIsContended`, `tr_sessionSaveSettings`, `tr_sessionLoadTorrents` (same as upstream, not a RefCell path). The RPC rate/stat fields, web/curl callbacks and DHT/UDP handlers run on the session thread (or marshal to it).
- Not fixed, recorded (a plain `Cell`, no borrow flag, no panic; the race is in upstream too): `completion.rs` `size_when_done_` / `has_valid_` (`Cell<Option<u64>>` caches) are written by the verify worker thread through `tr_torrent::VerifyMediator::on_piece_checked` -> `set_has_piece` (`torrent.cc:1664-1675`, "usually called from tr_verify_worker's thread") while the session thread may read them (RPC, `tr_torrentStat`). Worth a miri/TSAN pass in a later unit.
- `RefCell` that exist but are session-thread only (checked by call path, not by running): `torrent.rs:2806` `eta_speed_`, `blocklist.rs:216` `rules_`, `peer_mgr.rs:3316` swarm `stats`; the `Cell` counters of `cache.rs` and `session_id.rs`.

## 3. Swarm rerun (release build of this tree, `target/linux/release`)

Another worker had uncommitted edits in `docker/swarm/compose.yml`, `scripts/swarm.sh`, `tools/swarm/*` during the run; these were left alone and used as they stood.

| scenario | before | after |
|---|---|---|
| `mixed` (5 runs) | FAIL 5 of 5 (rs1 abort) | **PASS 5 of 5**, each 5 of 5 rounds, about 87 s |
| `limit-rs-rs` (5 runs) | FAIL in 3 of 9 | **PASS 5 of 5** (1 round each, about 28.5 s) |
| `rs-to-ref` (1 run) | PASS | **PASS**, 5 of 5 rounds, 69.5 s |

No `panicked` or `already mutably` in any of the 11 logs, no container with a non-zero exit. `client_name` of every Rust peer as seen by the other daemon (`peers_seen.*.client_names` in `target/swarm/out/{rs-to-ref,mixed,limit-rs-rs}.json`): `["Transmission 4.1.4"]` (before: random bytes). Logs: `ci-logs/swarm-p4-mixed-u5b-r1..r5.log`, `swarm-p4-limit-rs-rs-u5b-r1..r5.log`, `swarm-p4-rs-to-ref-u5b.log`.

## 4. Checks

- `cargo fmt --all --check`: clean for all crates; the only diffs are in U9's uncommitted `tools/difftest/src/bin/difftest-peer.rs` and `difftest_peer/session_modes.rs` (not mine).
- `cargo clippy --workspace --exclude difftest --all-targets -- -D warnings`: clean. With `difftest` included it fails on U9's `difftest-peer` (`clippy::arc_with_non_send_sync`), also not mine; re-run the full command once U9 commits.
- `cargo test --workspace --exclude difftest`: 741 passed, 0 failed, 14 ignored.
- line-check (as `scripts/ci-inner.sh` step e, 163 translated files): all OK, exit 0.
- `scripts/count-unsafe.sh`: no MISSING (totals unsafe=4263, SAFETY=4247; the script reports zero MISSING lines).
- `python3 tools/devcheck/devcheck.py`: 1431 DEV rows, findings 0.

## 5. Regression tests to write (not written here)

**F-U5-2 (peer_msgs).** Unit test: exercise the LTEP handshake builder (`tr_peerMsgsImpl` `send_ltep_handshake`, or the smallest function that reaches `peer_msgs.rs:2796` with a captured outbound message), then force heap reuse before serialising (allocate and fill several `Vec<u8>` of a few dozen bytes with `0xAA` after the `tr_variantDictAddStrView` call and before `tr_variantToBuf`/the send), decode the bencoded payload, and assert `m["v"] == b"Transmission 4.1.4"` (and equal to `TR_NAME` + `" "` + `USERAGENT_PREFIX`). On the old code this reads freed memory and fails (or fails under ASAN/miri as use-after-free); repeat 1000 times. Also a swarm assertion: in `rs-to-ref`/`rs-to-rs` every `client_names` entry equals `Transmission 4.1.4` (add to the `transfer` checks).

**F-U5-1 (bandwidth).** Unit test in the bandwidth test module: build `session -> torrent -> peer` bandwidth objects (`tr_bandwidth::new(Some(parent), ..)`, limits set so `is_limited` is true on each), start a second thread that calls `parent.get_raw_speed(0, TR_UP)`, `get_raw_speed(0, TR_DOWN)` and `get_piece_speed(0, ..)` in a tight loop (pass the `*const tr_bandwidth` wrapped in a `Send` newtype, and join before the objects drop), while the test thread loops `clamp(dir, n)` on the leaf, `notify_bandwidth_consumed` on the leaf and `allocate`/`phase_one` on the root for ~1 to 2 s. Expect no panic and plausible values (`clamp <= n`). On the old code (`RefCell`) this panics with `already mutably borrowed` / `already borrowed` within milliseconds. A second test: with the lock, two threads interleaving `clamp` on children of one parent finish (guards against a lock-order deadlock). System-level: `scripts/swarm.sh mixed limit-rs-rs` (five runs each) must pass with no `panicked` in any daemon log; the swarm scenario `mixed` is the existing regression for the abort.
