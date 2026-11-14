# RF3b-2 applied: review-fix for blocklist.rs, session_thread.rs, open_files.rs

Scope: `blocklist.rs` (R02), `session_thread.rs` (R05, session_thread part), `open_files.rs` (R13, open_files part), plus BFB open items and rulebook 1.4 output-changing items 2, 4, 12, 13, 17, 26, 34, 38 where they apply.

## R02 (blocklist.rs)
- R-1, R-2, R-3, R-5 (Rust placed before its own `//|` line / after the wrong block) → applied: find statements now sit right after their `//|` line, the `if pos == MAX { return None }` after the block. Parameters changed to `mut line` (no glue line).
- R-4 (emule `if` lines untagged) → applied by the same restructure; no untagged lines remain.
- R-6 (SAFETY above a non-unsafe line) → applied: `save()` write split so the SAFETY sits directly above the `unsafe` line.
- R-7, R-8, R-9 (unsigned `+`/`-`/`*`) → applied (`wrapping_*`).
- R-10 (index loop with copy) → applied, DEV `blocklist.019`.
- R-11 (file streams, gap tags) → applied, DEV `blocklist.013`-`016`, `017`, `021`; gap tags removed.
- R-12 (`mutable` → RefCell) → applied, DEV `blocklist.018` (item 1).
- R-13 (`in` → `r#in`) → applied in `parseFile` and `ensureLoaded`.
- R-14, R-15 (private members, no `pub`) → applied.
- R-16 (UB-001 shift not panicking in release) → applied: `assert!(pflen < 32)`, DEV `blocklist.020`.
- R-17 (UB-blocklist-002 unlogged) → applied: entry in UPSTREAM_BUGS.md, anchors at both sites.
- W-1 (pair→tuple byte layout) → not applied: rule-mandated (R4.1); needs an owner decision on layout, escalated.
- C-1 (`resize` mapping) → applied.
- C-2 (`pub` on nested struct) → not applied: `pub fn` methods on a private type trigger `private_interfaces`, which CI denies.
- C-3 (`<cstddef>`, `<cerrno>` tags) → applied.
- C-4 (`find` mapping) → not applied: behaviour identical, cosmetic.

## R05 (session_thread.rs)
- 1 (work-queue event never created; wrong behaviour) → applied: `event_new` in the constructor before the thread spawn.
- 2 (`self_` → `self__`) → applied.
- 3 (`make_event_base` private) → applied.
- 4 (`session_thread_func`, `on_work_available*` private) → applied.
- 5 (Args arities to 16) → not extended; DEV `session_thread.007` logs the reason (arities 0-4 used upstream).
- 6 (shim additions) → applied: shim now provides `lock_raw`/`try_lock_raw`/`CondvarAny`; gap tags removed (item 25).
- 7 (`FnOnce`, gap at consumed loop) → applied: gap retracted (item 26).
- 8 (Option wrappers) → applied as DEV `session_thread.008`, `.009`.
- 9 (`use super::*`) → applied as DEV `session_thread.010`.
- 10 (drop-order gap placement) → applied: tag moved to the struct (item 34).
- 11 (gap wording on trait methods) → applied: gaps removed (item 4 maps `where Self: Sized`).
- 12 (tag text) → applied: standard phrases.
- Item 38 (thread body takes `*mut Self`) → applied to `session_thread_func` and `on_work_available`.

## R13 (open_files.rs)
- 1 (`let mut key`) → not applied: control-types.md:7 says omit `mut` for a never-assigned variable passed by value; rustc would warn.
- 2 (`mut length`) → applied.
- 3 (enumerator arithmetic ambiguity) → not applied: rulebook question for COORD.
- 6 (deviation/SAFETY order at 550-552) → already conforming (item 36 order).

## Counts
- Applied: 26. Not applied: 6 (W-1, C-2, C-4, session 5, open_files 1, open_files 3). Already conforming: 2 (session thread_local item 2, open_files 6).

## Evidence
- `scripts/ci.sh`: CI PASSED (ci-logs/ci-run-p2w3-RF3b-2.log; an earlier run stopped at count-unsafe on session_thread.rs:648, fixed by a SAFETY line on the `unsafe fn`).
- cargo test: 402 passed, 0 failed, 9 ignored (ci-logs/cargo-test-p2w3-RF3b-2.log).
- pass-compare: 274 expected, 274 passed, 0 failed, 0 missing, 7 extra (ci-logs/pass-compare-p2w3-RF3b-2.txt).

## Pending commit
- DEV lines `blocklist.013`-`021`, `session_thread.007`-`010`, and UB-blocklist-002 are in the shared DEVIATIONS.md and UPSTREAM_BUGS.md, which also hold other workers' uncommitted lines (watchdir_inotify.*, UB-tr_dht-002). Committing them would partially stage shared files (D-061), so they are left uncommitted for the owner of those files to commit.
