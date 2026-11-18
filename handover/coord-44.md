# COORD 44 handover (track A, cell A44, D-5000..D-5099), 2026-11-18

## State
- Cell A44 INTEGRATED: `port` fast-forwarded 2e9265e2 -> f5af1c2a (A44 rebased over C40; D-642: G0 only). Records D-5000..D-5085, gate D-5090. Next free D-5091.
- Gates: G0 ci-logs/ci-A44.log on f7731c96 (over B41 bd7484fe) 1198/0/12 summed, unsafe 3327; after rebase ci-logs/ci-A44b.log CI PASSED 1204/0/12 summed (C40G 1201 + 3), unsafe 3259 (= C40G), MISSING 0, devcheck 0. Image check ci-logs/img-A44-gate.log (arm64 cell-tag build, 4 OCI labels, healthcheck rc 0; image removed). Changed scripts run: miri-A44-MIRI-{bandwidth,fuzz}.log, overloads.py regen (docs/audit/batches/A44/DOC.md), harness b61-A44-B61-*.log. No docker-ci.
- Cleanup: worktrees target/wt/A44, A44-MIRI, A44-B61, A44-CHAR, A44-HH, A44-COS, A44-DEV, A44-DOC, A44-IMG, A44-PORT, A44-LEFT, A44-P5R removed; no copy roots, containers, images or swa resources left. Branches deleted (content on port): A44 f5af1c2a, A44-MIRI 9290f643, A44-B61 2c20e4c4, A44-CHAR 6b53024c (on port with rustfmt applied), A44-HH 2453d41a, A44-COS 73dd7546, A44-DEV 85d20b64, A44-DOC 1fd23e07, A44-IMG d88a2884, A44-PORT 29ed1c11, A44-LEFT d0cb3245, A44-P5R 5005d9f6. Free disk: 58 GiB at start, 61 before LEFT, 71 before gate, 69 GiB after cleanup.
- Briefs kept: target/sched/a44-toolkit.md, a44-paper-brief.md. inflight-A.txt cleared.

## Done (notes: docs/audit/batches/A44/*.md)
- miri.sh: crate-root path filter (`bandwidth::p6_bandwidth_tests` runs, 2 clean); miri-allow.txt class column; T-01 fuzz timeout; F-09 natpmp test-artifact UB; T-02 makemeta timeouts (D-5010, D-5011).
- Miri candidates: no UB at any candidate site (D-5011).
- BUG-61 errno in harness messages (D-5020). host_hash covers vendor/ (D-5030). UB-quark-001 not a bug, UB-session-552/utils-004 fixed with passing tests, stress tests for announce_list-001/crypto-001 (D-5040).
- Signed char (D-5050): Rust follows unsigned semantics on all targets by D-1663, so x86_64 differs from C++ for 3 formatters (recorded deviation). Found and fixed BUG-71: 3 phase5_regress tests failed on amd64 since D-1663 (GR amd64 before/after).
- Cosmetics (D-5060): from_host const fn; duration_cast not possible (closed); copy_test casts; FX:832 stale (closed); OVERLOADS get_if template kinds; RULEBOOK §1.6. DEV "~50 untagged rows": 0 found (D-5000).
- Image (D-5070): OCI labels; units HK-15 (PUID/PGID), HK-16 (SBOM); native x86_64 runner -> tell user. Portability (D-5080): units PORT-01, PORT-02.
- D-668 leftovers (D-5085), verdict per item: A29-shut (a) on port as e221aefd, run/ scratch; TB17-base (a) C18T state on port; A29-rt (b) regenerated Cargo.lock; A38-GT (a) = 244372ed; A11 (b) empty stray file; a35root-1/eaa2fd72 (a) all 7 commits on port; C18R, C18S (a) code on port, gate logs preserved under ci-logs/. All removed; branch ids in handover/deleted-branches.md. Nothing owed.

## Next
- New units: HK-15, HK-16, HK-17 (amd64 emulated test lane: docker-ci never runs amd64 tests, which is how BUG-71 went unseen), PORT-01, PORT-02 (schedule-3 §2).
- Owed rows added in schedule-3 §3: tb17Bug11aQueueMediatorIsPassedPerCall fails only under Miri; port_forwarding timer closure has no Miri-runnable test; M-02/F-08 unverified.
- OWNER: D-1663 (unsigned on all targets) vs exact x86_64 parity is still an open choice (D-5050).

## Gotchas
- Two workers ran short docker runs without a heavy slot (B61, CHAR once). Slot discipline must be said in the prompt itself, not only in the toolkit.
- scripts/docker-build.sh fails in a worktree (empty upstream/): build images from a copy root.
- `port` moved twice under the cell (B41, then C40); each time a rebase plus G0 only.
- tests/mod.rs is `@generated` but regress files are hand-added `pub mod` lines; rustfmt reorders them.
