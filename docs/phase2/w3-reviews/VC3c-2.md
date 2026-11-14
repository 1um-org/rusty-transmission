# VC3c-2: verification of RF3c-2 (commit 2eba781)

Reviewer: VC3c-2 (role R). Scope: `crates/libtransmission/src/cache.rs`, `inout.rs`, `verify.rs` at HEAD 2eba781, against `upstream/libtransmission/cache.cc/.h`, `inout.cc/.h`, `verify.cc/.h`. Findings checked: R11 (cache, inout), R03 (verify part), `docs/phase2/w3-reviews/RF3c-2-applied.md`, `UPSTREAM_BUGS.md` UB-inout-001, BFC changes in these files (`docs/phase2/w3-build/BFC.md`). Cargo not run. Read-only except this report.

## Checks run

- `git show 2eba781 -- <three files>` read in full.
- `target/host/debug/line-check --upstream upstream cache.rs inout.rs verify.rs`: all three OK.
- `scripts/count-unsafe.sh`: cache 9/9, inout 18/20, verify 12/13, no MISSING.
- awk check, every `unsafe` code line has a `SAFETY:` line in the 4 lines above (tag lines allowed between): no misses. Tag order is checked by hand below.
- `ci-logs/ci-run-p2w3-RF3c-2.log` ends `CI PASSED` / `EXIT 0`.
- `//|` and `//@` lines: no upstream mirror line changed text in the RF3c-2 diff; `verify.rs` moves two `//|` lines (`iter->mediator_->on_verify_done`, `todo_.erase(iter)`) into the new `else if`-branch position, order preserved, line-check OK.
- DEV ids used in the three files (cache.003, cache.004, inout.003, inout.004, inout.005, verify.001, verify.002, verify.003) each have exactly one `DEVIATIONS.md` entry; the `inout.003` and `verify.001` CORRECTION lines point to the new ids.

## Verdicts

| File | Verdict | Blocking | Major | Minor / cosmetic |
|---|---|---|---|---|
| `crates/libtransmission/src/cache.rs` | **sign-off** (residual 1 is a Miri item, acknowledged) | 0 | 1 | 1 |
| `crates/libtransmission/src/inout.rs` | **reject** | 0 | 1 | 2 |
| `crates/libtransmission/src/verify.rs` | **reject** | 0 | 1 | 3 |
| `UPSTREAM_BUGS.md` UB-inout-001 | real upstream defect, not a mistranslation (wording fix requested) | - | - | 1 |

## Finding status

### R11 cache.rs (items 1-11)

- 1 (unsafe split), 2 (`torrents_` `*mut`, DEV cache.004), 3 (partition_point tags removed), 4 (private `pub` removed), 5 (`CacheBlock` fields `pub`), 6 (gap text), 9 (`use Cell` moved), 10 (struct-binding gap tags): resolved. 7 and 8 accepted as justified gaps.
- 11 (overload ordinal, OVERLOADS.tsv): not checked here, as instructed. Note only.

### R11 inout.rs (items 12-18)

- 12 (two live `&mut` to session/open_files): **partly resolved, not sound.** `open_files` is taken once at `inout.rs:387` and reused by the loop at `inout.rs:395`. Inside the loop, `unsafe { (*session).add_file_created() }` at `inout.rs:255` (new-file path) creates a whole-`tr_session` `&mut`, which under Stacked Borrows pops the raw tag `open_files` was derived from. The next iteration's `(*open_files).get(...)` is then UB (Miri will flag it on a new-file path). Residual below.
- 13 (`recalculate_hash` cache `&mut` across `tr_ioRead`): raw slot now re-borrowed per call, DEV inout.005. Residual: `Cache::read_block(&mut self)` (`cache.rs:514`) is still live across the tail call `tr_ioRead` (`cache.rs:527`), which takes `&mut` to the session containing the cache. The `&mut self` protector is violated under SB. The applied log states this and defers it to Miri. Accepted as a documented open item, not as resolved.
- 14 (UB-inout-001 log): resolved (see UB verdict below).
- 15, 16, 17, 18: resolved or accepted with valid reasons. 17 (ordinal) noted only.

