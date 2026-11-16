# Phase 6 WIP (Rust improvements)

Live state for the Phase 6 COORD. Brief: `handover/coord-brief-phase-6.md`. Baseline tag `port-1to1-baseline` = 31c323b (local only). Decisions D-601+.

## Exit checklist (D-601; PLAN §4 Phase 6 has no exit line, this one is binding)

- Z1. Every unit of batches 1-3 below integrated on `port` with gates G1-G5, or deferred with a reason in DECISIONS.
- Z2. `unsafe` metric (PLAN §3 rule 6): baseline vs final, excluding and including `shim/`, per module; no module grows; 0 MISSING SAFETY.
- Z3. Phase 4/5 carried items: UB-peer_io-001 fixed with a regression test; cross-thread `Cell`s in `completion.rs` fixed; UPSTREAM_BUGS triage done and the "fix" set fixed with regression tests; Miri re-run on the carried list with no new UB.
- Z4. `Result`-based errors, concurrency/API changes and "replace a kept C library" each considered with a recorded decision (pilot where done).
- Z5. Final VR on HEAD: `scripts/ci.sh` PASS; tests passed >= baseline, 0 failed, ignored <= baseline; all Phase 4 differential suites re-run (parsers, lib, peer, rpc-diff, disk-compat, swarm subset, miri, asan smoke) matching the reference except recorded bug-fix differences; `NO_CACHE=1 scripts/docker-ci.sh` PASS on arm64 and amd64.
- Z6. LEDGER/DECISIONS name every module whose 1:1 mapping was dropped; `handover/phase-6.md` written.

## Worker toolkit (D-602)

```
MAIN=/Users/amartins/Desktop/1um/rusty-transmission
U=<unit>                      # e.g. u1
WT=$MAIN/target/wt/p6-$U
git -C $MAIN worktree add -b p6-$U $WT port        # once; reuse if it exists
RUN="timeout 5400 docker run --rm -i --name p6-$U-build -v $WT:/w -v $MAIN/upstream:/w/upstream:ro \
  -v rusty-transmission-cargo-registry:/usr/local/cargo/registry -w /w \
  -e CARGO_TARGET_DIR=/w/target/linux -e CARGO_BUILD_JOBS=3 rusty-transmission/dev:latest"
$RUN cargo test -p libtransmission <filter>                       # inner loop
$RUN bash /w/scripts/ci-inner.sh > $MAIN/ci-logs/ci-p6-$U.log 2>&1  # full gate G2 (last line must show CI PASSED)
```
Workers commit on `p6-$U` in `$WT`; deviation / ledger / upstream-bug rows go into `docs/phase6/$U.md` (in the worktree commit), not into the shared files. Integration (main tree, `port`, `target/linux`): cherry-pick, append rows, `scripts/ci.sh`, G3 checks, commit. **Authoritative commands: `docs/phase6/U0-baseline.md` §3** (U0a: host has no `timeout`, use its perl alarm wrapper; `$RUN` is a shell function). Cold worktree gate ~5 min.

## G3: differential checks per module (Phase 4 suites, run on `port` after integration)

| Modules | Checks |
|---|---|
| benc, variant*, torrent_metainfo, magnet_metainfo, announce_list, quark, utils parsing | `scripts/difftest-parsers.sh` |
| shim fmt/fast_float/utf8/wide/small, observable, clients, utils of show/create/edit/remote | `scripts/difftest-lib.sh` |
| bitfield, clients, peer_mse, crypto_utils*, tr_arc4, handshake, peer_msgs, peer_io, tr_buffer, announcer_http | `scripts/difftest-peer.sh` |
| rpcimpl, rpc_server, variant_json, api_compat, session, torrent, quark | `scripts/rpc-diff.sh` |
| resume, variant*, session settings, stats, blocklist, file_posix, torrent_ctor | `scripts/disk-compat.sh` |
| net, peer_*, bandwidth, tr_utp, tr_udp, tr_dht, tr_lpd, announcer*, web*, webseed, watchdir*, verify, cache, open_files, completion, session, torrent | `scripts/swarm.sh` (relevant scenarios; `list`) |
| modules in `docs/phase4/miri-list.md` | `scripts/miri.sh <module>` |
| any | `scripts/smoke-webui.sh` |

