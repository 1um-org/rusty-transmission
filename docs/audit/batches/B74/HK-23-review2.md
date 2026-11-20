# HK-23 review 2 (R-23b, COORD 74 track B)

Follow-up commit fcf185df (B74-D): scripts/difftest-peer.sh, tools/difftest/run_driver.py, the fixer note "Follow-up 1", and the logs ci-logs/difftest-*-B74-D2-*.log. Read-only review; nothing built or run.

## Verdict: ACCEPT (findings 1-2 are medium follow-ups for a later HK unit; 3-5 are low)

### Review-1 findings: all closed
- M1 teardown: run_driver.py:72-75 records a `teardown` event when `why` is set, no record was blamed and every record is complete. The advance at :76-84 is unchanged (done == len(chunk), so i += len(chunk)). The forced log shows `msgs: 479 inputs, 0 crash/hang, 5 teardown crash/hang after the last record`.
- M2: the caveat is corrected in the header, the .txt and the note. Session batches are saved in order as `.batch/NN_<input>` (%02d with batch <= 100 sorts correctly). `--replay` takes several files and runs them in one process (one session). It takes the mode from the first file and skips `.batch`.
- M3: durable copies go to ci-logs/difftest-peer-crashes/<mode>/, and the printed replay command points at those copies.
- Lows 4-8: count/session_count/kind/batch_inputs are in the .txt. The stale dir is cleared. Values reach `sh -c` as positional args. The mode is checked (exit 2). Each save is in try/except, and the whole step ends with `|| echo` (safe under `set -e`).

### No-crash invariance (checked)
- When no crash happens, `why` is None. The teardown branch needs `why is not None`, and an event only comes from an incomplete record, which already wrote `STATUS CRASH` before this change. So the .out bytes, `crashes`, the advance and the stdout line are byte-identical. `extra` is empty when teardown == 0, and no `.crashes` file is written.
- The teardown path writes no record, so compare_peer input, cpp_crash, rust_crash and every summary column are unchanged even when teardown happens.
- I diffed the summary rows of difftest-peer-B74-D2-4.log against difftest-peer-B72.log myself: identical. The log has `C++ crashes saved: 0 (save failures: 0)` and no teardown counter.
- Clear-at-start: `rm -rf target/difftest-peer-crashes` (difftest-peer.sh:84) is relative, but lib.sh:5 does `cd "$root"`. It runs only when only_debug=0 and deletes only this script's own directory. The durable ci-logs copy is not touched.

## Findings

1. **Medium, run_driver.py:89-90 + difftest-peer.sh:156-157 (the gate does not flag teardown).** A teardown crash/hang appears only on the run_driver stdout line. It is absent from ci-logs/difftest-peer-p4.log, the summary that gate reviewers diff against the baseline, and the script still exits 0. cpp_crash is also not an exit-code failure, but it *is* in the p4.log table, so a teardown is less visible than a cpp_crash, not equally visible. The same counter also runs for the Rust drivers (`.rs.out.crashes`, `.rsdbg.out.crashes`), and nothing reads those sidecars. A Rust crash or hang in session close, a real port bug, therefore never reaches the table either. Fix: have compare_peer.py (or the script after compare) read `<mode>.{cpp,rs,rsdbg}.out.crashes`. Append one line per mode with a non-zero count, for example `TEARDOWN mode=msgs cpp=5 rust=0`, to p4.log; nothing is written when the counts are zero, so clean-run summaries stay byte-identical. Also print `GATE FLAG: teardown crash` on stdout. I recommend failing (exit 1) on a Rust teardown and only flagging a C++ one, which matches how cpp_crash is treated.

2. **Medium-low, run_driver.py:72-84 (one silent path remains).** If `why` is set, no record is incomplete and 0 < done < len(chunk), the process died or hung between record k's END and record k+1's header. The code advances by `done` and re-runs the rest in a fresh process. No record, no counter and no sidecar entry is written, so the crash is lost. That is especially bad in msgs/handshake, where a libtransmission thread can die at any moment and the fresh session may then pass. The window is small (driver_peer.cc:535-538), but this is exactly the "hide a crash" case. Fix: drop the `done == len(chunk)` condition from the teardown test and record `between` when done < len(chunk) (culprit chunk[done-1], prefix chunk[:done]), with the same counter and save. Note that the retry still makes progress, because i += done.

3. **Low, run_driver.py:85-88.** The `.crashes` sidecar is written only when there are events and is never removed. With `--debug-only` (out/ not wiped, difftest-peer.sh:83), a stale `.rsdbg.out.crashes` from an earlier run survives and would look current once finding 1 makes it read. Fix: `os.remove(out + '.crashes')` (ignore FileNotFoundError) at the start of main.

4. **Low, difftest-peer.sh:131-138.** ci-logs/difftest-peer-crashes is never cleared. That is intended, but a re-saved culprit whose batch got shorter (other seed or count) keeps stale `NN_*` files in its `.batch/`. `--replay .../X.batch/*` then feeds extra inputs, while the printed command, which lists the files explicitly, stays correct. Fix: `shutil.rmtree` the durable `<culprit>.batch` before copying (and the target one, which is already fresh), or save under a `<seed>-<count>-<scount>/` subdirectory.

5. **Low, run_driver.py:69-70.** When the header name is not found in chunk, the fallback blames chunk[-1] with the whole chunk as prefix. That cannot happen with the real driver (it prints the basename of argv), but the result would be a wrong culprit with no warning. Fix: write `?` as culprit, or print a stderr warning. In the same block, `base` is rebuilt for every blamed record; this is cosmetic.

Shell/python quality is otherwise fine. `--replay` stops consuming at the next `--opt`. Its arrays are used only when non-empty (safe with `set -u` on bash 3.2). Comma and tab splitting is safe for the generated corpus names.