### R03 verify.rs (F1-F12)

- F1 (thread func takes `&mut self`): thread side resolved (`verify.rs:488` `unsafe fn ...(this: *mut ...)`, field places only). The owner side still holds `&mut self` in `add`/`remove` while the thread runs; see residual below.
- F2 (metainfo reborrow across `on_piece_checked`): resolved (`verify.rs:329-412`, metainfo fetched per use, DEV verify.002).
- F3 (no DEV entry): resolved (verify.002, verify.003, correction verify.001).
- F4 (unsafe at spawn without SAFETY): resolved in content, but the tag/SAFETY order is wrong (residual).
- F5 (`sha.add` form): already conforming, confirmed (`verify.rs:390` pointer and length).
- F6, F9 (widening order): resolved (`verify.rs:358`, `verify.rs:400`).
- F7 (`remove` rebuild, on_verify_done order): order fixed (`verify.rs:604-612`). The rebuild stays as a gap. Suggestion below.
- F8 (duplicate `use`): resolved (`verify.rs:260`, `verify.rs:265`).
- F10 (shim `time_point_cast`): gap text corrected (`verify.rs:283`). Shim function stays open (backlog J).
- F11, F12 (`pub` and `use` order): resolved.

### Threading (brief item): verify.rs

- Thread side: no whole-object `&mut` is live on the detached thread. `verify_thread_func` takes `*mut tr_verify_worker`, and every access is a field place (`verify.rs:488-545`). The `&mut *mediator` at `verify.rs:537` is a mediator borrow, and the owner touches a mediator only for `todo_` nodes, never `current_node_`, so there is no overlap.
- Pointer provenance: `self_ptr` is created from `self` at `verify.rs:551`, and the same `self` is used afterwards (`self.todo_.insert`, `self.verify_thread_id_`, and every later `add`/`remove`). Under SB the next use of `self` pops `self_ptr`, and the thread's next access through it is UB. web.rs (RF3a-3) avoids this with a leaked `Box` (`web.rs:713`). The verify worker is not boxed or pinned (no owner in the crate yet), so the SAFETY claim "the worker outlives its detached thread" (`verify.rs:564`) holds only if the owner never moves it. Nothing enforces that. Residual below.

### UB-inout-001 verdict

- Upstream: `read_entire_buf`/`write_entire_buf` return `false` when `tr_sys_file_read_at`/`write_at` returns `false` (`inout.cc:35-72`). `read_or_write_bytes` discards that bool (`inout.cc:155`, `:160`). `tr_sys_file_read_at` (`file-posix.cc:682-695`) returns `false` on a 0-byte transfer and sets `error` only on `-1`. So a short read at EOF (truncated file) returns with `error` empty, nothing is logged, and the buffer is left unfilled for those bytes.
- Verdict: **real upstream defect** (ignored failure result), not a mistranslation. The Rust faithfully discards the bool (`inout.rs:327-337`). Anchor and status are correct.
- Wording to fix in `UPSTREAM_BUGS.md:598-605`: "uninitialised bytes" is not accurate for the Rust port (the buffer is initialised, so the effect is stale data, not UB). Describe it as a silent short read with stale buffer contents. Severity minor. Runtime reproduction not done (status "needs confirmation" stays).

### BFC changes in these files

- BFC adds `cache.003` (`cache.rs:411`), `inout.003` (8 anchors), `verify.001` (8 anchors). All logged in `DEVIATIONS.md` with anchors present. Minimal and anchored. BFC.md:38 already flags that `inout.003` and `verify.001` bundle several sub-changes; that stays open as a documented item.

## Residuals (`file:line` — rule — what — severity)