## Units

Status: todo / running (worker) / done (commit, evidence).

### Batch 0 (no code; parallel)
- U0a baseline + toolkit check (haiku): `scripts/ci.sh` on HEAD (tests passed/failed/ignored, unsafe/SAFETY totals excl. shim, plus a shim-only count); prove the worktree toolkit (build + one test in `target/wt/p6-u0`), fix the commands if needed. Out: `docs/phase6/U0-baseline.md`. — done 7a058b7: CI PASSED, **762 passed / 0 failed / 14 ignored** (57 binaries), count-unsafe **4274 / SAFETY 4258 / MISSING 0**, shim 96 unsafe lines; toolkit works with 2 fixes.
- U0b unsafe inventory (haiku): done ae0d7be (3623 unsafe incl. shim; raw-deref 2021, ffi 523, raw-slice 228, global 214, decl 214, box-raw 48, other 375). Per module, unsafe sites by kind (FFI call, raw-pointer deref, `shim::Global`, Box into/from_raw, raw slice/sv, `unsafe fn`/`impl`, other), worklist flag, test coverage. Out: `docs/phase6/U0-inventory.md` + `.csv`.
- U0c UPSTREAM_BUGS triage (sonnet): each UB-* → fix in P6 (reachable from RPC/network/disk input, Rust panic/UB, real-use impact) / leave (with reason). Out: `docs/phase6/U0-ub-triage.md`. — done 4598f51: 80 entries, 19 FIX (6 units U-A..U-F + U5), 61 LEAVE; UB-utils-003 and UB-show-300 already fixed upstream in 4.1.x (watch track).

### Batch 1 (code, parallel in worktrees; revised from U0b inventory + U0c triage; files disjoint)
- U1 refactor: log.rs, tr_getopt.rs (sonnet). — integrated e5a3149 (I1a 4bbdf84); R2 follow-up done p6-u1 77a679e (permanent tests/log_queue.rs, null argv → TR_OPT_DONE) → cherry-pick only 77a679e in I1b (1cc006a already on port as e5a3149)
- U2 refactor: verify.rs, file_piece_map.rs, torrent_files.rs (sonnet). — branch final p6-u2 402f789 (R1 fixed; UB-verify-001 stays open: pre-existing missing join; verify 31→5, fpm 11→5, torrent_files 15→4; CI 765/0/14)
- U5 fix UB-peer_io-001 (`utp_read_drained()` after the pulse-path read; `ci-logs/u11-p4-drained.patch`, `docs/phase4/U11-stall.md` §6) + regression test (sonnet). — branch final p6-u5 c1ee533 (R1 U5-1 HIGH UAF + U5-2 fixed; peer_io 54→63 incl. tests; CI 765/0/14); u11 reproducer to run in I1b
- U6 fix cross-thread `Cell`s in `completion.rs` (verify thread) + regression test (sonnet). — branch final p6-u6 (HEAD; 43a2d2a, ddeea14 + R1 doc): caches fixed; R1 U6-1: `blocks_`/`size_now_` still cross-thread unsound, needs a whole-state lock touching torrent.rs (worklist) → batch-3 unit U6b (decide)
- UA fix U0c unit U-A: UB-blocklist-001, UB-resume-150, UB-session-551, UB-session-552 (sonnet). — **integrated** 92b19b8 (I1a 4bbdf84); DEV rows renumbered resume.501, session.555; UB-session-551 noted not fixed. G3 pending (I1b Part B)
- UC fix U0c unit U-C: UB-inout-001, UB-file_posix-001, UB-file_posix-002 (sonnet). — **integrated** c7ac65f (I1a 4bbdf84). G3 pending (I1b Part B)
- I1a done 4bbdf84 (CI 768/0/14, unsafe 4202/4189/0). I1 integration + G3; D1 `scripts/docker-ci.sh`. — running: I1a (haiku) merges ua, uc, u1 (Part A); R1 review (sonnet) of u2/u5/u6 → fixes → I1b merges u2, u5, u6 + Part B G3 (difftest-lib, difftest-peer, rpc-diff, disk-compat, swarm subset incl. uTP+limit / verify / blocklist, u11 reproducer, miri for touched modules, smoke) → D1 docker-ci

