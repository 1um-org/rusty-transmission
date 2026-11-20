# HK-22b part 2: `pkg:difftest` rc 101 under the ASan run (analysis only)

Worker C84-D, base 88caea24. Analysis phase: no cargo, docker or build was run; everything below is read from `ci-logs/`, `scripts/asan.sh`, `tools/difftest` and the HK-22 notes (docs/audit/batches/B74/HK-22-diagnosis.md, -fixer-note.md, -review1.md).

## 1. Verdict

The evidence does NOT yet name the cause of the V66 rc 101 (the one case D-19006 calls unexplained). Two of the three families of rc 101 in the logs are fully explained and fixed (A29: missing `upstream/`; B72: `$tgt` not exported, D-7805). The V66 one stays open: no per-process output survives, the group has only one wall-clock-sensitive test, and 13 later rounds at load up to 139 did not reproduce it. Most likely cause: `tr_dht_020_bootstrap_port_parse_matches_libstdcxx` missing its 96-120 ms ping pump window under CPU starvation (candidate 1). One container run decides it (section 5). The unconditional finding is a harness defect: the failing group's output is overwritten or cut, so every rc 101 so far was lost (section 6).

## 2. How the group runs (scripts/asan.sh)

- `pkg:difftest` is `-p difftest` from `others` (asan.sh:~165-170). Pre-phase (asan.sh:~176-190) builds `cargo test -p difftest --no-run` once and records every test executable of the package: `main` (0 tests), `difftest-lib` (0), `difftest-peer` (0) and the integration test `tests/lib_regress.rs` (5 tests until UNS-17a/B67, 6 since `ping_addr_with_mismatched_family_is_not_parsed`).
- `run_group` (asan.sh:~118-140) runs each executable in turn with cwd = the package dir, appends all output to `asan-out/test-pkg_difftest.txt`, and keeps the FIRST non-zero exit code as the group rc. Then, for `pkg:*`, it runs `cargo +nightly test --doc --target $tgt -p difftest` (difftest has no lib: `error: no library targets found in package difftest` is ignored by the grep at asan.sh:~139) and appends its output.
- `asan_verdict` (asan.sh:~28-58): rc 124 = timeout; "ERROR: AddressSanitizer" = ASAN-ERROR; any other non-zero rc is `test-failed` unless LSan alone explains it (needs "ERROR: LeakSanitizer" and no `panicked at`/`failures:` and at least one ok result). Therefore a `pkg:difftest rc=101 test-failed` with NO `+LEAK` suffix means: no ASan report, no LSan report, and either (a) a test binary exited 101 (Rust test harness: a failed test or a panic outside a test thread) or (b) the `cargo test --doc` step failed with a message other than "no library targets found" (cargo itself also exits 101 on its own errors).
- The summary column is `grep "^test result" | tr '\n' ' ' | cut -c1-160` (asan.sh:~37): 160 characters hold the first result line and a bit of the second (each is ~107 characters). The 4th result line in the group output (lib_regress) is almost never visible. This is why every summary line reads "0 passed ... 0 passed" and why "0 passed in that group" in the recent full logs says nothing about whether lib_regress ran (see section 4).

## 3. rc table (every log with a `pkg:difftest` line)

Totals over `ci-logs/asan-*.log` and `gr-A29*.log`: 75 lines rc=0, 9 lines rc=101 (6 distinct runs counting copies: summary/full duplicates collapsed to 3 runs; B72 is 2 runs). No other rc (no 124, 134, 1).

rc 101 (3 runs):

| Run (logs) | Commit / date | Other groups in same run | Explained? |
|---|---|---|---|
| A29 (asan-A29-full.log:189, asan-A29-full-summary.log:878, gr-A29-asanleaks-before.log:277, gr-A29-asanleaks-after.log:273, gr-A29-asanleaks2-containercheck.log:32) | COORD 29, 2026-11-18, root copy without `upstream/` | pkg:utils 101, pkg:line-check 101 (FAILED), torrent_metainfo_test 101, libtransmission:non-lib 101 | YES (section 4a). Per-group output kept: `asan-A29-full-pkg_difftest.out.log` |
| B72 (asan-B72-full.log:152, asan-B72-pkg-rerun.log:15) | B72g c5fb6280, 2026-11-19 21:47Z | all 15 pkg:* groups 101 (even the sys crates with 0 tests) | YES (section 4b), D-7805, fix e7cc14d5 |
| V66 (asan-V66-full.log:194, asan-V66-summary.log:882) | port 07a54259 (code ac9b6b19), 2026-11-19 12:05Z, load 15-50 | ONLY pkg:difftest of the 15 pkg groups; also peer_msgs 134, handshake 1, timer 1, quark 124, peer_io and non-lib ASAN-ERROR | NO |

