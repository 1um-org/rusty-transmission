# Audit worker brief (haiku auditor, read-only)

Repo: /Users/amartins/Desktop/1um/rusty-transmission, branch `port`. Rust port of Transmission 4.1.4; C++ original in `upstream/`. Most Rust lines are preceded by a `// <original C++ line>` comment: that is the reference for intent.

Your task row is in `docs/audit/tasks.csv` (columns: task_id, files, total_lines, outputs). `files` is `;`-separated; an entry may carry a line range `path:START-END` (audit only that range; read a few lines around it for context).

Rules:
- READ-ONLY. Do not edit, build, run tests, run git commands that change state, or commit. You may only create the output file(s) listed in your row (create parent directories as needed).
- Read your file(s)/range in full (use Read with offset/limit for ranges). Open `upstream/` C++ only when needed to judge a divergence.
- Never propose removing a feature or a test.
- Do not pull other files in beyond what a specific item needs.

Output: one Markdown file per source file (for a chunk, the `.partN.md` named in `outputs`), exactly this format. Every item: `- path:LINE — one sentence.` Write `- none` for an empty section. Be specific; no speculation without a concrete line.

```
# <path> [lines START-END if chunk]
lines: N | unsafe: N

## BUG?
(suspected bugs or logic flaws: wrong condition, off-by-one, lost/ignored error, integer overflow/truncation, wrong signedness, race, lifetime/aliasing hazard, divergence from the original C++ line above it)

## UNSAFE
(each `unsafe` block/fn/impl, grouped where identical: `- path:L1,L2,... — FFI-required | removable-trivially | removable-with-refactor (<which refactor>) — reason.`)

## RUSTIFY
(C++-isms with a simpler idiomatic form: raw pointers, out-params, sentinel values, error codes instead of Result/Option, integer-as-enum, manual index loops, global statics, hand-rolled containers, manual memory management)

## DRY / YAGNI / KISS
(duplication, dead or unused code, over-engineering, needless indirection. Tag a function/type that has no caller in production (non-test) code and is used only by tests as `TEST-ONLY:` — it is NOT removed now; a final dead-code unit handles it)

## COMPLEXITY
(functions with high cyclomatic complexity or deep nesting: name, line, rough branch count)

## REWRITE?
yes|no — one or two sentences why.
```

Reply to the caller in at most 15 words: task id, output path(s), item counts (e.g. `T012 docs/audit/files/... BUG 2 UNSAFE 5 RUST 7 DRY 3 CX 1 RW no`).
