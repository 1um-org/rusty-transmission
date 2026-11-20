# HK-23: save the input of a C++ reference crash (GPe)

Changed file: `scripts/difftest-peer.sh` only. Not needed: `difftest-peer.rs`, `session_modes.rs`.
The crash/hang detection lives in `tools/difftest/run_driver.py` (not changed, not an allowed file): it writes `STATUS CRASH <why>` for the record. The script reads those records.

## Where inputs come from
`tools/difftest/gen_corpus_peer.py --seed S --count N --session-count M` writes one file per case to `target/difftest-peer/corpus/<mode>/<NNNNN_...>.bin` (default seed 20261115, deterministic: same arguments give the same bytes). Both drivers are run on those files in batches (`run_driver.py --batch`; msgs/handshake 100 per process, others 500).

## What is saved
After the C++ run, for every `STATUS CRASH` record in `target/difftest-peer/out/<mode>.cpp.out`, the script copies the corpus file to `target/difftest-peer-crashes/<mode>/<name>` (outside the corpus, which is wiped on every run) plus `<name>.txt` (mode, case, seed, cpp_status such as `signal=11`/`exit=N`/`timeout=Ns`, corpus path, replay command), and prints `C++ CRASH SAVED: <path> (<status>, seed S); replay: ...` and `C++ crashes saved: N` in the log.
Caveat (corrected in Follow-up 1): the original text here claimed a crashed batch loses buffered stdout and every unfinished record is blamed. That is wrong for the real driver, which flushes after `== name` and after `END`: only the record with a header and no END is blamed.

