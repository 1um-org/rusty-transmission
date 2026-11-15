# Phase 3 U5: DEVIATIONS end-to-end review, common brief (D-155)

You are a reviewer. You did not write these entries. You do not edit any repo file except your own report.

Read first: OPERATING_RULES.md (Honesty, Communication); DEVIATIONS.md lines 1-20 (entry format); RULEBOOK.md §8 (what is and is not a deviation; rule-mandated mappings are not deviations) and skim RULEBOOK §0-§1 headings so you can cite a rule. Your slice is `target/p3-devreview/slice-NN.md` (NN given in your task). Each block in it has: the DEV line; the Rust code around its `// [deviation: <id>]` anchor (with line numbers); the upstream C++ around the locator (with line numbers). Open the real files (`crates/...`, `upstream/...`) only when the block is not enough to judge.

For EVERY row of your slice decide OK or one or more findings of these types:
- REASON: the reason sentence does not describe what the Rust code at the anchor does differently from upstream.
- CATEGORY: category is not the right one of {compile, test, replaced-library, platform} (give the right one). `test` = change in test code; `replaced-library` = a C/C++ library or std facility replaced by a Rust one; `platform` = OS/platform branch; `compile` = needed to compile in Rust (types, borrowing, language gaps).
- LOCATOR: the locator is numeric but points at the wrong upstream construct (give the right `<file>:<line>` if you can see it). Do not report non-numeric or missing-file locators; they are already listed in `docs/phase3/U4-devcheck-report.md`.
- NOT-DEV: the code is a direct translation or a rule-mandated mapping (cite the RULEBOOK rule); candidate for WITHDRAWN.
- BEHAVIOUR: the Rust code behaves differently from upstream in a way the reason does not justify (possible translation bug). Be concrete: input, upstream result, Rust result.
- ANCHOR: the anchor is not directly above the changed code, or covers code that does something else.

Be strict and concrete; do not report style. Do not skip rows: the row count you report must equal the slice's row count.

Output: write `docs/phase3/devreview/R-NN.md` (the COORD explicitly asks for this file: it is the input of the U6 fix worker, not a summary report):
```
# R-NN (slice-NN)
rows reviewed: <n> (slice header says <n>)
findings: <k>
| id | type | detail (one sentence) | suggested fix |
|---|---|---|---|
```
(one table row per finding; no rows for OK entries). Do not commit (the COORD commits). If your harness refuses to write the file, put exactly that content in your final reply instead.

Reply (unless you had to put the report in the reply): at most 50 words: rows reviewed, findings per type, report path. No background shells.
