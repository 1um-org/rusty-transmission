# HK-23 review 3 (R-23c, COORD 74 track B)

Commit reviewed: 0069db64 (B74-D). I read the whole unit diff b6458e0c..0069db64 -- scripts tools, the fixer note "Follow-up 2", and the logs ci-logs/difftest-forced-crash-B74-D3-1.log and difftest-peer-B74-D3-4{,-p4}.log. I built nothing, ran no docker and committed nothing.

## Verdict: ACCEPT (finding 1 is low-medium, 2-3 are low; none blocks)

## Review-2 findings: all closed
- 1 teardown not gated: the reader at difftest-peer.sh:162-196 appends `TEARDOWN|BETWEEN <impl> <mode> N` to p4.log. A Rust or rust-debug event exits 1; a C++ event is flagged with rc 0. Verified end to end (below).
- 2 crash between records: run_driver.py:86-90 adds a `between` event. With why set, the three conditions blamed>0 / done==0 (early) / 0<done<len / done==len (teardown) now cover every case, so a non-zero exit or timeout always produces an event.
- 3 stale sidecar: run_driver.py:33-36. Verified: a `--debug-only` rerun after a forced rsdbg teardown leaves no `.rsdbg.out.crashes` and exits 0.
- 4 stale NN_ files: :125 and :133. Verified: a planted `99_stale.bin` in the durable `.batch` is gone after the resave (100 files).
- 5 culprit fallback: run_driver.py:80. Verified that the WARNING is printed.

## Can a Rust crash go unflagged?
- Mid-record or early: a STATUS CRASH record, which shows in the `rust_crash` column of the table. The exit code stays 0, as before HK-23 (finding 3).
- Between records, or teardown (release or debug): a line in p4.log, `GATE FAIL`, exit 1.
- Remaining silent path (pre-existing, not a crash): the driver exits 0 with fewer records than inputs. run_driver then retries the rest, and no input is lost from the comparison.

## No-crash invariance
- `exit $tdrc` is 0 and nothing is appended to the log. The run_driver stdout line is unchanged when between == 0.
- The summary of difftest-peer-B74-D3-4-p4.log, with `#` lines removed, is identical to ci-logs/difftest-peer-B72.log. I checked this myself.
- In my fake-driver runs, the stdout of two clean runs was identical, and no `.crashes` files were written.

## Evidence: the fixer's was not sufficient, so I ran the real script end to end
Setup, all in scratchpad/R23c:
- the real difftest-peer.sh, lib.sh, run_driver.py, compare_peer.py and gen_corpus*.py;
- a fake `docker` and a fake `scripts/dev.sh` that rewrite `/w/` to the scratch root and exec locally;
- a fake driver (`fakedrv.py`) that SEGVs on `FAKE_TRIG`, separately per impl (cpp / release / debug);
- `--no-build --count 4 --session-count 150 --seed 1` (603 msgs inputs).

| case | result |
|---|---|
| none | rc 0, no GATE/TEARDOWN lines, no sidecars |
| A: C++ teardown | saved with kind=teardown, 100-file `.batch` (stale file removed), `TEARDOWN cpp msgs 1` in p4.log, GATE FLAG, rc 0 |
| B: Rust between | `BETWEEN rust msgs 1`, GATE FAIL, rc 1 |
| C: Rust teardown | `TEARDOWN rust msgs 1`, GATE FAIL, rc 1 |
| D: Rust mid-record | rust_crash=1 in the table, rc 0 (finding 3) |
| E: rust-debug teardown (`--debug`) | `TEARDOWN rust-debug msgs 1`, GATE FAIL, rc 1 |
| F: C++ wrong header name | WARNING printed and the culprit saved; compare_peer then raises FileNotFoundError on the non-corpus name, so rc 1 (artificial case, fails safe) |
| G: C++ between, then the retry dies early on the same input | finding 1 |
| H then none2: rsdbg teardown, then `--debug-only` clean | stale sidecar removed, rc 0 |

## Findings

1. **Low-medium, scripts/difftest-peer.sh:133 (and :120/:135): a second event on the same culprit wipes the first event's durable batch.**
   - When does it happen: a C++ `between` event blames input X. The retry starts at X in a fresh process, and if X dies there before its header, the result is an `early` event, also with culprit X (case G).
   - What goes wrong: the second save runs `rmtree(ddst/X.batch)` unconditionally, even though its own batch has length 1. So the durable 51-input session batch is deleted. The replay command printed for the first event now points at missing files. Both .txt files (target and durable) are overwritten with kind=early, so the session context is lost from ci-logs.
   - Fix: save each event under its own name (for example `<culprit>.<kind>`, or a per-event index), or rmtree each culprit's `.batch` only on its first save in a run, and append to the .txt instead of overwriting it.

2. **Low, scripts/difftest-peer.sh:135: the .txt `note=` explains only crash and teardown.** It does not say what kind=between means (culprit = the next input, a guess; the batch up to and including it) or what kind=early means. Fix: add one clause for each.

3. **Low, pre-existing, outside HK-23: a Rust mid-record or early crash does not change the exit code** (case D). It is visible only in the `rust_crash` column, while a Rust teardown or between event now exits 1. This inconsistency means a gate that keys on rc can miss the more common kind of Rust crash. Fix (follow-up HK unit): in the reader at :172-185, also count `crash`/`early` lines in the `rs`/`rsdbg` sidecars, or make compare_peer.py exit 1 when rs_crash > 0. The B72 baseline has rust_crash 0 in every mode, so clean runs keep rc 0.

Note: the TEARDOWN/BETWEEN lines are appended at the end of p4.log, after the per-class details, not next to the table. They are still greppable, so no change is needed.