rc 0 (the rest): every other full or partial run of the B74-A2 before/after rounds (13 rounds, load up to 139, 6 passed shown in 7 of them), B72f, A63*, A68*, A73*, A75, A78*, A82, A82r, B74*, B79, C46*, C61*, C77*, A11-cell2, A35, A38*, A39 and the V66 reps (asan-V66-rep-others-{1,2,3}.difftest.out: 5 passed each, 2.7-3.0 s; asan-V66-rep-pkg_difftest-{1,2,3}.log are "no test groups selected" because `pkg:difftest` is not a selectable group word, see section 5).

Per-process output available: A29 only (`asan-A29-full-pkg_difftest.out.log`), plus reps `asan-V66-rep-others-*.difftest.out` (passing) and `asan-B74-A2-{before,after}-pkg_difftest-*.log` (passing). Nothing was kept or committed for the failing V66 group (VERIFY.md:29 "failing names lost (outputs overwritten by re-runs)": `asan-out/test-pkg_difftest.txt` is a fixed name per group and `: >"$f"` truncates it at the start of each run).

## 4. Candidates, ranked

### Ruled out (explained runs)

4a. A29: lib_regress `session_455_intervals_equal_upstream` panicked at `tools/difftest/tests/lib_regress.rs:164:89` `Os { code: 2, NotFound }`, i.e. `upstream/libtransmission/session.cc` (read through `repo_file()`, CARGO_MANIFEST_DIR/../..) was missing: the A29 gate ran on a copy root without the upstream tree. Same run: line-check `scaffold_output_passes_checker` "cannot read /w/tools/line-check/../../upstream/libtransmission/error.h" (asan-A29-full-pkg_line-check.out.log); utils 101 for the same class. Result line `4 passed; 1 failed`. Does not apply to V66: V66's pkg:line-check (same run) was rc 0 with its upstream-reading test ok, and VERIFY.md:3 says the worktree had a full `upstream/` copy. Does not apply to any later run either (the toolkit mounts `$MAIN/upstream` at /w/upstream:ro).

4b. B72: `cargo test --doc --target $tgt` with `$tgt` unexported inside the `xargs bash -c` children (error: `"--target" takes a target architecture as an argument`), so every pkg:* group got rc 101 at the doc step, including packages with no tests. Fixed by exporting `tgt` (asan.sh:~140). Does not apply to V66: that run's asan.sh (07a54259 does not contain e8c64eb2, checked with `git merge-base --is-ancestor`) still had the literal target, and 14 of the 15 pkg groups passed their doc step.

### Remaining candidates for V66

1. Timing: the DHT bootstrap test misses its pump window under CPU starvation. MOST LIKELY, UNPROVEN.
   - What: `tr_dht_020_bootstrap_port_parse_matches_libstdcxx` (lib_regress.rs:25-90) calls `dht::run()` 25 times (tools/difftest/src/lib_dht.rs:150-190). `run` creates the real `tr_dht` with a `MockTimer` that forces every timer interval to 5 ms (lib_dht.rs:~80), pumps `event_base_loop(NONBLOCK)` with a 1 ms sleep for a wall-clock window of `60 + (n_lines + 2) * 12` ms (96 ms for a one-line file, 120 ms for two lines; lib_dht.rs:171-176), then reads the ping list. The test asserts `got.len() >= expected.len() && got[..n] == expected` (lib_regress.rs:~85-90): fewer pings than expected = `assert!` panic = rc 101 with a "bootstrap file ...: pinged [...]" message, no ASan/LSan text.
   - For: it is the only timing-dependent test in the group (the other 5 are file/constant checks); the window is wall-clock and independent of `TR_TEST_DEADLINE_SCALE` (HK-22 scaled `waitFor`, never this loop; diagnosis section 1 row 4 named it as the one timing candidate); V66's full run was at load 15-50 with a fresh ASan build, the same regime in which peer_msgs/handshake/timer/quark failed; output kind is exactly what a test panic gives (test-failed, no LEAK suffix); two timer ticks (5 ms each) plus the ping must land in 96-120 ms, i.e. a descheduling of the process of 60-100 ms, ordinary at load 40+ with ASAN_JOBS=4 and a parallel build.
   - Against: not reproduced: V66 reps 3/3, B74-A2 10/10 after plus 3/3 before at start loads 15-140 (peer_msgs ran next to it), B72f and 40+ later full runs all rc 0; the 5 ms mock interval gives 15+ ticks of slack in a 96 ms window, so starvation of ~80 ms inside one of 25 calls is needed, and it would also have to hit a thread that loops with a 1 ms sleep.