1. `crates/libtransmission/src/inout.rs:387, 395, 255` — R4.13 / §7 / Not-rulebook A (Stacked Borrows) — `open_files` raw pointer from `(*session).openFiles()` is reused across loop iterations after `(*session).add_file_created()` creates a whole-session `&mut` (new-file path). UB under SB, Miri-visible. Fix: re-derive `open_files` from `session` inside the loop (or after `add_file_created`) instead of reusing it. — **major**
2. `crates/libtransmission/src/cache.rs:514, 527` — §7 / R4.13 — `read_block(&mut self)` stays live across tail call `tr_ioRead`, which takes a session `&mut` covering `cache`. Acknowledged in DEV inout.005; check under Miri (RULEBOOK 12). — **major** (deferred to Phase 4 Miri)
3. `crates/libtransmission/src/verify.rs:551, 564-565` — §7 / R4.13 / web.rs pattern (RF3a-3) — `self_ptr` derived from `&mut self` and then `self` is used again. Under SB the thread's later access is UB. The worker is not boxed or pinned, so "outlives its thread" is not enforced. Fix: leak a `Box<tr_verify_worker>` (or pin it) and use the raw pointer from `Box::into_raw` like `web.rs:713`. — **major**
4. `crates/libtransmission/src/verify.rs:551-568` — §7 / R4.13 — the owner's `&mut self` in `add`/`remove` (`verify.rs:549`, `:580`) is live while the detached thread accesses fields through the raw pointer. Field-level accesses are under `verify_mutex_`, so no data race, but the aliasing model is the same issue as item 3. Covered by the item 3 fix. — **minor**
5. `crates/libtransmission/src/verify.rs:535-536` — §8 / DEV accuracy — SAFETY text and DEV verify.003 say the mediator pointer is "taken under the lock". The `let mediator` line is after the lock scope closes (`verify.rs:527-528`). Reading `current_node_` unlocked is safe here because only the thread writes it, but the comment must say so. — **minor**
6. `crates/libtransmission/src/verify.rs:566-568` — §7 / item 36 (tag, SAFETY, code order) — the SAFETY line sits above the `[deviation: verify.003]` tag, and the `unsafe` is on the `let thread` line. Put the tag first, then SAFETY, then code. — **minor**
7. `crates/libtransmission/src/inout.rs:427-429` — §7 / item 36 — a stale `// SAFETY: tor.session ... as upstream.` line (`:427`) sits above the `[deviation: inout.005]` tag and a second SAFETY line (`:429`). Delete the stale one. — **cosmetic**
8. `crates/libtransmission/src/verify.rs:600-612` — §3.1 / gap accounting — the set rebuild (O(n log n), full reinsert) stays. Suggest `BTreeSet::retain` with a `found` flag (calls `on_verify_done` on the first match, then drops it), which keeps the first-match semantics and avoids reinsertion. Not required for sign-off. — **minor**
9. `UPSTREAM_BUGS.md:598-605` — §8 / accuracy — "uninitialised bytes" is wrong for the Rust port; use "stale buffer contents". — **minor**
10. OVERLOADS.tsv items (R11 cache 11, R11 inout 17): not checked here, per brief.

## Fix required before sign-off of inout.rs and verify.rs

- inout.rs: residual 1 (re-derive `open_files` per iteration, or drop the cross-iteration raw pointer).
- verify.rs: residual 3 (boxed or pinned worker, raw pointer from `Box::into_raw`), with residuals 5 and 6 corrected in the same pass.

## Counts

- cache.rs: major 1 (Miri item), minor/cosmetic 1 (plus item 10 as a no-finding note).
- inout.rs: major 1, minor 1 (item 7 is cosmetic).
- verify.rs: major 1 (item 3), minor 4 (items 4, 5, 6, 8).
- UPSTREAM_BUGS.md: minor 1.
- No blocking items. No DEV tag unresolved. No `//` original line changed. CI log `CI PASSED`.
