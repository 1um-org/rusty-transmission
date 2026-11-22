# COORD 102 handover (track A, cell A91 = BUG-94 R3 + RS-02 + RS-04, D-10800..D-10804), 2026-11-22

## State
- **A91 gated, NOT landed.** Branch `A91`: gated code 3d05d338, records head = this commit (on 782d1a8a), stacked on B101's code head 9cfddafc (D-19034 form). It lands after B101, on the OWNER's signal. The OWNER accepted the gate.
- Units: R3 of BUG-94 closed (D-10800). RS-02 done with recorded skips (D-10801, D-10803). RS-04 done with recorded skips plus one rest (D-10802, D-10804).
- Unsafe on 3d05d338: 1969 = production 1142 + tests 827, against B101's 1145 + 825. Production -3 (R3 -1, peer_mgr.rs -2); tests +2 (R3).
- D-ids used: D-10800..D-10804. Next free: D-10805.

## Landing steps (fresh landing worker; heavy slot needed only for fmt)
1. Wait until B101 is on `port`, and check that `port`'s code equals B101's 9cfddafc: `git diff 9cfddafc port -- crates tests scripts tools Cargo.toml Cargo.lock vendor` must be empty. If it is not empty, B101's code changed under us: D-642 applies, so rebase, then re-run G0 (and ASan, per the OWNER) before landing.
2. New worktree from branch A91 (e.g. `git worktree add target/wt/A91-land A91`). There: `git rebase --onto port 9cfddafc`. On an append conflict in DECISIONS.md, DEVIATIONS.md or PLAN files, keep both sides, then check for duplicate lines.
3. Code equality: `git diff 3d05d338 HEAD -- crates tests scripts tools Cargo.toml Cargo.lock vendor` must be empty. Equally, `git diff 9cfddafc 3d05d338 -- crates` must equal `git diff port HEAD -- crates`.
4. Pre-checks: `python3 -I tools/devcheck/devcheck.py .` (needs upstream/: rsync it per the rulebook) gives rc 0 with 0 findings. `scripts/count-unsafe.sh` gives TOTAL 1969 plus B101's later change (if any). `scripts/dev.sh cargo fmt --all -- --check` gives rc 0. `git log port..HEAD -i --grep='co-authored-by' --format=%h` prints nothing.
5. `mkdir /Users/amartins/Desktop/1um/rusty-transmission/target/port.lock`, then fast-forward `port` to the rebased head from the main checkout (`git merge --ff-only <head>` on `port`), then `rmdir /Users/amartins/Desktop/1um/rusty-transmission/target/port.lock`.
6. Update target/sched/inflight-A.txt (A91 LANDED <commit>). Then remove the landing worktree, and delete the branches listed below, now that their content is on `port`.

## Gate (on 3d05d338; every .rc file read by the COORD; record docs/audit/batches/A91/GATE.md; all logs committed on A91 under ci-logs/)
- G0 ci-A91g.log, .rc 0, "CI PASSED" 1x, 2269/0/12 summed. test-names-A91g.log shows 0 missing (3 NOT-OK pairing artefacts of the HK-25 class).
- Unsafe: count-unsafe-A91g.log.
- Full ASan: asan-A91g-full.log, .rc 0, 213 groups. New groups a91_r3 and rw19c leak only at harness sites shim/gtest.rs:640-642 (asan-A91g-a91r3.leaks, asan-A91g-rw19c.leaks).
- Miri, R3 tests: miri-A91g-sb.log/.rc 0 and miri-A91g-tb.log/.rc 0, 2/2 clean each. Unit evidence: miri-A91-R3-sb/-tb.log. The base demo shows UB under SB and TB (miri-A91-R3-base-demo.log, -base-demo-tb.log). The registration mutation fails the session test (a91-r3-mutation.log).
- GRPC: grpc-A91g.log/.rc 0, 2944/2701/243, same classes and ids as A98g. GS: gs-A91g-summary.log/.rc 0, 52/52. GPe: gpe-A91g.log/.rc 0, byte-identical to A98g. Loads in A91g2-load.txt.
- Hang loops: script docs/audit/batches/A91/hang-loop.sh (OWNER ruling: a container-side script, one foreground docker run per batch). Serial 60/60 and parallel 30/30, 0 fail, 0 hang, rc 0 (hang-A91g-serial/, hang-A91g-parallel/, .rc, hang-A91g-load.txt).
- Load slips: both Miri runs started above load 20 (25.15, 20.28) without the wait. Runner 1 slipped into one no-op `for` loop; runner G3 used a `$(git ls-files | grep)` substitution in `git add`.
- No rw31d_* test failed or flaked in G0, ASan or the loops. This relates to B101's finding.