### Batch 2
- UB fix U-B: UB-rpc-400/401/402 (session_alt_speeds, rpcimpl, variant_json). — branch final p6-ub 4d4ae8c (R2 fixed: clamp 1440 + 1440 test; CI 766/0/14; expected rpc-diff diffs: protocol.0086/.0092 batch-empty, hang-alt_speed_time_end-1/-60, d163 seed_ratio_limit 1e57/1e100/1e308 → null)
- UD fix U-D: UB-edit-300/301, UB-utils-004 (utils/edit.rs, utils.rs). — branch final p6-ud c88255b (R2 lows; CI PASSED; new [[test]] in crates/utils/Cargo.toml)
- UE fix U-E: UB-makemeta-001/002, UB-web_utils-001 (makemeta.rs, web_utils.rs). — branch final p6-ue 3075c39 (R2 lows: EINTR retry; makemeta-001/002 fixed; web_utils-001 premise wrong → leave)
- U3 refactor: clients.rs, values.rs, tr_strbuf.rs. — branch final p6-u3 bee0b65 after R3 fixes; was 8c7f17c (clients 30→3, values 12→1, tr_strbuf 11→3; Value::to_string takes &mut [u8], difftest-lib caller updated; CI 764/0/14) — needs review R3 before merge
- U7 refactor: variant_benc.rs, announcer_http.rs. — branch final p6-u7 dc9ae9e (R4 fixed; CI 787/0/14)
- U11 `shim::Global` design study (analysis only) — done (`docs/phase6/U11-study.md`, D-605): can `unsafe fn get` become safe without re-entrancy deadlocks; per-global access map; plus `Result`-errors pilot proposal (Z4).
- I2 + D2. — done: I2 29794dc, G3 220647e, D1 094d580 (docker-ci PASS both platforms; covers batches 1-2)

### Batch 3
- U6b completion `blocks_`/`size_now_` cross-thread soundness (whole-state lock; touches torrent.rs: allowed as a bug fix, keep mapping) — needed for Z3.
- refactors after the batch-2 fixes on the same files: U17 variant_json.rs, inout.rs + file_posix.rs; U18 utils/edit.rs + create.rs, web_utils.rs. — running (sonnet, p6-u17, p6-u18)
- U12 webseed.rs refactor — NOT merged (D-607: p6-u12 3c5b4ba only merged unsafe blocks; deferred with the churning modules). U13 tr_udp.rs, tr_lpd.rs (FFI wrappers); U14 session_thread.rs, torrent_ctor.rs, bandwidth.rs. — U13, U14 running (sonnet); U12 webseed todo
- U15 `shim::Global` → std types (D-605; after u3+u7 on port). U16 Result pilot + crc32c pilot (D-605).
- U19 verify-worker use-after-free (R9-5) + UB-verify-001 (bug fix; Z3/Z5) — running (sonnet, p6-u19).
- R10 spot-check of unsafe-count reductions (OWNER) — running (sonnet).
- DC docker-ci commit/source-hash assertion (OWNER, D-607) — running (sonnet).
- U-F (UB-torrent_metainfo-002, UB-torrent_magnet-001; worklist modules): only with or after a 4.1.x application by the watch track; otherwise deferred (decision).
- Z4 decisions (concurrency/API, C library replacement).
- I3 + D3, then VR (Z5) and `handover/phase-6.md`.

Large, upstream-churning modules (session, torrent, peer_mgr, rpcimpl, announcer*, web, webseed, peer_msgs, handshake, resume) are deliberately left for a later tranche (G5 / PLAN "refactor stable modules first"), except bug fixes.

