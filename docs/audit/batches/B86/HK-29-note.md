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

## Extra tries (worker 90-12, scratch worktree B86-H29y at 18dc8d67, D-9651)

Result unchanged: NOT SHOWN. No script change.

| try | commands (xargs -P 2, cold target/linux each time) | rc | time | observation |
|---|---|---|---|---|
| 4 (host + container, same dir) | container `scripts/dev.sh cargo build --workspace --all-targets`; host `CARGO_TARGET_DIR=<wt>/target/linux cargo check -p tr-wildmat-sys -p tr-libb64-sys -p tr-crcany-sys -p tr-libdeflate-sys -p tr-libpsl-sys -p tr-libutp-sys` | 0 / 0 | 54 s (host 11.5 s) | no "Blocking waiting for file lock" on the host, none on the build dir in the container; no rcgu/could not compile. The host wrote into target/linux/debug while the container build ran. An earlier first attempt with host `cargo check -p utils` died on the host without cmake (tr-libevent-sys), unrelated. Host and container locks do look independent (host never waited), but the host job finished before any shared output was relinked and did not corrupt the container build. |
| 5 (delete mid-build) | job 1: container `cargo build --workspace --all-targets`; job 2: container `cargo build -p libtransmission` into /w/target/delay (a delay by real work), then `rm -rf /w/target/linux/debug/deps` | build 0, delete 0 | 107 s | first run: delay too short (delete at +9 s). Second run: delete at 04:41:04, 51 s after the build started (04:40:13) and 55 s before it ended (04:41:59), i.e. in the middle of compiling. The build still ended rc 0 ("package cache" lock lines only). `rm -rf debug/build` was also run once in an earlier, too early run (+about 3 s): rc 0. |

Explanation of try 5: cargo had already created and was only reading its fingerprints and writing new outputs into deps; a delete of an already-compiled part is rebuilt or not read again within the run, so no object file was missing. The exact window of A88 (delete or clean between rustc writing `*.rcgu.o` and the archive step) was not hit, but the A88 error path is not under debug/deps (see below), so try 5 is not the same mechanism either way.

### A88 and C87 records (read only)
- A88 G0 (e99e11f8, interim check A88i3, ci-A88i3-try1.log): `error: failed to build archive at /w/target/linux/debug/build/utils/4d6e9ba101d257ee/out/libutils-....rlib: failed to open object file .../utils-....rcgu.o: No such file or directory`, then `could not compile utils (lib)`. Passed on the retry. The worker states the log shows no second process; the "another cargo into the same dir" cause is inferred only (it cites the asan.sh comment about parallel cargo relinking). The object lives under `build/utils/<hash>/out`, not under `deps`, so a plain second `cargo build` of the same workspace (which only touches its own hash) is an unlikely writer; the candidates are a delete or clean of that dir, or a concurrent job on a different target triple/profile sharing `debug/build`.
- C87 (d207b010, docs/audit/batches/C87/gate-findings.md finding C): the ASan failure was `error: could not compile utils (test "uns19_rest") due to 1 previous error`, i.e. a rustc diagnostic, not a missing object; the text was lost because asan.sh drops the JSON compiler messages. Two reproduction attempts with the same flags passed; load average about 17-18; another runner used the same worktree. C87 classified it unexplained. It is therefore not clearly the same class as the A88 `rcgu.o` failure (different error text), only the same crate `utils`.
- No coord-87/88 handover file exists in handover/ (only coord-81..86, 89).
- Both occurrences hit crate `utils`, with the machine under heavy load; neither log names a second process.

Proposal (no script changed, report to COORD first): none to implement, because nothing reproduced. If the COORD wants insurance, cheap steps are (a) keep the RULEBOOK "Builds" rule, (b) have asan.sh `tee` the JSON compiler messages (C87 finding C home), (c) a lock directory in ci.sh only if a third occurrence shows two processes.

Evidence: ci-logs/B86-HK29-try4-container.log, B86-HK29-try4-host.log, B86-HK29-try5-build.log, B86-HK29-try5-delete.log.
