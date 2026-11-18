# COORD 42 handover (cleanup, D-4800..D-4899), 2026-11-18

State: done. Free disk on /System/Volumes/Data went from 26 GiB at 13:00 (36 GiB when the plan was written) to 63 GiB. Live cells A39, B41, C40, the branch B31, swa/swb/swc, and every running container were not touched.

Evidence:
- Inventory: target/sched/cleanup-42-inventory.md
- Plan: target/sched/cleanup-42-plan.md
- Deleted branches, with a restore command each: handover/deleted-branches.md
- Untracked logs copied out of removed worktrees: target/cleanup-42-salvage/ (5 MB)

## Done
- **Worktrees:** 83 closed worktrees removed with `git worktree remove`, using single `--force` after the checks.
  - W1 removed 41: A19*, A22, A27, A29*, A35*, A38*, B03, B23-BUG-41, B25, B31-*, plus the gate roots a35root-2, a38root-base and a38root-head.
  - W2 removed 42: C12* through C36*, plus TB13*, TB15* and TB17.
  - No removed worktree had a build dir.
  - C32-DT's 92 changes were deletions of committed ci-logs files.
- **target/ deletions:**
  - Unregistered copies wt/A11-BUG-29-before, wt/B23-gate-1-copy and wt/TB17-copy.
  - Build output: linux, linux-asan/{aarch64-unknown-linux-gnu,debug}, linux-u9a, linux-u9b, linux-u10c, linux-nightly/miri, debug, host and line-check.
  - Copy roots g2root, b25-gate-copy, b25-gp-base, b31-gate-copy, b31-gate-copy2, b31-44-gate-copy and b31-44-gate-copy2.
  - b31-devcheck-* (6 dirs) and asan-B02-BUG-61.
  - About 15 GiB in total.
- **Locks:** removed the stale target/heavyA1.lock and heavyB1.lock.
- **Docker:**
  - Containers rdrust-34371 and rdref-34371, and network rpcdiff-net-34371.
  - Images c16-/c18-rusty-transmission/transmission (4 tags), 4 dangling transmission builds, u10c-prof:latest and p5u4b-amd64-dev:latest.
  - `docker builder prune -f` freed 2.5 GB. I held target/gdc.lock for the image and cache steps and released it afterwards.
- **Branches:** 103 deleted with `git branch -D`, one at a time.
  - 28 were ancestors of `port`.
  - 12 had no `+` in `git cherry port`.
  - 63 had `+` commits whose subjects all appear in `git log port`.

## Kept, and why
- **Worktrees:**
  - target/a35root-1: detached HEAD eaa2fd72, not on `port` and in no branch, plus an untracked plain.sh.
  - target/wt/A11: an untracked file whose name contains a newline.
  - target/wt/A29-rt: tools/u10d/Cargo.lock differs from `port`.
  - target/wt/A29-shut (2.9 GiB): untracked run/ holding compose.yml, bl.py and bin/.
  - target/wt/A38-GT: untracked run.sh.
  - target/wt/TB17-base: 34 staged changes that differ from `port` (port_forwarding_upnp.rs, peer_mgr.rs and others).
- **Branches:**
  - A11, A29-shut and A38-GT are checked out in kept worktrees.
  - C18R and C18S each have a "C18: cell gate logs" commit whose subject is not on `port`.
  - All live-cell branches, `port` and `main` are kept.
- **target/:**
  - soak (3.2 GiB), soak-bin (5 MB) and soak-long (2.7 GiB) belong to the user's soak.
  - difftest, difftest-lib and difftest-peer hold C++ reference drivers, and u10c holds refbin.
  - u11, rpc-diff, disk-compat and swarm hold gate results.
  - Also kept: linux-asan/asan-out, linux-nightly/native (no CACHEDIR.TAG), linux-nightly/miri-out and its *.tsv files.
  - Small scripts and .rc files under target/ and target/wt/.
- **Locks:** target/heavyB.lock is not empty (it holds a file named `owner`), and an earlier removal was denied.
- **Docker:**
  - Nine unlinked volumes (sb-target, sb-target-net, sb-target-cfg, rmbx-cargo-target, s2-target, rmbx-cargo-reg, sb-cargo, s2-cargo, s1-cargo; about 7.5 GB). Their contents are vpn-sidecar / s2-wireguard build output and plain crates.io caches, which belong to another project and not to rusty-transmission.
  - Also kept: transmission:*, dev:*, reference:4.1.4, the base images, the cargo-registry volume and diskcompat-net.
  - There are no soak-* images, containers or volumes.
- **Stashes:** all 4 kept (TB13 x2, B03, C10).

## What the user could still delete by hand
Each command needs a look first.
- `git worktree remove --force /Users/amartins/Desktop/1um/rusty-transmission/target/wt/A29-shut` frees 2.9 GiB. Its run/ is a soak/test harness from A29-shut.
- The same command for target/wt/TB17-base, target/wt/A29-rt, target/wt/A38-GT, target/wt/A11 and target/a35root-1 frees about 0.2-0.3 GiB each. Check the kept reasons above first.
- `docker volume rm sb-target sb-target-net sb-target-cfg rmbx-cargo-target s2-target rmbx-cargo-reg sb-cargo s2-cargo s1-cargo` frees about 7.5 GB, but these belong to the vpn-sidecar/s2 projects, so it is the user's call.
- `rm -rf /Users/amartins/Desktop/1um/rusty-transmission/target/soak` frees 3.2 GiB once the soak is over.
- `rm -rf /Users/amartins/Desktop/1um/rusty-transmission/target/cleanup-42-salvage` frees 5 MB of untracked logs.

## Gotchas
- `git status` in the main checkout and in several worktrees fails with "bad object HEAD in submodule upstream". To check those, use `git status --porcelain --ignore-submodules=all`. Removing such worktrees needs `--force`.
- Branch objects stay in .git until a normal gc. Any deleted branch can be restored with `git branch <name> <id>` from handover/deleted-branches.md.
