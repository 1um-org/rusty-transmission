# COORD 41 handover (track B, cell B41), wave closed

State: cell B41 is on `port` at f3b7f8ac. It was fast-forwarded under target/port.lock, and the lock is released. D- block D-4700..D-4799: used D-4700, 4710, 4711, 4720, 4721, 4730 and 4790. inflight-B.txt: idle.

Done:
- docker-ci on port 0629ecfd (D-4700): DOCKER-CI PASS. arm64 build ok, smoke PASS; amd64 build ok, smoke PASS. This is the batch run for B04, B05, B07 and B09, and the check of B31. Logs: ci-logs/docker-ci-B41-0629ecfd.log and docker-{build,smoke}-B41-0629ecfd-{arm64,amd64}.log.
- UNS-12 (D-4710, cfdf5f25 + 97aace36): owned-stack `tr_variant_builder` shared by the benc and JSON parsers, a recursive JsonWriter, `tr_variantDictFind -> Option<&mut>`, and safe `Option<&CStr>` Val and interned_string overloads. Unsafe in its files went from 39 to 2. The quark item needed no change: quark.rs already had 0 unsafe after A39 (D-4711).
- RW-11 (D-4720, c159d54e): cache.rs is rewritten over BTreeMap with a Result core and thin i32 adapters. Callers are unchanged. The differential test `cacheRewriteMatchesOldImplementation` runs against a test-only oracle of the old cache. Unsafe in cache.rs went from 4 to 1; cache_test went from 5 to 9 because of the oracle (accepted in D-4721).
- RW-26 (D-4730, c8cf803b): edit.rs is rewritten with one `for_each_tracker` with Keep/Replace/Remove, a typed `Opt` enum and 12 golden tests. DEV edit.001 is withdrawn.
- Cell gate (D-4790) on af38a269. G0 ci-logs/ci-B41b.log: 1195/0/12 summed (port 1182/0/12), unsafe 3363 to 3327, devcheck 0. GP and GRPC equal B31b. GK equals B31b on normalised differences (57/41). GS 7/7 PASS.

Next / deferred:
- The `*const c_char` Val impls are kept for rpcimpl.rs:1084-1274, 1553, 2664-2666 and tests/rpc_test.rs (track C). `operator_ne__3(*const c_char)` is kept for torrent.rs:5235. See docs/audit/batches/B41/UNS12-fixer-note.md.
- cache.rs: the last unsafe is in `torrent_of`, which uses the raw `tr_torrents::get` (torrents.rs, track C). The unused torrents param of `Cache::new` needs session.rs:8292. Callers in session.rs, inout.rs, peer_msgs.rs, webseed.rs and move_test.rs could move to the Result API.
- The B31 leftovers in coord-31.md still apply: the bandwidth owners in torrent.rs and session.rs, and the miri.sh filter.

Cleanup (D-665): free disk was 36 GiB at wave start, 70 GiB before cleanup and 75 GiB after. Removed:
- Worktrees B41, B41-UNS12, B41-RW11, B41-RW26 and B41-dci, with their build and scratch dirs, and the copy root target/b41-gate-copy.
- Branches B41 f3b7f8ac (= port), B41-UNS12 f1fb3696, B41-RW11 b3e27203 and B41-RW26 78bd34c7 (content landed by rebase).
- `docker compose -p swb down -v` was run by gate worker 2. No B41 containers are left, and no per-cell images were made.

Gotchas:
- A39's test f0d60455 (quark_test.rs) called the old raw interned_string overloads, so the first G0 failed to build (ci-B41.log, rc 101). I fixed the call shape in 97aace36. Before a gate, check for new callers that landed on port after a rebase.
- The detailed disk-compat report lives in the copy root (ci-logs/disk-compat-p4*.log there), and it was deleted with that root. Only the summary is in ci-logs/disk-compat-B41.log. Next time, copy the report out before deleting the root.
- The gate worker 2 brief started GS when ci-B41.log.rc appeared, so GS ran while round-2 G0 ran. That was within quota, and both passed.
- The heavyB4 and heavyB5 slots are free. heavyB.lock and heavyB1.lock are stale; I left them alone.