## Skips and rests
- RS-02: skips under D-695 ("the 1:1 line form outranks the rustification"), one row per item with lines in docs/audit/batches/A91/RS-02-note.md, section "Skips under D-695": pex flag table, on_handshake_done admit, rechoke split, flag predicate table, get_peer_candidates hoist, dead-code deletes. Rests (other files or ownership): the peer_common.rs enum, the wishlist and tr_peer_info_test items, the torrent.rs Vec shape; all in RS-02-note.md. Partial sorts: same set; the order of tail effects (peer_disconnect emits and logs, free order) is now unspecified, as upstream; CORRECTION rows peer_mgr.300/350/351/401/403.
- RS-04: skips under D-695, with lines, in RS-04-note.md: enums and sentinels that cross files, S4, S5, S6, S7, hot-spot splits, S11 test copies (1:1 test ports), delete_func 4629-4639.
- **Getters rest (OWNER, D-10804):** `name`, `file_subpath` and `webseed` stay `&Vec<u8>`. They need torrent.rs:3959, 7831, 7921 and rpcimpl.rs:594 (lines at 3d05d338). Home: the cell after RW-31f lands; the OWNER has granted those lines to it for then. `comment`, `creator`, `source` and `errmsg` are done.
- **RW-19c wave 2 item** (written into docs/audit/PLAN-units-rewrites.md, RW-19c entry): "rpcimpl `session_mut` forms a whole-session `&mut tr_session` (C6s residual); rpcimpl.rs:331 (38 uses, including rpcimpl.rs:889 `session_mut(session).torrents()`) overlaps a curl-thread `&tr_torrents` read wherever it runs without the session lock, the same SB pattern BUG-94 R3 removed for `tr_torrent` bytes. Pre-existing, not changed by R3."
- R3 rests: the SAFETY text at session.rs:8593 (addTorrent's block) should absorb the trailing comment at 8596 when someone next holds that line. Mutations M1 and M3 of R3-note.md were not run.

## For the user's list
- Denied (auto-mode classifier), not retried: a worker's edit of torrent.rs lines 3959, 7831 and 7921, which turns the `name`/`file_subpath` callers into the slice form. The worker could not quote the command; it was an Edit-tool change of those three call lines in target/wt/A91-get/crates/libtransmission/src/torrent.rs.
- From A98, still left: target/wt/A98-S8 and target/wt/A98-S9 (refused deletes).

## Clean-up done (D-665)
- Worktrees removed: A91-R3, A91-RS02, A91-RS04, A91-get, A91-g2, then A91 (after this commit). No swa containers. Heavy slots heavyA2 and heavyA3 released. Scratch file target/sched/a91-devcheck-run.txt deleted.
- Branches KEPT (their commits are not on `port` until A91 lands; delete after landing, one `git branch -D` each): A91 (this head), A91-pre a06767b8 (A91 before the rebase onto B101), A91-R3 582d7bf9, A91-RS02 2bb45dbf, A91-RS04 df7ded59, A91-get 301d66c5.
- Free disk: 82 GiB at the start, 45-47 GiB after the gate, before the clean-up. The figure after the clean-up is in the final report to the OWNER.

## Gotchas
- Worker edits on a detached gate worktree delete tracked p4 logs (rpc-diff-p4*, difftest-peer-p4.log); restore them with `git checkout --`.
- miri.sh appends to the tracked ci-logs/miri-p4.log; restore it after each run.
- The C97 hang-loop script does not cover rw10/rw13a/webseed. A91's adapted copy (HL_MODE=serial|parallel) does.
- An opus design review before coding caught two must-fixes (the share exposed `&tr_bandwidth`, which reaches `allocate`/`peer_`; no test of the production clamp). Keep that step for soundness units.
