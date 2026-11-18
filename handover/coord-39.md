# COORD 39 handover (track A, cell A39, D-4500..D-4599), 2026-11-18

## State
- Cell A39 INTEGRATED on `port`: fast-forward 3ca2bbef -> a3471b84 (A39 rebased with `--onto` over B31 0629ecfd, then C37 fbf06414, then the docs-only D-666; only DECISIONS.md/DEVIATIONS.md append conflicts, both sides kept). Handover commit follows.
- D- used: D-4500, D-4510, D-4520, D-4530, D-4540, D-4550, D-4560, D-4570, D-4590. Next free D-4591.
- Cleanup (D-665) done: worktrees target/wt/A39, A39-T, A39-BW, A39-Q, A39-UDP, A39-FX and copy roots target/a39root-1, target/a39root-2 removed; scratch files in target/wt deleted; `docker compose -p swa down -v` (nothing found); no A39 containers/images. Branches deleted: A39 a3471b84, A39-T c0fdd5e9, A39-BW 668f91d6, A39-Q 7a1b9775, A39-UDP 3313c910, A39-FX 15e97d92 (all content on port via cherry-pick/rebase). Free disk: 35 GiB at cell start, 40 GiB before cleanup, 53 GiB after.
- Briefs kept: target/sched/a39-toolkit.md, target/sched/a39-gate-brief.md. inflight-A.txt cleared.

## Done
- BUG-66 (3fe955fe): rename_test loops assert; DEV rename_test.001; closes D-1652.
- BUG-67 (0e6ba5cf): no code change; B31's Arc/Weak tree already orphans children; tests/bug67_regress.rs (3 tests).
- Quark race: closed by B31's BUG-34 (quark_new_locked); unit BUG-70 recorded closed; stress test bug70_concurrent_overlapping_interning_maps_back; A38's announce_list intern lock removed. quark.rs NOT changed.
- BUG-24 test hunks + B10 rest (098a6431): Rc/RefCell announcer/mediator in announcer_udp_test, mock dns_resolver, SendPtr fallback removed.
- BUG-69 parts: test_fixtures closeSession under global_state_lock; announcer_udp_test fixture holds the lock (+ guard test); announcer_test lock-first.
- GA fix (D-4560): bug34_interned_c_str_is_nul_terminated compared two c"" literal addresses (fails under ASan, pre-existing on port); test fixed.
- Gate (D-4590): G0 ci-logs/ci-A39c.log on b77c8749 CI PASSED lib 1057/0/12 (sum 1182), MISSING 0, devcheck 0, unsafe 3365 -> 3363; GS tracker-smoke(-utp) PASS; GA asan-A39-full.log + asan-A39-compare.md; GM miri-A39-{sb,tb}.log 0 UB.

## Next
- BUG-43b rest: `tr_announcer_udp__Mediator::sendto` slice signature (trait announcer.rs ~:303, impl session.rs:289/:328, track C) and announcer.rs:341 handle_message raw pointers. DONE in C46 (D-5220).
- BUG-69 rest: session.rs bug14 tests under global_state_lock; log-state racers listed in D-4570 (session.rs:4808/5214/5309, rpc_server.rs:2816-2838, tests/c30_tor_regress.rs:216-238, torrent_metainfo_test.rs:154, torrent_files_test.rs:377, tests/log_queue.rs) cause natpmp_mock_gateway_transcript to fail in the full ASan run; natpmp 5351 AddrInUse cause.
- Miri: 11 announcer_udp_test rows now stop at the FFI boundary (libevent fn pointer), not UB; they still do not run to completion.

## Gotchas
- ASan full run needs the FULL upstream tree in the gate root (third-party + web/public_html is enough for G0 only): ~39 tests fail on missing upstream/tests, upstream/libtransmission otherwise.
- Host devcheck without the docker upstream mount reports ~1850 locator findings: use the CI step [g] output.
- Two units writing the same gr log name (gr-A39-BUG-69-after.log) collided at assembly: give PART-specific log names.
- target/heavyA1.lock still stale (left alone).
