# COORD 25 handover (track B, wide unit BUG-31, closed)

State: BUG-31 is integrated on `port` by fast-forward to 25e440e9 (over ba8e8e51). Commits: 3c47a9ef code+tests, c7835415 fixer note + GR/GM logs, 42cbd11b records (D-3100, D-3101), 25e440e9 gate logs + D-3102. Block D-3100..D-3199; next free D-3103. Unit docs: docs/audit/batches/TB25/BUG-31.md, BUG-31-fixer-note.md. Toolkit target/sched/tb25-toolkit.md, gate brief target/sched/tb25-gates.md. inflight-B.txt: idle.

Done:
- API: trait tr_variant__ValueIf<'s> (views tied to the borrow, no *const [u8] laundering); unmanaged_string(&'static [u8]) (non-static callers copy via new__2; benc in-place parse copies); make_raw / tr_variantListAddRaw / tr_variantDictAddRaw take &[u8]; reserve = total capacity. DEV rows variant.006, variant.007, variant_benc.009, variant_json.015, resume.505, rpcimpl.507, remote.653. Not upstream bugs (no UPSTREAM_BUGS note).
- Files actually touched (12, of the 27 listed): crates/libtransmission/src/{variant.rs, variant_benc.rs, variant_json.rs, makemeta.rs (line 1181 only), tr_dht.rs, peer_msgs.rs, resume.rs, rpcimpl.rs, api_compat.rs, tests/variant_test.rs}, crates/utils/src/{edit.rs, remote.rs}. The other 15 "compiler-driven" files needed no change (daemon.rs, test_fixtures.rs, serializer.rs, torrent_magnet.rs, peer_mgr.rs, ... untouched).
- GR before/after (ci-logs/gr-TB25-BUG-31-{before,after}.log): compile_fail doctests variant::tr_variant::value_if__2 and ::unmanaged_string (before: compiled = FAILED); bug31_benc_inplace_strings_outlive_input (before: garbage + Miri UB use-after-free); bug31_map_reserve_is_total_capacity, bug31_list_and_dict_reserve_are_total_capacity, bug31_merge_does_not_overallocate (before FAILED); bug31_add_raw_takes_slices (type-level, before E0061).
- Gates (D-3102): on b3c82ab5: G0 ci-TB25.log 1070/0/12 unsafe 3609 (port 3617); GP equal to base run difftest-parsers-TB25-base.log; GL equal to TB23; GRPC per-group equal to TB23; GM variant_test SB+TB 36 clean + fuzz timeout (as base), no UB; GS 6 scenarios PASS. After rebase onto ba8e8e51 (no shared files): G0 ci-TB25b.log 1089/0/12 (port 1082/0/12), unsafe 3563 (port 3571), devcheck 0. No docker-ci.

Next (track B): BUG-34 and BUG-32 (hang on BUG-31), BUG-55b (after BUG-31, peer_mgr.rs), BUG-11c, BUG-24, BUG-25; per handover/schedule-2.md (D-650).

Left in place: worktree target/wt/B25 (merged; build dir deleted). Copy roots target/b25-gate-copy and target/b25-gp-base (upstream is an APFS clone, build dirs deleted). Untracked ci-logs/*TB25*.rc in the main checkout. target/heavyB.lock is stale (not mine).

Gotchas:
- `cp -cR $MAIN/upstream/. <root>/upstream/` makes copy roots at no disk cost (APFS clone).
- Track A merged port into A22 instead of rebasing; my branch had rebased BUG-15b copies: `git rebase --onto port <last BUG-15b copy> B25` replays only the unit's commits.
- Records conflicts on rebase are appends: keep both sides, drop lines already present (D-2800/2801), then grep for duplicate `DEV <id>` rows.
- miri.sh dirties ci-logs/miri-p4.log in the worktree; `git checkout --` it before a rebase.
- VariantTest_variantFromBufFuzz times out under Miri (50 min) on base and after: not UB.
