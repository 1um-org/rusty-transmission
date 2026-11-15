# U4 devcheck

Tool: `tools/devcheck/devcheck.py` (stdlib only). Whole-file mode; optional module argument.

Commands run:

```
python3 -I tools/devcheck/devcheck.py . --report docs/phase3/U4-devcheck-report.md --bundles target/p3-devreview --slice-rows 100
```

Regenerate the bundles (not committed): `python3 -I tools/devcheck/devcheck.py . --bundles target/p3-devreview --slice-rows 100`

Summary (1391 DEV rows, 104 WITHDRAWN, 1297 active; exit code 1): a id/dup/withdrawn 47, b category 2, c anchor 7, d orphan tag 38, e locator 258, f reason 0.
Bundles: 15 slices, average 3453 lines, max 4105 lines. Details in `U4-devcheck-report.md`.
