# COORD 27 handover (track A, wave A27, D-3300..D-3399), 2026-11-18

## State
Wave closed. port = 68bd6256 + this handover. D-3300, D-3301 used. target/sched/inflight-A.txt: nothing in flight. Worktree target/wt/A27 (branch A27, fix + logs, already cherry-picked onto port) kept; its build dir target/wt/A27/target deleted.

## Done
- Checkpoint docker-ci on port 1bf4858a: smoke FAIL both arches (docker stop -> 137). Logs committed d5235985 (ci-logs/docker-ci-checkpoint-1bf4858a.log + per-step).
- Cause: UPnP close deadlock in port_forwarding_upnp.rs (stale `discover_handoff.delivered`, from A11 BUG-43d). Fix + regression test on port 12a98ee8; gate logs 6559e1dd: G0 1064/0/12, unsafe 3618; DOCKER-CI PASS arm64 + amd64 (D-3301).
- Unsafe +3 trace: scope difference (D-2801 counts shim/, count-unsafe.sh excludes it), no untraced lines (D-3300).

## Next
- UNS-05 (remove explicit AssertSend::new blocks) now also covers the one in the new upnp test.
- Hang only shows when discovery fails repeatedly: host tests with network did not catch it; docker smoke step 6 is the end-to-end check.

## Gotchas
- docker-ci from a worktree with copied upstream/ subtrees (no .git) logs `dirty=dirty` (git -C upstream falls through to the parent repo); the source-hash/stale check still passes, so the run is valid.
- `git status` in the main checkout fails on the upstream submodule: use `--ignore-submodules=all`.
- docker-ci per-step logs use fixed p5 names and are tracked: copy to batch names, then `git checkout --` the p5 files.
