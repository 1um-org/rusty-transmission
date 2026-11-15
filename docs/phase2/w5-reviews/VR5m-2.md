# VR5m-2: verification of RF5m-2 (1edf999) against D-145

Verdict: **sign-off**

Scope: commit 1edf999, checked against D-145 (DECISIONS.md:174), upstream/utils/edit.cc and upstream/utils/create.cc. No builds run.

## Checks

1. **Nullable call form and SAFETY note.** PASS. `crates/utils/src/edit.rs:216` declares `let mut announce_list: *mut tr_variant = std::ptr::null_mut();` and `:235` fills it only when the `announce-list` key exists. `:327-329` calls `tr_variantListChild(announce_list.as_mut(), 0)`, so a null pointer becomes `None`. The SAFETY note (`:328`) states the null case and the non-null case, including the erase path. The `[upstream-bug: UB-edit-300]` anchor (`:327`) sits above the note and covers both paths. Upstream refs are correct: `edit.cc:104` (uninitialised declaration) and `edit.cc:159` (read).
2. **UB-edit-300 and UB-edit-301 text.** PASS. UPSTREAM_BUGS.md UB-edit-300 names the uninitialised-pointer path (edit.cc:104/159) and the erase path. UB-edit-301 is correct against edit.cc:384 (`|=` removeURL), :389 (`=` addURL), :394 (`|=` replaceURL), :399 (`=` setSource). `-d` is lost with `-a` or `-s`. `-r` is lost only with `-s`, because `-a` runs before `replaceURL`.
3. **DEV create.026.** PASS. DEVIATIONS.md changes only the locator, `utils/create.cc:271` to `:270`. `upstream/utils/create.cc:270` is the `wait_for` line. The id and text are unchanged.
4. **No `//|` or `//@` line changed, no row deleted, no id changed.** PASS. The edit.rs diff touches only the SAFETY line and the call line (`edit.rs:327-329` context shows `//|` lines untouched). The DEVIATIONS.md diff is one `-`/`+` pair. The UPSTREAM_BUGS.md diff changes only the body fields (`rust`, `what`, `why-bug`, `translated-as`) of UB-edit-300 and `what` of UB-edit-301. The ids, `upstream`, `kind` and `status` lines are unchanged.
5. **CI log and repro log.** PASS. `ci-logs/ci-run-p2w5-RF5m-2.log` ends with `CI PASSED`. Summing all 52 `test result` lines gives 741 passed, 0 failed, 14 ignored. `ci-logs/ub-edit-300-repro-p2w5-RF5m-2.log` shows `Removed ... from 'announce'`, `Changed 1 files`, `edit rc=0`, and no panic.

## Findings

None blocking.

Minor, non-blocking: the SAFETY note at edit.rs:328 covers the erase path only as "unless the `-d` removal above erased it". This is the same use-after-erase that UB-edit-300 records, so the wording is accurate.
