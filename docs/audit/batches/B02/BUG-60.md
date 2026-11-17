# B02 BUG-60: difftest Python comparers (HK12-B31, B32, B33, B34)

Decision: D-1414 (DECISIONS.md, appended on this branch).

## Changes (file:line, in B02-BUG-60 worktree)
- tools/difftest/compare.py:48-66 (B34): loop over `sorted(set(a)|set(b)|set(os.listdir(cdir/mode)))`, missing side = MISSING; inputs= counts that union.
- tools/difftest/compare.py:62-65 (B31): ERRMSG/ERRCODE via `.get(k, ['<absent>'])`; also the example printer (78-83) uses empty dicts for a missing side.
- tools/difftest/compare_peer.py:84-117 (B34): same union loop; missing side handled with `ra or {}`.
- tools/difftest/compare_lib.py:35-42 (B32): fmt-nan only if `re.sub(r"-?nan","NaN",c)==r`; clients-equal_range only if both sides start with `name=`.
- tools/difftest/compare_lib.py:58-66 (B33): missing or empty `cases/<mode>.cases` adds an error; the log gets `ERROR:` lines and the script exits 1.
- Not merged: compare.py and compare_peer.py differ in record format (STATUS/ERRMSG vs TAG lines); merging is not trivial.

- Review fixes (same commit, amended): compare_lib.py classify (clients-equal_range) now requires each record to be exactly one `name=` field and the records to be equal with the name value normalised (fixtures: name-only -> class; name plus another field -> UNCLASSIFIED); compare.py and compare_peer.py skip dot-file names (case_names) and log `ERROR: case dir missing` with exit 1 for a missing mode dir. Evidence: ci-logs/gr-B02-BUG-60-after.log (appended section 'review fixes'): counts unchanged, UNCLASSIFIED 0, json 3 classes, metainfo 15, peer 0 differ.

## Evidence (ci-logs/)
- ci-logs/gr-B02-BUG-60-before.log and -after.log: the three comparers on the committed outputs (target/difftest-lib, target/difftest/out, target/difftest-peer/out) are byte-identical in stdout and in the written logs; `unclassified driver differences: 0`; json 3 classes / metainfo 15 classes (compare.py), peer all 0 differ.
- Same logs, fixtures: original compare.py on a record `{STATUS ERR, ERRMSG x}` vs `{STATUS ERR}` raises `KeyError: 'ERRMSG'`; new one prints 3 classes (ERRMSG, ERRCODE, MISSING-cpp). Removing pct.cases: original exits 0 with `pct 0 cases`; new prints `ERROR: cases/pct.cases missing or empty`, exit 1.
- py_compile of the three files: OK.
- devcheck: `python3 tools/devcheck/devcheck.py .` in the worktree gives findings 0 (run with the worktree's `upstream` linked to the main upstream checkout, because the worktree's upstream submodule is empty and e-locator then reports 1495 findings; that is a worktree setup effect, not this unit).

## Batch gates (exact commands, run by COORD for the batch; worker ran the comparers only, on the committed outputs)
- GL: `python3 -I tools/difftest/compare_lib.py target/difftest-lib ci-logs/difftest-lib-p4.log` (exit 1 if a cases file is missing)
- GP: `python3 -I tools/difftest/compare.py target/difftest/corpus target/difftest/out ci-logs/difftest-parsers-p4.log`
- GPe: `python3 -I tools/difftest/compare_peer.py target/difftest-peer/corpus target/difftest-peer/out ci-logs/difftest-peer-p4.log`
- G0: the batch baseline (COORD).
- Expected: UNCLASSIFIED 0; class counts as in gr-B02-BUG-60-before.log. Those GL/GP/GPe commands write the committed ci-logs/difftest-*-p4.log files, so the COORD must run them only through the batch gate (not from this unit).
