# Phase 2 Wave 1: brief additions (read after docs/phase1/briefs.md)

These add to `docs/phase1/briefs.md` (roles T, TT, B, R), which stay binding. Decisions: `DECISIONS.md` D-035..D-037.

- Scratch: `/private/tmp/claude-501/-Users-amartins-Desktop-1um-rusty-transmission/96768dc3-05a5-40b3-a7a5-4a509df7d704/scratchpad/<task id>/` (create it; never use another task's directory).
- Host line checker: `target/host/debug/line-check --upstream upstream <file.rs>` (D-024). Scaffold: `target/host/debug/line-check scaffold --upstream upstream <upstream files>`.
- Overload ordinals: `OVERLOADS.tsv` (RULEBOOK §2.2) is authoritative.
- Declarations whose definition is in another module (`file.h` → `file-posix.cc`; `transmission.h` → `session.cc`, `torrent.cc`, …): re-export at the declaration line, `pub use crate::<defining_module>::<name>;` (RULEBOOK R4.26; D-037). Find the defining file with `grep -n` in `upstream/libtransmission/*.cc`. Out-of-scope-only definition: `// [no-equivalent: declaration; definition out of scope (<file>)]`; never defined: `// [no-equivalent: declaration never defined upstream]`.
- Split files (RULEBOOK §1.4, D-036): write `crates/libtransmission/parts/<module>.<h|cc>.<NN>.rs.part`. Part 01 starts with the line `use crate::*;` and then the `//@ upstream:` line; later parts contain only their own `//|` lines and Rust. Verify a part by assembling, in your scratch directory, your part with the scaffold lines of the other range(s) (scaffold output, trimmed to the line range) in file order, and running the checker on that temporary file. Never write `src/<module>.rs` for a split file (the COORD reassembles).
- Git: other agents commit in the same tree concurrently. If `git commit` fails on `index.lock`, wait a few seconds and retry. `git add` only your own paths (and `DEVIATIONS.md`/`UPSTREAM_BUGS.md` if you appended to them).
- Do not run cargo unless your role is build-fix or your brief says so (one cargo build at a time on the 8 GB VM; build-fix owns the container).
- Final reply: at most 150 words (as in docs/phase1/briefs.md), plus one line `rulebook:` listing rulebook problems (`file:line — problem`), or `rulebook: none`.