## Log
- 2026-11-16 ~20:00Z: **COORD3 started** (from 0fb4beb). D-604 + D-607 written (c82f991): U12 webseed NOT merged (cosmetic block merging; deferred, Z2 reports webseed unchanged); docker-ci must assert image commit + source hash (OWNER-authorised edit of scripts/docker-ci.sh, docker-build.sh, Dockerfile). Running: U19 verify UAF (sonnet, p6-u19 → `docs/phase6/u19.md`), R10 unsafe-metric spot-check of all refactor units (sonnet → `docs/phase6/R10-review.md`), u18 R9 lows fix-up (haiku, p6-u18), DC docker-ci commit proof (sonnet → `docs/phase6/DC.md`, also serves as D2 on port HEAD). Next: I3 (u13, u14, u17, u18; after R10 verdicts and the u18 fix-up) in worktree p6-i3; then U19 integrate (I4 with U15?); U15 Global; U-F deferral decision; VR; soak collection after 2026-11-19T11:53Z.
- 2026-11-16 ~19:30Z: **I2 integrated on port 29794dc** (built in worktree p6-i2 c/o haiku, cherry-picked by COORD2: u3, u7, u6b, u16, ut; CI 800/0/14; unsafe 4047/4035/0; devcheck CATS += p6-fix, p6-refactor (D-604), findings 1 = clients.016 pre-P6). Running: D1 `scripts/docker-ci.sh` (haiku → `docs/phase6/D1.md`), I2 G3 (haiku → `docs/phase6/I2.md` Part B), R9 (u18 review + SIGSEGV flake → `docs/phase6/R9-review.md`), U12 webseed (sonnet, p6-u12). **COORD2 handing over (context).** Successor next steps, in order:
  1. Collect D1, I2 G3, R9, U12 results (they commit their docs). If a worker reports partial work, re-spawn a fresh one for the remainder (resumed agents often stop early).
  2. u18: act on R9 (send lows/flake fix to a sonnet fix-up on p6-u18; if the SIGSEGV is u18-caused it must be fixed before merge; if pre-existing, open a unit for it). U12: review (sonnet), fix-ups.
  3. I3 (haiku, in a worktree like I2; the main tree may be busy): p6-u13 4955c1d, p6-u14 b624701 (apply R7-9 replacement text for session_thread.008 from u14.md §4), p6-u17 0d0b32e, p6-u18 (after R9), p6-u12 (after review); devcheck 0 new findings; then COORD cherry-picks onto port (remove untracked duplicate ci-logs first). Then I3 G3: swarm udp/utp/lpd/dht/webseed/speed-limit scenarios, disk-compat, rpc-diff, difftest-lib/parsers, miri for file_posix/inout/variant_json/tr_udp/bandwidth if on the list.
  4. U15 `shim::Global` → std types per D-605 / `docs/phase6/U11-study.md` (sonnet; after I3 since it touches utils, values, quark, net, handshake, peer_mse, web, announcer, announcer_http, ...; peer_mgr/rpcimpl statics stay `UnsafeGlobal`); review; I4.
  5. U-F (UB-torrent_metainfo-002, UB-torrent_magnet-001) → decide deferral (worklist modules; watch track) in DECISIONS. Z3: confirm UPSTREAM_BUGS "fix" set from `docs/phase6/U0-ub-triage.md` all fixed or explicitly decided (UB-session-551 not fixed, UB-verify-001 open, UB-web_utils-001 premise wrong: record in a D-60x).
  6. D-604 entry still to write in DECISIONS (DEVIATIONS categories p6-fix/p6-refactor, devcheck CATS, batch 1/2 units integrated, UB-session-551 / UB-web_utils-001 / UB-verify-001 status, u11 tail note). D-605 (Z4) and D-606 (tracker) are written.
  7. VR (Z5): `scripts/ci.sh`, all Phase 4 suites, `NO_CACHE=1 scripts/docker-ci.sh`; Z2 unsafe metric baseline (4274 incl. tests / shim 96) vs final per module; `handover/phase-6.md` with `scripts/real-torrent.sh rusty-transmission/transmission:latest` at the top (D-603).
  8. Soak `soaklong` ends 2026-11-19T11:53Z: after that, a haiku worker collects results per `docs/phase4/soak-long.md` into `handover/phase-4.md` X6 and tears it down (only that project).
  U12 result: p6-u12 3c5b4ba, webseed.rs 92→27 unsafe, CI 787/0/14, but the worker says the blocks were *merged per function, not removed*: that lowers the count without removing raw-pointer use. Review (sonnet) must judge it against the refactor goal; prefer real removal (references/owned values) or report the metric honestly (count unsafe ops, not blocks) before merging.
  D1 result: DOCKER-CI PASS both platforms (094d580, `docs/phase6/D1.md`; 6 min; build only ~45 s per platform, so check from the log that the image was built from the current sources, not a cached layer; Z5 uses NO_CACHE=1 anyway).
  R9 result (e19db2c, `docs/phase6/R9-review.md`): u18 0H/0M/4L, merge after lows. **SIGSEGV flake is pre-existing** (reproduced on port and u18): verify-worker use-after-free in torrent_magnet tests (R9-5, MEDIUM; likely the unjoined verify worker of UB-verify-001). New high-priority bug-fix unit U19 (sonnet): fix with a regression test (G1 rows), needed for Z3/Z5.
  I2 G3 result (220647e, `docs/phase6/I2.md` Part B): difftest-lib, parsers, peer PASS; rpc-diff 2925/2944 identical, 19 expected; swarm 5/5 PASS; miri completion clean (1 timeout); ut_udp dual-stack probe OK; nothing unexpected (that commit's trailer deviates from the project rule: harmless, leave it). **Batches 1-2 closed** (integrated, G3, D1). No workers in flight at handover.
  Notes: devcheck is not part of ci.sh (run it by hand at integration). Agents sharing the main tree must commit with a pathspec. The G3 scripts leave modified `ci-logs/*-p4*` files in the main tree: never commit or revert them blindly (other agents' files).
- 2026-11-16 ~18:30Z: **I1b G3 complete** (9758703, 6919565): diff suites PASS (no unexpected diffs); swarm 10/10 PASS; u11 reproducer (altfix, 900 s) 57/57 ok, 7 stalls all recovered, median 48 s (was 182 s), 9/57 over 100 s (tail remains; note for VR); miri 6 modules no new UB (14 Phase 4 UB rows now clean, 1 timeout); asan smoke PASS; smoke-webui PASS. I2 (haiku) integrating u3, u7, u6b, u16, ut in worktree `target/wt/p6-i2` (branch p6-i2; COORD fast-forwards port after) + devcheck CATS/rows. p6-u13 4955c1d, p6-u14 b624701 final (R7 fixed). u17 R8 (0/0/4L) fix-up running. R9 (u18 + SIGSEGV flake) running. U12 webseed (sonnet) running. Next: ff port to p6-i2 → D1 docker-ci (covers batches 1-2) + I2 G3; then I3 (u13, u14, u17, u18, u12) → G3 → D; U15 Global; VR.
- 2026-11-16 ~17:30Z: G3 slice 1 PASS 9758703 (parsers, lib, peer, rpc-diff 2925/2944 with only expected/known diffs, disk-compat; none unexpected). Slice 2: swarm 10/10 PASS; slice 2b (u11, miri, asan, smoke) running. Branches: p6-u13 ab89a30 (tr_udp 44→27, tr_lpd 49→23) and p6-u14 aed74d6 (session_thread 28→22, torrent_ctor 14→4, bandwidth 12→7): R7 0H/0M/5L each, fix-ups running. p6-u17 ed0c360 (variant_json 30→3, inout 19→5, file_posix 40→30) → R8 running. p6-u18 ece83b4 (edit 31→3, create 16→5, web_utils 27→9; one CI run SIGSEGV in a libtransmission lib test, passed on rerun) → R9 review + flake investigation running. Plan: I2 = u3, u7, u6b, u16, ut (+ devcheck CATS/rows to 0) after slice 2b; I3 = u13, u14, u17, u18; then G3 for both, D docker-ci, U15 Global, U12 webseed, VR.
- 2026-11-16 ~16:00Z: **UT closed: no Rust defect (D-606 3de501f)**; branch p6-ut c122b67 (tools/swarm/ut_udp.{sh,py} harness, logs, `docs/phase6/ut.md`, UB-announcer_udp-001 LEAVE row) to merge in I2. Ready for I2: p6-u3 bee0b65, p6-u7 dc9ae9e, p6-u6b 2ccdbef (R5 fixed; completion.rs unsafe 3 unchanged; CI 789/0/14), p6-u16 a5f3c5c (R6 fixed; CI 794/0/14), p6-ut c122b67. **devcheck is NOT run by ci.sh** (brief text was wrong): port has 40 findings (19 b-category p6-fix/p6-refactor missing from `tools/devcheck/devcheck.py` CATS, 18 c-anchor, 3 e-locator) → I2 must add the categories (D-604) and fix the P6 rows to 0 findings; integrator brief updated cef1481. G3 slice 1 (diff suites) running; slice 2: swarm 10/10 PASS, remainder (u11, miri, asan, smoke) running as slice 2b. I2 waits for them (main tree).
- 2026-11-16 ~14:40Z: branches ready for I2 (after G3 slices free the main tree): p6-u3 bee0b65 (R3 lows fixed), p6-u7 dc9ae9e (R4 0H/0M/4L fixed; variant_benc 21→1, announcer_http 51→13). p6-u16 4421cae (Result + crc32c pilots, CI 794/0/14) under review R6 (haiku). p6-u6b e1a238b (whole-state lock; R5 0H/1M/4L: +2 production unsafe impl → AtomicPtr, test unsafe dropped) fix-up running. UT, G3 slice 1 and 2 still running.
- 2026-11-16 ~13:50Z: **I1b Part A done 1f10559** (u1 follow-up 50ca1f0, u2, u5, u6, ub, ud, ue; no conflicts; CI 787/0/14; unsafe 4149/4137/0; worktrees/branches removed). Running: G3 slice 1 (haiku: parsers, lib, peer, rpc-diff, disk-compat), G3 slice 2 (haiku: swarm subset, u11, miri, asan smoke, smoke-webui), U6b (sonnet, p6-u6b), U7, UT, u3 R3 fix-up. Next: D1 docker-ci after G3; I2 = u3 + u7 (+ut, u6b if ready); then U15, U16.
- 2026-11-16 ~13:30Z: tracker analysis 11acf70 (`docs/phase6/tracker-announce.md`): dead UDP trackers fail identically in both daemons; opentrackr no error in either; **explodie.org fails in Rust only** (ref logs nothing) → UT (sonnet, p6-ut) investigating/reproducing locally (log timing, announcer_udp vs announcer-udp.cc, local tracker variant). U11 study done (`docs/phase6/U11-study.md`) → D-605 1bc8e43: U15 Global migration GO after u3/u7 integrated (peer_mgr/rpcimpl statics deferred on UnsafeGlobal); U16 = Result pilot (tr_spawn_async, tr_sys_path_get_capacity) + crc32c pure-Rust pilot; channels and other C-lib replacements no-go. R3 of p6-u3 (`docs/phase6/R3-review.md`): 0 H/0 M/5 L, merge after lows → u3 fix-up (haiku) running.
- 2026-11-16 13:05Z: **COORD2 started** (from 7dcb555; nothing landed after it, no R3 doc found). D-603 wording corrected 5f6c926. Running: I1b Part A (haiku: u1 77a679e, u2, u5, u6, ub, ud, ue; not u3), UT tracker-announce analysis of the D-603 log (haiku, `docs/phase6/tracker-announce.md`; OWNER item: if Rust-only → fix + regression test + UDP-tracker scenario in docker-ci; if both fail → DECISIONS environment note), U7 (sonnet, p6-u7), U11 study (sonnet, `docs/phase6/U11-study.md`, also Z4 proposals). Next: R3 review of p6-u3 (if the predecessor's R3 worker never lands), I1b Part B G3, D1, U6b after u6 is on port. Soak `soaklong` ends 2026-11-19T11:53Z: not ended; leave alone (collect per docs/phase4/soak-long.md into phase-4.md X6 after it ends). Agents sharing the main tree commit with a pathspec (`git commit -- <paths>`).
- 2026-11-16: **COORD1 HANDOVER (context).** No workers in flight (the u6 and ue agents may still send duplicate notices; ignore them). Next steps for the successor, in order:
  1. R3 review (sonnet) of p6-u3 (diff vs merge-base; clients output byte-identical, Value::to_string signature change).
  2. I1b (haiku, `handover/p6-integrator.md`): cherry-pick p6-u1 77a679e only, then p6-u2 (06ad0ba, 402f789), p6-u5 (62f1311, c1ee533), p6-u6 (43a2d2a, ddeea14, HEAD), p6-ub (b83f944, 4d4ae8c), p6-ud (526ddde, c88255b), p6-ue (478b0ef, 3075c39), p6-u3 (after R3); expect a conflict in crates/libtransmission/src/tests/mod.rs (mod lines) and session.rs (u2 + ua); rows from each unit doc; `scripts/ci.sh`.
  3. I1b Part B (G3), split over 2-3 haiku workers by script: difftest-parsers, difftest-lib, difftest-peer, rpc-diff (expected diffs listed under UB), disk-compat, swarm subset (uTP + speed limit, verify, blocklist, move/rename, rs-to-ref/ref-to-rs), `scripts/u11.sh` stall reproducer (UB-peer_io-001 should now beat the reference), `scripts/miri.sh` for touched modules on the carried list, `scripts/asan.sh smoke`, smoke-webui. Any unexpected difference → sonnet analysis.
  4. D1 `scripts/docker-ci.sh` both platforms. Then DECISIONS D-604 (DEVIATIONS categories p6-fix/p6-refactor; batch 1/2 units integrated; UB-session-551, UB-web_utils-001 premise wrong; UB-verify-001 stays open; U6b needed).
  5. Batch 3 as listed (U6b first, for Z3), U11 Global study, remaining refactors, Z4 decisions, VR, `handover/phase-6.md` (put `scripts/real-torrent.sh rusty-transmission/transmission:latest` for the final image at the top; D-603).
- 2026-11-16 (later): R2 review 21155a6 (`docs/phase6/R2-review.md`): ub MEDIUM (clamp must be 1440, not 1439) + 2 LOW; u1 MEDIUM (no permanent test for log queue refactor) + 3 LOW; ud 2 LOW; ue 2 LOW. Sent back: ub → p6-ub, u1 → follow-up commit on p6-u1 (u1 already on port e5a3149; integrator cherry-picks the follow-up), ud worker fixes ud and ue lows on p6-ud / p6-ue. U3 not yet reviewed (needs R3 before merge). COORD1 hands over after the in-flight workers return (context).
- 2026-11-16 (later): I1a (haiku) cherry-picked ua 92b19b8, uc c7ac65f, u1 e5a3149 onto port, CI gate running. R1 review efe28ab (`docs/phase6/R1-review.md`): u5 HIGH use-after-free of `this` after `can_read_wrapper` (TCP path) + LOW; u2 MEDIUM (verify worker never joined on shutdown; UB-verify-001 claim) + 4 LOW; u6 2 LOW — sent back to the unit workers (fix-ups on p6-u5/u2/u6 running). R2 review (sonnet) of u1/ub/ud/ue running → `docs/phase6/R2-review.md`; check the UB-rpc-400 clamp (1440) finding first. U3 (clients/values/tr_strbuf) running. Next: after fix-ups, I1b = merge u2, u5, u6, ub, ud, ue (+u3 if reviewed) and Part B G3 (difftest-lib, difftest-peer, difftest-parsers, rpc-diff with the expected diffs above, disk-compat, swarm subset incl. uTP+limit / verify / blocklist, `scripts/u11.sh` reproducer for UB-peer_io-001, miri for touched modules, smoke-webui), then D1 docker-ci, then D-604 (DEVIATIONS categories, integrated units) and batch 3.
- 2026-11-16: user acceptance run on the Phase 5 image: REAL-TORRENT PASS (D-603, `ci-logs/real-torrent-20261116-091545.log`); `handover/phase-6.md` must put the re-run command for the final Phase 6 image at the top.
- 2026-11-16: batch 0 closed (U0a 7a058b7, U0b ae0d7be, U0c 4598f51); batch 1 revised and started.
- 2026-11-16: tag `port-1to1-baseline` (31c323b); brief + this plan (D-601, D-602).
