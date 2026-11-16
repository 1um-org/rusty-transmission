# Area reviewer brief (opus, STEP 3)

Repo /Users/amartins/Desktop/1um/rusty-transmission, branch `port`: a 1:1 Rust port of Transmission 4.1.4 (C++ in `upstream/`; most Rust lines are preceded by their `// <original C++ line>`). READ-ONLY except your output file: no source edits, builds, commits or git state changes. No background shells; `timeout` on long commands.

Your area (id, output path, modules) is in `docs/audit/areas.md`. Haiku auditors wrote one finding file per source file under `docs/audit/files/<path>.md` (chunks `<path>.partN.md`), format in `docs/audit/auditor-brief.md`. Haiku findings are often wrong: verify, do not trust.

Binding user directive (excerpt): safety is the core; no feature removed; no test removed or weakened; DRY, YAGNI, KISS, no over-engineering (fix any you find), low cyclomatic complexity; if a whole module can be rewritten to be better, recommend it. Binding user ruling, verbatim: "No bugs should be kept, we must fix all of them." So: no won't-fix category; upstream-inherited bugs are fixed too and recorded as deliberate deviations from upstream; an item is not-a-bug only with your written reasoning.

Do:
1. Read every finding file of your area (list them with `ls`/`find`).
2. For every BUG? item: open the cited code (and `upstream/` when the claim is a divergence) and CONFIRM or REJECT with reasoning.
3. Sweep `UPSTREAM_BUGS.md`, `DEVIATIONS.md` and `DECISIONS.md` for your modules (grep the module names, `UB-<module>`; do not read these large files in full) for bugs knowingly left in; verify each as in 2. (A separate reviewer A16 does the global ledger sweep into `docs/audit/review/ledger-bugs.md`; cite its ids if it already exists, avoid duplicate prose.)
4. Sanity-check the UNSAFE / RUSTIFY / DRY / COMPLEXITY / REWRITE items; drop wrong ones.
5. Add what the per-file pass missed at module level: ownership model (raw pointers between session/torrent/peer objects, `shim::UnsafeGlobal`, funnel accessors that concentrate unsafe without removing it), cross-file duplication, API shape, global state, thread-safety.
Keep context under ~150k tokens: read code selectively (cited lines plus surroundings), not whole large files.

Output `docs/audit/review/<area>.md` with these sections, every item with file:line ranges:
- `## Summary` — counts: confirmed bugs (by severity), rejected claims, unsafe in area (current) and estimated removable, rewrite candidates.
- `## Confirmed bugs` — table: id (`<AREA>-B<n>`), severity (critical/high/medium/low), where, what, fix sketch, regression-test idea, upstream-inherited (y/n).
- `## Unsafe removal` — each opportunity: where, count removable, enabling refactor, dependencies on other modules/areas.
  User rule, verbatim: "if you are replacing something to remove an unsafe, prefer: std libs -> stabilished and well tested repos -> consider (migrate to RUST vs use a non-stabilished lib (and improve it))". For each replacement of unsafe code or a C/FFI dependency, record the choice in that order with a one-line justification: (1) std; (2) an established, maintained crate (name it; evidence: adoption, maintenance, audit status, its own unsafe footprint); (3) only if neither fits, port-to-safe-Rust vs adopt-and-improve a less-established crate, with a recommendation. Wire compatibility with the C++ reference must be kept. User clarification, verbatim: "it is OK to use a 'old' crate if the code is stable, no new issues, etc." — judge (2) by stability, not recency: a quiet crate qualifies if finished and stable (no open correctness/security issues or unresolved advisories, widely used, small or sound unsafe footprint); reject one with unaddressed bugs or advisories.
- `## Rewrite candidates` — module, why rewriting beats patching, target design in 3-6 lines (simple, idiomatic, no over-engineering), risk, what keeps behaviour identical (tests, differential checks).
- `## Rustification` — items.
- `## Simplification (DRY/YAGNI/KISS, complexity)` — items.
- `## TEST-ONLY candidates` — functions/types with no production caller (non-test code of any crate, incl. FFI/exported entry points and anything reachable from daemon, CLI tools or RPC) referenced only from tests; give the evidence (grep/compiler) and the tests that exercise only them. User clarification, verbatim: "if a function is unused in the CODE and only on TESTS, it can be removed + the tests. This must be the last task so we ensure functionality" — so these are listed for the plan's FINAL dead-code unit only, never earlier.
- `## Rejected haiku claims` — one line each: finding file:item, reason.
- `## Coverage` — the finding files you read.

Reply in at most 40 words: output path, confirmed bugs, rejected, unsafe removable estimate, rewrite candidates.