2. Doc-test step error other than "no library targets found" (cargo exit 101).
   - For: asan.sh keeps the doc rc (B72 proves this path alone yields 101 with all result lines ok); the V66 summary is indistinguishable from it; 15 pkg doc steps ran concurrently, and tr-libpsl-sys rebuilds on every cargo run (D-3501), so a cargo-level failure is conceivable.
   - Against: for a package without a library, cargo refuses before building anything (target selection comes before compilation), so concurrent rebuilds cannot reach difftest's doc step; the 14 other pkg groups passed their (real, building) doc steps in the same run; 75 rc=0 lines. Only a different cargo message (disk full, killed, registry lock timeout) would fit.
3. Environment: `/tmp` write failure. `dht::run` does `create_dir_all`/`fs::write` under `/tmp/u9a-dht-rs-<pid>-<lineno>` with `.unwrap()` (lib_dht.rs:~152-156): ENOSPC or a pid clash would panic = 101. Against: in a container with a private /tmp a clash needs the same pid twice in the same minute and a stale dir (the dir is removed first); ENOSPC would have broken the other 100+ groups of the run too. Lowest.
4. Libtest harness exit 101 from a panic outside a test (main-thread or `extern "C"` abort is 134, not 101): no mechanism in these 5 tests; ruled out for peer_msgs-style aborts (those are 134).
5. A real ASan/LSan finding: ruled out by the verdict kind (a report forces ASAN-ERROR or +LEAK; LSan's own exit code is 23, not 101).

## 5. Smallest container run that decides between candidates 1 and 2 (and 3)

The failing output must be kept. Cheapest decisive run (warm `$WT/target/linux-asan`, i.e. after one `asan.sh build` plus the `others` pre-phase; a cold build is 15-25 min and needs the quota back): run the prebuilt lib_regress executable alone in a loop under CPU load inside ONE test container, keeping every output:

```
docker run --rm -i --name C84-D-1 --user "$(id -u):$(id -g)" -v "$WT":/w -v "$MAIN/upstream":/w/upstream:ro -v rusty-transmission-cargo-registry:/cargo -w /w -e HOME=/tmp -e CARGO_HOME=/cargo -e RUSTUP_HOME=/usr/local/rustup -e TMPDIR=/tmp -e IN_CONTAINER=1 -e CARGO_TARGET_DIR=/w/target/linux-asan -e TR_TEST_DEADLINE_SCALE=5 -e ASAN_OPTIONS=detect_leaks=1:detect_stack_use_after_return=1:strict_string_checks=1:symbolize=1 -e ASAN_SYMBOLIZER_PATH=/usr/local/bin/llvm-symbolizer rusty-transmission/dev:latest bash -c '
  set -u; exe=$(awk -F"\t" "\$1==\"lib_regress\"{print \$2}" /w/target/linux-asan/asan-out/test-bins.tsv)
  [ -x "$exe" ] || { echo "no lib_regress exe"; exit 2; }
  mkdir -p /w/ci-logs/hk22b; for i in $(seq 1 40); do yes >/dev/null & done
  fail=0; for i in $(seq 1 60); do
    (cd /w/tools/difftest && CARGO_MANIFEST_DIR=/w/tools/difftest timeout 300 "$exe") >/w/ci-logs/hk22b/run-$i.txt 2>&1; r=$?
    echo "run $i rc=$r load=$(cut -d" " -f1 /proc/loadavg)"; [ $r -eq 0 ] || fail=$((fail+1))
  done; echo "fails=$fail of 60"; kill $(jobs -p) 2>/dev/null; exit 0'
```

(40 `yes` processes in the same container, not a separate load container; if the COORD's rule "no load containers" reads against it, use `taskset -c 0` for the test and the `yes` loop on the same core instead, same effect with 4 loaders.) The `test-bins.tsv` columns are target name and executable (asan.sh:~60-66). Expected time with a warm build: 60 runs x 3 s unloaded, up to 60 x 15 s = 15 min under 40 loaders; stop after 5 failures. Decision:
- A failure whose output contains `bootstrap file ...: pinged [...]` (panic at lib_regress.rs ~85/90) = candidate 1 confirmed. Fix: section 7.
- A failure with another panic message or an ENOENT/ENOSPC = candidate 3/4, message names the file.
- 0 fails of 60 at load > 30 (check the loadavg column) makes candidate 1 improbable; then run the doc step alone, same loop, `cargo +nightly test --doc --target aarch64-unknown-linux-gnu -p difftest` x 30 while 15 other `cargo test --doc -p tr-libpsl-sys` run in parallel, keeping output; a non-"no library targets" error = candidate 2.
- Even with no failure, deliver the harness change in section 6 so the next natural occurrence is captured.

## 6. Harness defects found (apply regardless of the cause), asan.sh only, not applied here

- `run_group` truncates `$out/test-<group>.txt` at the start of every run and keeps it under `target/linux-asan`, so reruns and worktree cleanup erase the evidence; the summary shows 160 chars. Proposal (asan.sh, after `vo=$(asan_verdict ...); v=$?`, line ~143): when `$v` is non-zero, copy `$f` to `/w/ci-logs/asan-fail-${n//[:\/ ]/_}-$(date -u +%Y%m%dT%H%M%SZ).txt` (/w/ci-logs, next to asan-p4.log: the worktree, or the gate copy root) and make the verdict line carry the first panic line: add to `asan_verdict` (asan.sh:~52) a `pan=$(grep -m1 -E "panicked at|^error" "$f" | cut -c1-120)` and print it as a fifth tab column when non-empty.
- The summary cut (`cut -c1-160`, asan.sh:~37) hides all but the first 1-2 test results; the "0 passed" in `asan-A82r-full.log:174` and most other lines is an artifact of the order of the executables, not evidence that no difftest test ran. Proposal: sum `passed`/`failed` over all `^test result` lines (`awk`) and print `N passed; M failed; I ignored (K result lines)`. This changes the verdict line format, which `scripts/ci-*.sh` and the GA record comparisons parse by `rc=` only; check `grep -rn "test result" scripts/` before applying.
- Whether lib_regress runs in the recent full runs: yes by construction (the pre-phase selects `-p difftest` and lists the lib_regress executable, as the B74-A2 reps show 6 passed from the same script); the summary line cannot show it for A82r. The per-group `.txt` files of that run are gone (build dir removed), so this cannot be re-checked from logs. After the harness change above it can.
- `pkg:difftest` is not a selectable group: `asan.sh test pkg:difftest` builds no group (the V66 reruns say "no test groups selected" for exactly that). `others` is the selector (asan.sh:~163 `grep -qw others`). Proposal: also accept a `pkg:<name>` word (one `grep -qw -- "pkg:$p"` next to the `others` test, asan.sh:~164-167). Low priority; not needed for the run in section 5.

## 7. Proposed fix if candidate 1 is confirmed (not applied)

File `tools/difftest/src/lib_dht.rs` lines 171-176 (C61/RW31B's file per inflight-C.txt:6, so the COORD must schedule it after RW31B lands or hand the hunk over): make the window the larger of the current formula and a wait for the expected pings. Smallest form: scale the window with the same env the other tests use, read here directly because `common.rs`/lib_dht.rs are `#[path]`-included in the `difftest-lib` bin where `tests/test_fixtures.rs` does not exist:

`let scale = std::env::var("TR_TEST_DEADLINE_SCALE").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(1).clamp(1, 20);` then `from_millis((60 + n_lines * 12) * scale)`.

With the env unset (scripts/difftest-lib.sh, GL gate) the window is unchanged, so the GL byte comparison (`n=<count> [...]` includes the ping count) is unaffected; under asan.sh (exports 5) the window is 5x. A test-side alternative (no scale): make `run` return once `pinged.len() >= expected` (needs `expected` passed in; changes `run`'s signature used by difftest-lib.rs, more edits). Needs a unit test for the env parse only if a helper is added; no existing test line changes, none removed. If instead the cause is candidate 2 or 3, the fix is in asan.sh (keep the doc step's non-"no library" error text in the verdict) or in lib_dht.rs (`unwrap` -> message), to be decided from the kept output.

## 8. Not done / needs a decision

- No reproduction was run (analysis task; track build quota full).
- The harness change (section 6) is the one concrete edit I recommend now; asan.sh is on my file list "only if the cause needs it", so it is deferred until the COORD decides.

## 9. Outcome of part 2 (reproduction run, COORD ruling: no load processes, container CPU limit instead)

Result of the CPU-quota series: no reproduction. Result of the stall injection (see 9b): MECHANISM SHOWN, natural occurrence in V66 not proven (see 9b).

- Build: `cargo +nightly test --target aarch64-unknown-linux-gnu -p difftest --no-run` with the asan.sh RUSTFLAGS/CFLAGS in a container (48 s, warm cache), then the prebuilt `lib_regress` executable run directly as asan.sh does (cwd tools/difftest, CARGO_MANIFEST_DIR set, TR_TEST_DEADLINE_SCALE=5, asan.sh ASAN_OPTIONS), one `docker run --cpus=N` container per series, no other load process. Host load average 16-30 during all series.
- Series `--cpus=0.25`: 60 runs, 60 rc 0, each "6 passed; 0 failed" (ci-logs/hk22b-C84-repro-0.25-run{1..60}.log/.rc, uptime before 15:11 load 29.96, after 15:14 load 22.60: ci-logs/hk22b-C84-repro-0.25-uptime-{before,after}.log).
- Series `--cpus=0.1`: 60 runs, 60 rc 0, each 6 passed, slowest 3.8 s (ci-logs/hk22b-C84-repro-0.1-run{1..60}.log/.rc, uptime before 15:14 load 22.60, after 15:17 load 16.22). The limit is effective: a shell busy loop in a `--cpus=0.1` container (cgroup cpu.max `10000 100000`) takes 12.1 s against 1.16 s unlimited, the limit caps CPU-bound code, but the test is sleep-dominated (libtest times 2.45-3.81 s, median ~2.58 s, equal to the unloaded 2.58 s; the 25 wall-clock windows alone sum to ~2.45 s) and no throttle count was recorded, so it is not shown that any ping window was stalled.
- Candidate 1 (tr_dht_020 window under starvation): not reproduced in 120 runs under a CPU quota that the sleep-dominated test mostly stays under; the quota does not model V66's run-queue contention, so those series neither support nor weaken candidate 1. The stall injection below does decide the mechanism.
- Doc-step follow-up (candidate 2): `cargo +nightly test --doc --target aarch64-unknown-linux-gnu -p difftest` x 30, each iteration with 15 concurrent `cargo test --doc -p tr-libpsl-sys` in the same container (ci-logs/hk22b-C84-doc-{1..30}.log/.rc). All 30 difftest doc steps end with cargo rc 101 and the single message `error: no library targets found in package difftest` (the case asan.sh ignores); no other error text in any of the 30 logs. So the doc step of a lib-less package always exits 101 and is correctly ignored; candidate 2 is not supported (a different cargo message, e.g. disk full, would still fit but never occurred).
- Candidates 3 (/tmp write failure), 4 and 5 stay as ranked in section 4 (unproven, unlikely). Open finding wording: rc 101 of `pkg:difftest` in V66 (07a54259, load 15-50) has no surviving output; 120 starved runs and 30 doc-step runs did not reproduce it; the harness change below captures the output if it recurs.

Harness change (scripts/asan.sh, applied, section 6): (1) a failing group's per-process output is copied to `/w/ci-logs/asan-fail-<group>-<UTC time>.txt` (the worktree mount) and the log prints `  kept <path>` and `  first panic: <first "panicked at" or "error" line>`; (2) the summary column sums `passed` and `failed` over every `test result:` line: `N passed; M failed; I ignored (K result lines)` instead of `cut -c1-160`. The leading columns (`group<TAB>rc=<n><TAB>kind<TAB>`) are unchanged; `grep -rn "test result" scripts/` shows no consumer of the old text (only amd64-tests.sh and miri.sh, which read their own logs). Before/after of the same saved output of the pkg:difftest executables (ci-logs/hk22b-C84-asan-harness-before-after.log):
- before: `pkg:difftest	rc=0	clean	test result: ok. 6 passed; ... finished in 2.58s test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filt`
- after: `pkg:difftest	rc=0	clean	6 passed; 0 failed; 0 ignored (4 result lines)`
The failure branch was exercised on a synthetic failing output outside asan.sh (the snippet cut from the script; same log), not in a full asan.sh run. The `pkg:<name>` selector proposal (section 6, last bullet) is not applied.
Tests: no test file changed, none removed; no existing test line changed.

## 9b. Stall injection (review item 4; fixer step, container only)

All runs inside the Linux container (prebuilt ASan `lib_regress`, `tr_dht_020_bootstrap_port_parse_matches_libstdcxx --exact`, asan.sh env, TR_TEST_DEADLINE_SCALE 5 unless stated); SIGSTOP then SIGCONT sent by a command run inside the container, never on the macOS host. Logs: `ci-logs/hk22b-C84-stall-series{1,2-repeat,3-sweep,4-fixed,5-deterministic,6-fixed}.log` (one log per series, a header per run with the command), asan.sh branch in `ci-logs/hk22b-C84-stall-asan-branch.log`.

- Series 1 (stalls 50/100/200/500 ms x offsets 0.3..2.4 s from process start, 32 runs): 31 rc 0, 1 rc 101 (run 24: offset 2.4 s, stall 200 ms): lib_regress.rs:88 `bootstrap file "127.0.0.1 80\r\n127.0.0.1 81\r\n": pinged [], C++ pinged ["127.0.0.1:80", "127.0.0.1:81"]`, `test result: FAILED ... finished in 2.57s`, no ASan or LSan text: the V66 signature (rc 101, tr_dht_020, empty pinged list).
- Series 2 (repeat of that point, 10 runs): 0 failures: a fixed wall-clock offset does not hit the same window twice (process timeline jitter).
- Series 3 (sweep 200/500 ms x 46 offsets 0.30..2.50 s step 0.05, 92 runs, unfixed): 1 failure (run 64: offset 1.15 s, 500 ms: `127.0.0.1 -80`, `pinged []`, `C++ pinged ["127.0.0.1:65456"]`). So 2 failures in 134 offset-based runs, each a stall that covered one whole ping window.
- Series 5 (deterministic: the side loop polls for `/tmp/u9a-dht-rs-<pid>-1000`, which `dht::run` creates when its window opens, waits 3 ms, then stalls 200 ms; unfixed code): 8 runs scale unset 7 rc 101, 8 runs scale 5 7 rc 101 (the unfixed window ignores the scale). Every failure has the same message form as above. (A first attempt with delay 0 stalled before the deadline was computed and could not fail; 6 runs rc 0, discarded; a delay of 10 ms gave 1 failure in 3 and 0 of 3.)
- Fix applied (tools/difftest/src/lib_dht.rs, section 7 form): window `(60 + n_lines * 12) * scale`, scale = TR_TEST_DEADLINE_SCALE parsed as u64, default 1, clamped 1..20. Unset env = identical window, so the GL output is unchanged. Series 6 (same deterministic stall, fixed code): scale unset, 200 ms: 6 of 8 rc 101 (as unfixed); scale 5, 200 ms: 0 of 8 failures (same stall passes); scale 5, 500 ms (stall longer than the scaled window of 480-630 ms): 7 of 8 rc 101. So the scale protects against a stall up to about 5x the window, not against any stall.
- What this explains: a descheduling of the test process for longer than the 96-120 ms window, placed at the start of a window, reproduces V66's failure exactly (mechanism shown with evidence). It is NOT proven that V66 had such a stall: no run was observed to fail without an injected stall (120 starved runs and 30 doc-step runs all passed), and the V66 load (15-50, many CPU-bound ASan processes) makes a 100 ms+ descheduling plausible but unmeasured. Status: mechanism shown, occurrence not proven; the fix removes the sensitivity for stalls under ~5x the window and the asan.sh capture will record the output if it recurs.
- asan.sh failure branch exercised for real inside the container (`asan.sh test tests::quark_test`, ASAN_TEST_TIMEOUT=1): `tests::quark_test rc=124 timeout no result line` then `  kept /w/ci-logs/asan-fail-tests__quark_test-<UTC>.txt` (no `first panic` line for a timeout, as intended). The panic path was checked on the real stalled-failure output (rc 101, plus the doc step's "no library targets found" line, which is skipped): `first panic: thread 'tr_dht_020_...' panicked at tools/difftest/tests/lib_regress.rs:88:9: bootstrap file "127.0.0.1 80\n": pinged [], C++ pinged ["127.0.0.1:80"]` (block cut from asan.sh, `ci-logs/hk22b-C84-asan-harness-before-after.log`); an `asan.sh test` group run of pkg:difftest is not possible (`pkg:<name>` is not a selectable group, section 6).
- Tests: no test file changed, none removed.