## Replay
`scripts/difftest-peer.sh --replay <saved-file> [--no-build]` (mode from the file's directory, or `--modes <mode>`; file must be under the repo root): runs the C++ reference and the Rust driver (release) on that one file, prints each one's records and `exit status: N` (139 = SEGV).
Needs `target/difftest-peer/cpp-driver-peer` and `target/linux-u9b/release/difftest-peer` (a previous run, or without `--no-build`).

## Evidence
- Forced crash (temporary wrapper `target/difftest-peer/cpp-driver-peer`: kill -SEGV on any input `*/00007_*`, in ignored target/, restored afterwards; nothing in git): `ci-logs/difftest-forced-crash-B74-D-2.log`: compact and msgs crashes counted (8 each, as before), 16 inputs saved, paths printed. `ci-logs/difftest-replay-B74-D-3.log`: replay of msgs/00007_s7_f24.bin gives C++ exit status 139, Rust exit 0; replay of an innocent batch member (00006_s6_f0) gives exit 0 for both.
- Small run no crash: `ci-logs/difftest-peer-small-B74-D-1.log` (`C++ crashes saved: 0`).
- Full run, release: `ci-logs/difftest-peer-B74-D-4.log`: per-mode summary rows identical to `ci-logs/difftest-peer-B72.log` (diff empty), cpp_crash 0 in all modes, `C++ crashes saved: 0`. Load (1-min) before/after: see uptime lines at the top and end of that log (about 9 and 9 at the end).

## Test-change table (D-697)
No existing test line changed.

## Follow-up 1 (HK-23b, review R-23 findings)
Files: `scripts/difftest-peer.sh`, `tools/difftest/run_driver.py` (only the crash handling), this note.

| Finding | Change | Evidence |
|---|---|---|
| M1 crash/hang after the last END was unrecorded | run_driver.py detects "process failed, every record complete, none blamed" as a teardown event. It is NOT written as a record (the compared output and every compare_peer column stay as they are, so no summary row can change); it is counted in its own visible counter on the summary line (`, N teardown crash/hang after the last record`, printed only when N > 0, so a clean run prints the old line byte for byte) and written to the sidecar `<out>.crashes` (kind, why, culprit, batch inputs). cpp_crash is deliberately not used: teardown does not lose a record, and the comparison of the records is still valid. The script saves the whole batch. | forced teardown (wrapper SEGV after the last END of every msgs batch): `ci-logs/difftest-forced-crash-B74-D2-2.log`: `msgs: 479 inputs, 0 crash/hang, 5 teardown crash/hang after the last record`, 5 saved with 100 batch inputs each (the last batch 79) |
| M1 (mid-batch still works) | same sidecar for kind crash/early | same log: handshake wrapper SEGV on 00007 after its header: `1 crash/hang`, saved with batch 00000..00007 in order |
| M2 wrong caveat; session state | caveat corrected (note, script header, .txt). msgs/handshake: batch inputs up to and including the culprit are saved in order as `<name>.batch/NN_<input>`; `--replay` takes several files and runs them in order through one process (one session) of both drivers; mode from the first file's directory (`.batch` is skipped) or `--modes` | `ci-logs/difftest-replay-B74-D2-3.log`: wrapper trigger present in the batch: C++ exit 139, Rust 0; prefix without the trigger: exit 0; culprit alone: 139 (the wrapper triggers on the name only: it shows the plumbing, a real state-dependent crash was not available); real driver, 8 files: one run, records in order, exit 0 |
| M3 saved inputs lost with target/ | every saved input, batch and .txt is copied to `ci-logs/difftest-peer-crashes/<mode>/`; path printed on the SAVED line and the summary line (the printed replay command uses the durable copy). Not cleared by the script (a clean run leaves it alone); each .txt names seed/count so stale files are recognisable | forced log above |
| Low: count/session-count | `count=`, `session_count=`, `kind=`, `batch_inputs=` in the .txt | .txt in forced log run |
| Low: stale crash dir | `rm -rf target/difftest-peer-crashes` (explicit path, the script's own) before the C++ run | |
| Low: quoting | replay passes values as positional args to `sh -c` | replay log |
| Low: mode check | replay mode must be one of the eight modes, else exit 2 | replay log: `unknown replay mode '.'`, rc=2 |
| Low: failed save aborts gate | each save is in try/except (`C++ CRASH SAVE FAILED: ...`, counted in the summary line) and the whole step ends with `|| echo` | not provoked (code path only) |

Full release run, no crash: `ci-logs/difftest-peer-B74-D2-4.log` (script rc 0): per-mode summary table identical to `ci-logs/difftest-peer-B72.log` (diff empty), `C++ crashes saved: 0 (save failures: 0)`, no teardown counters. Load (1-min) at start 113.8 (another job; 36.9 at the end). The small run `ci-logs/difftest-peer-small-B74-D2-1.log` is the same code with `--count 40`.
The temporary wrappers were in ignored target/ only and are gone; nothing of them is committed. Test-change table: no existing test changed.

## Follow-up 2 (HK-23c, review R-23b findings)
Files: `scripts/difftest-peer.sh`, `tools/difftest/run_driver.py`, this note.

| Finding | Change | Evidence |
|---|---|---|
| 1 teardown not in the gate | after compare, the script reads `<mode>.{cpp,rs,rsdbg}.out.crashes` and appends one `TEARDOWN <impl> <mode> N` line per non-zero count to `ci-logs/difftest-peer-p4.log` (and stdout). A Rust (release or debug) teardown prints `GATE FAIL: ...` and the script exits 1. A C++ one prints `GATE FLAG: ...`, inputs are saved, exit code unchanged (same semantics as cpp_crash). Nothing is written with zero counts. | `ci-logs/difftest-forced-crash-B74-D3-1.log` (reader runs on forced sidecars): C++ only rc=0 + FLAG; Rust rc=1 + FAIL; no crash rc=0, 0 bytes appended |
| 2 crash between END and next header silently retried | new event kind `between` (culprit = the next input, prefix = batch up to and including it), counted on the summary line (`, N crash/hang between two records`, only when > 0), written to the sidecar, saved by the script, reported as `BETWEEN <impl> <mode> N` and gated like teardown. The retry (resume at the next input in a fresh process) is kept. | same log: fake driver SEGV after END of 00002: `1 crash/hang between two records`, sidecar `between ... 00003.bin`, 6 records |
| 3 stale sidecar | run_driver.py removes its own `<out>.crashes` at start | same log: sidecar gone after a clean rerun |
| 4 stale `NN_` files | the script rmtree's the `<culprit>.batch` dirs (target and durable copy) before writing them | code path |
| 5 silent culprit fallback | prints `WARNING: ... record header not found in the batch, blaming its last input` to stderr | code path |

Forced teardown (fake driver SEGV after the last END) gives `2 teardown crash/hang after the last record`, saved batches in the same log. Forced cases used fake drivers and extracted reader code in scratch only (not committed); the real drivers were not wrapped.
Full release run, no crash: `ci-logs/difftest-peer-B74-D3-4.log` (script rc 0, `.rc`), p4 copy `ci-logs/difftest-peer-B74-D3-4-p4.log`: diff against `ci-logs/difftest-peer-B72.log` is only that file's `# B72g` header line (per-mode summary identical). Load (1-min) at start 12.1, end see the log. Test-change table: no existing test changed.
