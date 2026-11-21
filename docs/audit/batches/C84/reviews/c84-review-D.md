# C84 review D: HK-22b part 2 (branch C84-D, 015e3b02 + e73aecdc, base 88caea24)

Reviewer: separate opus, read-only (reads and git only). No co-author lines on the branch (checked).

## Verdict: FIX (4 items; none blocks the analysis itself, all are small)

## Findings per check

(1) scripts/asan.sh change
- Bash is correct. `run_group` runs in `xargs ... bash -c` children: `set -uo pipefail` is not inherited (SHELLOPTS is not exported) and there is no `-e` anywhere, so neither the `cp ... &&` chain nor the empty-grep `pan=$(...)` can abort or change anything. `v` comes from `asan_verdict` before the new block and `return "$v"` is untouched: rc, kind and pass/fail of every group are unchanged. `kind` never depends on `summ`; only column 4 changes.
- Group name in the file name: `${n//[:\/ ]/_}` is the same expansion as `$f` (asan.sh:125), proven by existing names (`pkg_difftest`, `tests__x`); `::`, `/` and spaces become `_`. The UTC second stamp cannot collide inside one run (group names are unique).
- Count parse: `test result: ok. 6 passed; 0 failed; 0 ignored; ...` and `test result: FAILED. 4 passed; 1 failed; ...` both put passed in $4 and failed in $6; doc-test result lines have the same form; no result line gives "no result line" as before. `ignored` ($8) is dropped (item 1).
- /w/ci-logs: the same directory that already holds `$log` (asan.sh:67, written with `tee -a`), so it exists and is writable by the container user. Note: in a gate copy root /w is the copy root, not the worktree (analysis section 6 says "the /w mount is the worktree, so it survives"); the kept files sit next to asan-p4.log and must be copied out with it (item 2b).
- Consumers: `grep -rn asan-p4 scripts tools docker` finds no reader besides asan.sh; the only `test result` parsers are amd64-tests.sh:56 and miri.sh:62-65, each on its own log. Gate records compare group lists and verdicts by hand on columns 1-3 (A75/gate.md:10, B74/GATE.md:12-14); column 4 already differed per run ("finished in N s"), so no comparison relied on it. The new indented lines follow the existing `  allowed` / `  UNALLOWED` convention, so a group-list count on `^[^ ]` lines is unchanged.
- Defect: with ASAN_JOBS=4 the verdict line and the two new lines are three separate `tee -a` writes, so another group's verdict can land between them; `first panic:` does not name its group (item 2a).

(2) Failure branch on a real failing group (reasoned, not run)
- tests::peer_msgs_test rc 134 (V66): `cp` keeps the file; `panicked at` matches libtest's `thread '...' panicked at <file>:<line>:<col>:`, which gives the location only; the message is on the next line (item 2c).
- tests::quark_test rc 124 (timeout): no match, no `first panic` line. Correct.
- ASAN-ERROR groups: `==N==ERROR: AddressSanitizer` does not match `^error(\[|:)` (case, prefix); a later unrelated panic or nothing is printed. Acceptable, better with the ASan line (item 2c).
- pkg:* group of a package without a library (difftest itself, the group this unit is about) failing by timeout, ASan or leak: the doc step appended `error: no library targets found in package difftest` to `$f` (asan.sh:138-140), so `first panic:` prints that harmless line as the cause. Misleading in exactly the case HK-22b wants to capture (item 2c).

(3) Open-finding write-up
- Ruled-out parts are sound: A29 (no upstream/) and B72 (unexported `$tgt`) explanations are backed by kept output and by the ancestry check; candidate 2 is now properly tested (30/30 doc steps give only "no library targets found", correctly ignored).
- The starved-CPU repro does NOT show that tr_dht_020's window was exercised, and section 9 overstates it. The test is sleep-dominated: 25 calls x 96-120 ms wall-clock windows with a 1 ms sleep per pump = ~2.45 s, which is the whole "finished in" figure. The libtest times in the committed logs are 2.45-2.71 s at --cpus=0.25 and median ~2.58 s (2.45-3.81 s) at --cpus=0.1, i.e. the same as unloaded (2.58 s). A CFS quota only stalls the cgroup after it has spent its quota in the period; a process that needs well under 10 % of a core rarely gets throttled, and no throttle count (`/sys/fs/cgroup/cpu.stat` nr_throttled / throttled_usec) was recorded per run. The busy-loop calibration (12.1 s vs 1.16 s) proves the limit works for CPU-bound code, not that any ping window was stalled. "4x and 10x CPU starvation" and "stalls up to 90 ms ... and still no run missed it" are therefore not supported. V66 was run-queue contention (load 15-50, many CPU-bound ASan processes), a different regime. Evidence is sufficient to keep it an open finding, not to weaken candidate 1.
- Mechanism check (lib_dht.rs `run`): the loop is `while now < deadline { event_base_loop(NONBLOCK); sleep(1ms) }`; if the process is descheduled from before the first 5 ms tick until past the deadline, the loop exits without dispatching the timer, `pinged` is short, and lib_regress.rs:85-88 `assert!` panics = rc 101, no ASan/LSan text: exactly the V66 signature. A stall of ~90-110 ms at the right moment is enough; nothing in the repro forced one.
- Cheap step left: a deterministic stall injection (item 4), seconds of container time, no load processes.

