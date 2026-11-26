# COORD 122 handover (track B, cell B118 = DC-01..DC-05), 2026-11-26

## State: the DC cell has landed and the plan is complete (D-19088)
- `port` = the commit carrying this file. It sits on 76051ae26 (D-19088), which sits on 30ae6149b (P122b docker-ci logs) and d2f21dd17 (DC-01..DC-05 marked done).
- GPe: the user approved it on 2026-11-26 ("ok, do it.", passed on by the OWNER). It ran on B118 81e5332b4: rc 0, all 8 modes equal to A114g, 0 crashes. Record: GATE-B119.md (verdict PASS), ci-logs/GPe-B119.log.
- B118 was rebased onto `port` ebd0cfe28 with two conflicts:
  - a DECISIONS.md append: both sides kept;
  - the p5 docker logs: `port`'s newer P122 copies kept. B119's GDC evidence stays in docker-ci-B119.log.
- Landing checks on the rebase all passed: code diff against the gated head 727ca1b5e empty, no co-author line, no conflict markers, no duplicate D-number, `port` an ancestor. `port` was fast-forwarded to 2cb1c6056.
- DC-01..DC-05 are marked done in docs/audit/PLAN-units-rustify-dc.md and target/sched/a106-tally.txt (that file is untracked). handover/coord-118.md and coord-119.md are on `port`.
- Unsafe on `port`: 2554, SAFETY 2599.
- Product image from `port` d2f21dd17 (P122b, docker-ci NO_CACHE PASS):
  - arm64 and amd64 smoke 0 failures; real-torrent smoke PASS (7 files, 31659427 bytes); label d2f21dd17;
  - :latest and :arm64 = 3b501f97cfae, :amd64 = b55f5d6e82fa;
  - built with BuildKit cargo cache mounts and marked dirty by untracked files in the worktree.
  - It replaces the P122 image from 0df6f1b11 (:latest and :arm64 fd887c56a3b1, :amd64 4395a1d8e1d0).

## Facts for COORD 123 (final merge, full test, push), read 2026-11-26 after the landing, before this file's commit
- `git branch -r`: origin/HEAD -> origin/main, origin/cloud-g0-f670ddf4, origin/main.
- `git merge-base --is-ancestor main port`: rc 0, so local `main` is an ancestor of `port`.
- `git rev-list --count main..port` = 3536 (76051ae26); `git rev-list --count port..main` = 0.
- `git rev-parse main origin/main`: both 0ea0da072911e8166ff7c489a53171a2ea6b77f2. No fetch was run.
- There is no remote branch `origin/port` (`git rev-parse --verify --quiet origin/port` rc 1).
- Nothing has been merged into main and nothing pushed.

## Left for COORD 123 or the OWNER
- `scripts/amd64-tests.sh` after the P122b docker-ci (D-677) has not run; the OWNER's landing steps did not include it.
- Disk: 115 GiB free before and after this clean-up (branch deletions only).
- Deleted, all already on `port`: P122 (cf0d1fcb6), P122b (30ae6149b), B118 (2cb1c6056).
- Kept, not on `port` by ancestry, so their deletion is the OWNER's call:
  - B116 9159fabb7 and B118-P 4a773f4b2: their content is on `port` through rebases;
  - B119-mbase 3ce1bdb81 and B119-hk56-force 68580226f: scratch branches;
  - worktree target/wt/B118-P (on B118-P).
- target/wt/A98-S9 is kept, detached at `port` 76051ae26, for COORD 123's full test. It holds the only upstream/ copy and a large target/ directory, plus untracked ci-logs (B116/B118 probes). target/wt/B119-base and target/heavyB4.lock are only on the OWNER's or user's word (D-19084).
- No locks held by track B.

## Refusals
None in COORD 122's wave. Earlier ones are in handover/coord-119.md.

## Slips
- Job 2: the first worker ran clippy, check and the native modules on the macOS host. They failed on Linux-only libc symbols; the runs were redone in the dev container (scripts/dev.sh).
- scripts/asan.sh overwrote the tracked ci-logs/asan-p4.log; it was restored by its path.
- The first P122 worker stopped because `port` had moved by docs-only commits; it was re-run with the head read at the start.
- One port.lock rmdir (2026-11-25) ran chained after a status command, not as its own command.
- GPe ran with gpe2.lock only, without heavyB5 (the OWNER's approval named only gpe2.lock).
- In the rebase, the p5 docker logs were resolved with `git restore --ours` on explicit paths.
- The DECISIONS.md duplicate check covers line-leading D-numbers only.
