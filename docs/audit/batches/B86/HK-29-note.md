# HK-29 note (worker 90-7, cell B86)

Result: NOT SHOWN. No script change.

Setup: scratch worktree B86-H29x at 18dc8d67. dev.sh mounts the worktree at /w and builds into /w/target/linux (asan.sh: /w/target/linux-asan; difftest runners: /w/target/linux-u9a and similar), so two runs in one worktree share one target directory over the Docker Desktop bind mount. Target dir deleted before each try.

| try | commands (two at once, xargs -P 2) | rc | time | lock lines |
|---|---|---|---|---|
| 1 | 2x `scripts/dev.sh cargo build --workspace --all-targets` | 0 / 0 | 74 s | "Blocking waiting for file lock on package cache" and "on build directory" (run 2) |
| 2 | `cargo build --workspace --all-targets` + `cargo test --workspace --no-run` | 0 / 0 | 78 s | "Blocking waiting for file lock on build directory" |
| 3 | 2x the asan.sh build command (nightly, `-Zsanitizer=address`, `--target aarch64-unknown-linux-gnu`, `-p daemon -p utils -p libtransmission --bins`) in target/linux-asan | 0 / 0 | 45 s | package cache and build directory locks both seen |

No `rcgu.o` error, no "could not compile", no ASan transient. Cargo's flock works over the bind mount in these runs: the second build waited and both finished. The occurrences (A88 G0 missing rcgu.o, C87 ASan compile transient) may have had another cause (a third concurrent process such as clippy/cargo test sharing the dir while a `rm`/clean ran, or load); not reproducible here. RULEBOOK-OPS "Builds" (D-19043) stays the mitigation.

Fix: none. Acceptance: reproduction does not fail before a fix, so nothing to change (the plan's "if not reproducible" branch).

Proposed status line: `- Status: closed "not shown" (B86, D-9650): 3 concurrent-build tries in one target directory all rc 0, cargo flock waits; no script change; RULEBOOK-OPS "Builds" rule kept.`

Evidence: ci-logs/B86-HK29-repro.log.