(4) Log volume
- 320 tiny files (60+60 run logs with .rc, 30 doc logs with .rc, 15 psl logs), ~1.9k lines in total. Size is negligible; acceptable as is. The count is the only cost (ci-logs listings, `git status` noise). Not worth rewriting the branch (ci-logs content is never deleted, RULEBOOK-OPS "Disk"). For future series: one log per series, appended per run with a header, e.g. `for i in $(seq 1 60); do echo "=== run $i $(date -u +%T) load=$(cut -d' ' -f1 /proc/loadavg)"; (cd ... && timeout 300 "$exe") 2>&1; echo "=== run $i rc=$?"; done >ci-logs/hk22b-C84-repro-0.1.log`, then `grep -c '^=== run .* rc=0$'` gives the tally.

## FIX items

1. scripts/asan.sh:29: also sum ignored, as amd64-tests.sh:56 does. Replace the awk program with
   `'/^test result:/ {p += $4; fl += $6; ig += $8; k++} END {if (k) printf "%d passed; %d failed; %d ignored (%d result lines)", p, fl, ig, k}'`
   and update the "after" example in docs/audit/batches/C84/HK-22b-difftest-analysis.md:105-107 to match.

2. scripts/asan.sh:143-152: (a) emit the verdict and the extra lines in one write, so parallel groups cannot interleave; (b) fix the comment; (c) skip the doc step's harmless line and include the message line and the ASan header. Replace lines 143-152 with:
   ```
       vo=$(asan_verdict "$f" "$n" "$rc"); v=$?
       if [ "$v" -ne 0 ]; then
         # HK-22b: keep the failing group's per-process output (the fixed-name file under $out is truncated by every rerun)
         # next to $log (/w/ci-logs: the worktree, or the gate copy root; copy it out with the log), and name the first cause
         kept="/w/ci-logs/asan-fail-${n//[:\/ ]/_}-$(date -u +%Y%m%dT%H%M%SZ).txt"
         cp "$f" "$kept" 2>/dev/null && vo+=$'\n'"  kept $kept"
         pan=$(grep -v "no library targets found" "$f" | grep -m1 -A1 -E "panicked at|^error(\[|:)|ERROR: (Address|Leak)Sanitizer" | tr '\n' ' ' | cut -c1-240)
         [ -z "$pan" ] || vo+=$'\n'"  first panic: $pan"
       fi
       printf '%s\n' "$vo" | tee -a "$log"
       return "$v"
   ```
   Re-run the synthetic before/after check (hk22b-C84-asan-harness-before-after.log) with a file that also ends in the "no library targets found" doc line, and with an rc 124 file (expect no `first panic`).

3. docs/audit/batches/C84/HK-22b-difftest-analysis.md section 9 (lines 100-101) and line 76: correct the claims. Line 100: replace "so the process was throttled to 10 ms of CPU per 100 ms period (stalls up to 90 ms, the size of the 96 ms ping window), and still no run missed it" with "the limit caps CPU-bound code, but the test is sleep-dominated (libtest times 2.45-3.81 s, median ~2.58 s, equal to the unloaded 2.58 s; the 25 wall-clock windows alone sum to ~2.45 s) and no throttle count was recorded, so it is not shown that any ping window was stalled". Line 101: replace "not reproduced at 120 runs under 4x and 10x CPU starvation. It is not ruled out as impossible (a stall of the whole window with load at 140 was never tried), but no evidence supports it." with "not reproduced in 120 runs under a CPU quota that the sleep-dominated test mostly stays under; the quota does not model V66's run-queue contention, so this neither supports nor weakens candidate 1" (plus the result of item 4). Line 76: "the /w mount is the worktree" -> "/w/ci-logs, next to asan-p4.log (the worktree, or the gate copy root)".

4. Cheap decisive step for the mechanism (container only; SIGSTOP/SIGCONT are not crash signals, D-19004 satisfied): with the prebuilt lib_regress exe, run `tr_dht_020_bootstrap_port_parse_matches_libstdcxx --exact` while a side loop does `while kill -0 $pid; do sleep 0.0$((RANDOM%9+1)); kill -STOP $pid; sleep 0.12; kill -CONT $pid; done`, 10 runs, one combined log. Expect rc 101 with `bootstrap file ...: pinged [...]` at lib_regress.rs ~85: that shows a 120 ms descheduling produces exactly the V66 signature (mechanism demonstrated, natural trigger unobserved), and also demonstrates item 2's capture on real output if run through `asan.sh verdict` on the saved file. Record it in section 9; the lib_dht.rs fix of section 7 stays a COORD/OWNER decision (file held by C61/RW31B). If the COORD waives this, section 9 must say candidate 1 is untested rather than unsupported.
