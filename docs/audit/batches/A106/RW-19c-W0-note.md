# RW-19c wave 2, stage W0 note: goldens (A106, worker 106-W0)

Base: A106-RD19 (15212a09 + design 90a564fd + review 96fe1d19), branch A106-W0. New file
`crates/libtransmission/src/tests/rw19c_wave2_regress.rs`, one appended line `pub mod rw19c_wave2_regress;` in `src/tests/mod.rs`.
No product line changed (mutations were temporary; see below). Runner: `rw19c-w0-mutate.sh` (in the container).

## Goldens (7: W1, W2, W4, W4b, W5, W7, W8)
| id | test (libtransmission name) | pins |
|---|---|---|
| W1 | `SessionTest_rw19c_w2_fetch_tagged_with_live_torrent_completes` | `clamp` through the web mediator admits a live torrent's tag: (200, "rw19c-w2") |
| W2 | `SessionTest_rw19c_w2_fetch_tagged_with_unknown_torrent_never_admits_bytes` | unknown tag: every body write paused, body empty |
| W4 | `rw19c_w2_fetch_binds_to_session_bind_address_v4` (linux) | `bind_address_V4` forwarded: peer 127.0.0.2 |
| W4b | `rw19c_w2_fetch_binds_to_session_bind_address_v6` (linux, runtime skip without `::1`) | `bind_address_V6` forwarded (review SF-1): bind to the non-local `::2` fails the fetch, no connection reaches the `[::1]` listener |
| W5 | `SessionTest_rw19c_w2_lpd_announce_reaches_owned_mediator` | LPD upkeep reads `allowsLPD`/`torrents` and writes `setNextAnnounceTime` back (now+240) |
| W7 | `SessionTest_rw19c_w2_rpc_torrent_ids_by_id_hash_and_all` | rpcimpl.rs:339 table: ids by number, by hash (no dedupe, unknown skipped), all |
| W8 | `SessionTest_rw19c_w2_rpc_recently_active_reports_removed_id` | rpcimpl.rs:889 `removedSince` reports the removed id |

## Deviations from the design
- W2: the design expected `status != 200`. Measured on the base: `(200, [])` (curl read the 200 head; the paused body never arrives and the
  3 s timeout ends the task). The golden asserts the empty body only (the status is the server's).
- W4b added (review SF-1). The container has an IPv6 loopback, so it runs (not skipped) there.
- W5: the time check is a range `[t0+240, t1+240]` around the constructor call (cached `tr_time()` may tick).
- Mutations applied to a copy-restored file: the worktree's `.git` points at the host path, so git does not work in the container. The script
  saves the three product files, restores with `cp`, shows `diff -U0` per mutation and ends with `cmp` of all three against the saved base;
  the host checked `git status` clean on the product files afterwards (a first run without this saved/restored state accumulated mutations
  and was discarded; its log was overwritten).
- MW3 runs under an outer `timeout 120` in the container; exit 124 counts as killed (review MF-2). MW5b is at tr_lpd.rs:1100 (review MF-1).
- Extra mutation MW4b (session.rs:4020, `bind_address_V6` `return None;`) kills W4b.

## Base runs and mutations
Base: 7 passed, 0 failed, 3 runs (2 default threads, 1 `--test-threads=1`): `RW-19c-W0-pass.log`.
Mutations: `RW-19c-W0-mutations.log` (id, file:line, diff, failing test, verdict per mutation). Table: see SUMMARY there; result column below.

| id | golden | file:line | edit | result |
|---|---|---|---|---|
| MW1a | W1 | session.rs:4043 | `Some(tor) => tor.clamp(..)` -> `Some(_) => 0` | killed |
| MW1b | W1 | session.rs:4040 | `bandwidth_share(torrent_id + 1)` | killed |
| MW2 | W2 | session.rs:4043 | `None => byte_count` | killed |
| MW3 | bug54 session test | session.rs:4082 | `shim::time_now()` -> `0` | killed (timeout 124, container) |
| MW4 | W4 | session.rs:4000 | `return None;` | killed |
| MW4b | W4b (extra) | session.rs:4020 | `return None;` | killed |
| MW5a | W5 | tr_lpd.rs:1198 | delete the setNextAnnounceTime call | killed |
| MW5b | W5 | tr_lpd.rs:1100 | `if self.mediator().allowsLPD() {` | killed |
| MR1 | W7 | rpcimpl.rs:346 | `torrents.get(id + 1)` | killed |
| MR2 | W7 | rpcimpl.rs:355 | `tor = std::ptr::null_mut()` | killed |
| MR3 | W7 | rpcimpl.rs:372 | `Vec::new()` | killed |
| MR4 | W8 | rpcimpl.rs:889 | `removedSince(cutoff + 1_000_000)` | killed |

Killed 12/12 (the 11 named + MW4b). Product files verified identical to the base after the run (`cmp` in the log; host `git status` clean).

## Test unsafe
`grep -c '\bunsafe\b'` on the new file: 11 (+11 blocks: each with its own SAFETY) (design +14, range +12..+20). Every block has its own `// SAFETY:` directly above. Production 0.
