# HK-30: why scripts/count-unsafe.sh does not scan crates/*/src/shim/**

Finding: DELIBERATE. No script change.

Sources
- RULEBOOK.md line 335 (section 7, since RULEBOOK 0.1, commit ed465586; script added in 4890a3ab): "`scripts/count-unsafe.sh` counts `unsafe` vs `SAFETY:` outside `shim/` and `*-sys`; a mismatch fails CI".
- scripts/count-unsafe.sh header and line 16 (`rel[3] == "shim"`): "excluding crates/*/src/shim/** and crates/tr-*-sys".
- D-610 (DECISIONS.md line 226): Z2 baseline "4274 -> 3830 `unsafe` (excl. shim; shim 96 -> 96 ...)": shim was tracked as a separate, hand-measured figure from the start.
- D-3300 (line 450): states the exclusion again ("count-unsafe.sh excludes (crates/*/src/shim/**)") when reconciling D-2801's shim deltas.
- docs/audit/PLAN.md line 100: target is "<= 950 incl. shim", line 99 "3926 incl. shim (3830 excl. shim, 96 shim)": the plan counts shim, the gate script does not.
- handover/coord-89.md lines 5 and 17, docs/audit/batches/B92/GATE.md line 9: B92 recorded it as a "known gap" for the fast_float oracle unsafe (C87 finding B).
- No D-line introduced the exclusion; it is the RULEBOOK 0.1 rule. The reason: shim/ is the sanctioned wrapper layer, exempt from the one-SAFETY-line-above gate. That reason still holds for the gate (shim files carry unsafe without a line-above note, see below). What is missing is only a reported shim figure, which PLAN.md's target needs and which has been measured by hand (D-610).

Figures on base 18dc8d67 (script output unchanged; this commit changes no script)
- Script total: unsafe=1804 SAFETY=1860, rc 0. Split (by path: files under a `/tests/` directory are tests, as the recorded 1235/569 is reproduced exactly): production 1235, tests 569. The script itself prints no split.
- shim/ (a copy of the script's logic with the shim condition inverted, scratch/shim-only.sh, not committed): unsafe=98 SAFETY=61, rc 1 (40 sites without a SAFETY line directly above, which is why shim is excluded from the gate). 23 files. Split by the same `/tests/` rule: production 98, tests 0. By file name (`*_libtests.rs`, fast_float_libtests 5 + fmt_libtests 12): tests 17, production 81.
- Note PLAN.md "incl. shim" figure on base is therefore 1804 + 98 = 1902.

Diff evidence: scripts/count-unsafe.sh is untouched; `git diff 18dc8d67 -- scripts/count-unsafe.sh` is empty, so the output is byte-identical (before and after both 1804/1860, rc 0).

Suggestion for the OWNER (not done): if the shim figure should be tracked by the gate, add one informational line, which changes no existing line, total or exit code.
