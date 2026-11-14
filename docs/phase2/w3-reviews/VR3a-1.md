# VR3a-1: verification of RF3a-1 (commit d67f98b)

Scope: `crates/libtransmission/src/web.rs`, `crates/libtransmission/src/tests/web_test.rs`. Against R16, R17 (web.cc section) and the web_test part of R09. Also BFA commit 3dfc318 for the same two files. Subject state: HEAD (no later commit touches either file; `git diff d67f98b HEAD` on both is empty). Upstream read: `upstream/libtransmission/web.cc` (lines 218-248, 291-293, 399-406, 704-744, 782-826).

## Verdicts

| file | verdict | residual |
|---|---|---|
| `crates/libtransmission/src/web.rs` | **REJECT** | 2 open R17 items (R-1 wrong-behaviour, R-2 rule-violation) plus 2 low items (BFA item-36 order, undocumented drop-outside-lock) |
| `crates/libtransmission/src/tests/web_test.rs` | **REJECT** | 1 low (stale gap tag, R09 item) and dependency on the web.rs R-1 fix |

Counts: R16 1 (resolved 1). R17 16 (resolved 14, not resolved 2: R-1 and R-2). R09 web_test 3 (resolved or conforming 1, not resolved 1, not-applied with acceptable reason 1). Residual low items: 3 (BFA item-36 order, drop outside lock, stale gap tag at `web_test.rs:139`).

Checks that passed: no `//|` line is changed in d67f98b (`git show d67f98b -- web.rs | grep '^[-+]//\|'` is empty); no test is weakened (web_test.rs is not touched by RF3a-1); every `unsafe` in the d67f98b version of web.rs has a SAFETY line within the 4 lines above it (scan); the new `contains_key`+`insert` (R-15) matches upstream `emplace` (no overwrite, upstream web.cc:406 path); the index-based `resumePausedTasks` loop (R-6) is equivalent to upstream erase-then-continue: an insert during `curl_easy_pause` lands before or after `it` and at worst re-examines an entry with a fresh timestamp, so no entry is skipped.

## R16 (web.h section)

- R16-1 (`web.rs:113`, `FetchOptions::new` one-line literal): **resolved**. The literal lists all 11 fields one per line in declaration order.

## R17 (web.cc section)

| id | result | evidence / reason |
|---|---|---|
| R-1 | **not resolved (wrong-behaviour)** | See "R-1 residual" below. |
| R-2 | **not resolved (rule-violation, item 38)** | See "R-2 residual" below. |
| R-3 | resolved | `fetch` locks through `*const shim::Mutex` derived from the boxed `tasks_mutex_` (DEV web.025). Stacked-Borrows detail of the Box retag under a later `&mut self` is a §12 Miri item, noted, not a verdict item. |
| R-4 | resolved | `curlThreadFunc` guard comes from the boxed mutex; the guard does not borrow the Impl. |
| R-5 | resolved (index form) | `queued` is re-derived per step; `initEasy` takes `&mut *task` of a live element. Whole-object `&mut` on the curl thread is still in `initEasy(&mut self)` call (see R-1). |
| R-6 | resolved | No `&mut` local across `curl_easy_pause`; the map is read through `(*this)` per step. |
| R-7 | resolved for the curl thread's own frame | `curlThreadFunc` holds no reference across `curl_multi_perform`. Cross-thread overlap with the caller is part of R-1. |
| R-8 | resolved, with a residual (item 1 below) | `remove_task`/`timeout_task` return the removed task and the caller drops it after the `&mut self` call (DEV web.017 CORRECTION). |
| R-9 | resolved | `<ctime>` tag is `#include of C/C++ standard library`; `use libc;` follows `<sys/socket.h>`. |
| R-10 | resolved | Per-call `unsafe {}` with SAFETY in `onDataReceived` and `onSocketCreated`; macro-argument unsafe hoisted to `let` (item 36). |
| R-11 | resolved | Outer `{ }` added for `bundle`, `file`, `ua`. |
| R-12 | resolved | `// [upstream-bug: UB-web-002]` above the `is_idle` return and above the running-task test; UPSTREAM_BUGS CORRECTION present. |
| R-13 | resolved | Tags directly after the three `using` alias lines. |
| R-14 | resolved | Order is deviation tag, `// SAFETY:`, `pub unsafe extern "C" fn` (item 36). |
| R-15 | resolved | `contains_key` then `insert` (item 31). |
| R-16 | resolved | CORRECTION lines for web.001-018 and WITHDRAWN web.012 in DEVIATIONS.md; web.024, web.025 present. |

### R-1 residual (wrong-behaviour, item 38): not resolved

The curl thread receives `*mut Impl`, but it still creates whole-object references to the Impl, and the caller thread still holds whole-object references while the curl thread runs. Two live `&mut` to the same Impl from two threads remain, so the RF3a-1 "partial" is not a sign-off. Concretely, on the curl thread (`curlThreadFunc`):

- `(*this).initEasy(&mut *task)` (under lock, `&mut self` on the whole Impl);
- `(*this).timeout_task(task)` and `(*this).remove_task(task)` (`&mut self` on the whole Impl);
- `(*this).deadline_reached()`, `(*this).deadline_exists()`, `(*this).is_idle()` (`&self` on the whole Impl, the first called without the lock);
- `stop_waiting` closure: `(*this).is_idle()`.

On the caller thread (the same object, while the curl thread runs):

- `fetch(&mut self)` (`web.rs` ~831, reached via `tr_web` as `as_mut()`);
- `startShutdown(&mut self)` (~809), called from `Drop` (~799) which then joins while `&mut self` is live;
- `is_idle(&self)` (~857), used by tests with `as_ref()`.

Each of these is a `&mut` or `&` over the whole object, live across a point where the other thread writes or reads the same fields. Item 38 (candidates wording adopted in the RULEBOOK 1.4 list): "thread body receives `*mut Self`, never `&mut Self`; no whole-object `&mut`". Only `resumePausedTasks` and the thread entry follow it.

Required change (the minimum that makes this a sign-off):

1. Every method reached from the curl thread takes `this: *mut tr_web__Impl` as an associated `unsafe fn` (the `resumePausedTasks` form): `initEasy`, `timeout_task`, `remove_task`, `deadline_reached`, `deadline_exists`, `is_idle` (and `deadline()`, `stop_waiting`). Field access is `(*this).field` place expressions only. Each gets a SAFETY line.
2. The caller-thread entry points (`fetch`, `startShutdown`, `is_idle`, `Drop`) take the same raw pointer (or `&self` only for fields that are atomics or `OnceLock`), and go through the lock and field places, so no `&mut Impl` covers the object while the curl thread can run. `Drop` must not hold a whole-object `&mut` across `join()`.
3. `tr_web`'s public methods (`fetch`, `startShutdown`, `is_idle`) forward the raw pointer; the test calls `web.as_mut()`/`as_ref()` (`web_test.rs:136, 162, 186`) then go through the same raw forwarding.
4. Update DEV web.024 (it currently describes only the thread body and `resumePausedTasks`) and record the new methods' DEV lines.

Until 1-3 are done, the Stacked-Borrows status is not a Miri question: the two live `&mut` exist in the source, not only under a retag model.

### R-2 residual (rule-violation, item 38 spawner clause): not resolved

Item 38 says "spawner writes fields before spawn". In the constructor, `(*this_ptr).curl_thread = Some(Box::new(std::thread::spawn(...)))` writes an `Impl` field after the thread has started, and that thread can already hold references into the Impl (R-1). This is a violation of the item 38 text itself, independent of the Miri question. Fix: keep the `JoinHandle` out of the Impl memory (for example in the owning `tr_web` wrapper, or a separate heap cell the thread never reaches) so that nothing in the Impl is written after `spawn`. The later `Box::from_raw(this_ptr)` that reclaims the Impl at the end of the constructor is the §12 `Box<Self>` retag open item: it is not decided here, and the report should carry it to COORD and Miri. Note that the thread holds the raw pointer until `Drop` joins it, so the reclaim is the same question.

## BFA (3dfc318) changes in web.rs and web_test.rs

Checked against the logged DEV entries:

- `curl_thread_id: OnceLock` (web.023) and the thread-id asserts: logged (DEV web.023 with `line 0`; the line is informational). Behaviour preserved: the id is set on the curl thread before `curlThreadFunc` runs, and every assert runs on that thread afterward.
- `CURLVERSION_NOW` (web.021): logged. **Rule-violation (item 36 order, low, not fixed by RF3a-1):** `// SAFETY: curl_version_info ...` (web.rs ~1177) is followed by `// [deviation: web.021]` and a `const` line (~1179) before the `static ver: Global<u32> = Global::new(|| unsafe {...})` line (~1180). The SAFETY line must sit directly above the code line with `unsafe`. Fix: move the `const` line and its tag above the SAFETY comment, so SAFETY is the line above `static ver`.
- `bundle` slice (web.022): logged, and the SAFETY/deviation order at ~707 is corrected by RF3a-1.
- `use crate::shim::*;` in web_test.rs: glue placed between two `//|` lines with no tag. Accepted as glue (same as the existing `use crate::*;`).
- `web_test.001` (`'static` bound, strengthened, not weakened) and `web_test.002` (`let mut web`): logged, match the code.
- SAFETY at `web_test.rs:77` and `:80`: present and correct for the helper thread.

## web_test.rs (R09 web_test part)

- `web_test.rs:139` EXPECT on a helper thread (`EXPECT_TRUE!(web.as_ref().unwrap().is_idle()); // [gap: EXPECT on a helper thread; shim failure list is thread-local]`): **not resolved, low.** RF3a-1 deferred it to SH2, and SH2 has now landed: `crates/libtransmission/src/shim/gtest.rs` (commit 5e404f6) has the helper-thread sink (`HELPER_FAILURES`, `helper_failures()`, line ~121-126: failures from unnamed helper threads during a test are recorded; `finish` moves them to the test; tests at ~1013-1025). So item 29(b) applies now: the test body is unchanged and the gap tag must be removed (item 17 / 29). The reason "shim failure list is thread-local" in the tag is stale, which is itself a §8 log/tag accuracy issue.
- `web_test.rs:80` `unsafe { &*n_done_ptr }`: **resolved**, SAFETY directly above it.
- `tr_web__Mediator__Default` glue at end of file (R09 item, not applied): **acceptable.** It is glue for a construct with no upstream line of its own (R4.5); the gap tag is at each use. Moving it into a test body would put a struct inside a closure.
- Test weakening: none. `runWithinBudget` gains a bound (`'static`), which is stricter.

## R-1 residual also reaches the tests

`web_test.rs` calls `startShutdown` and `fetch` through `as_mut()` (lines ~162, ~186) while the curl thread runs. Those are the caller-thread `&mut Impl` of R-1. The test file itself needs no change for R-1; it is fixed by the web.rs change.

## Other findings from the RF3a-1 diff

1. **Drop runs outside the lock (low, undocumented).** `remove_task` holds `tasks_mutex_` while it removes the node (upstream web.cc:704-716 erases under `unique_lock`), and returns the removed `Task`. `Task::drop` (`easy_dispose`: `paused_easy_handles.remove`, `easy_pool_` insert, upstream web.cc:291-293, 399-406) then runs after the lock guard is gone. Practically no caller reads those fields, but the order is a deviation from upstream that DEV web.017 CORRECTION does not state. Fix: either drop inside the lock (return the task out of the locked scope and drop it before `lock` goes out of scope), or add the lock-release point to DEV web.017.
2. **Mutex Box retag (note).** `fetch` takes `&*self.tasks_mutex_` and then calls `Task::new(self, ...)` (a `&mut Impl`) while the guard is live. Whether the Box retag of `&mut self` invalidates the earlier `*const Mutex` is a Stacked-Borrows question for the §12 Miri item. Recorded, not a verdict item.

## Suggested next steps

1. RF3a-2 or RF3a-3 owner: apply R-1 items 1-4 and R-2 spawner fix; then re-verify with a new VR3a pass (not this one).
2. BFA owner: move the `const CURLVERSION_NOW` above the SAFETY comment (item 36).
3. Remove the gap tag at `web_test.rs:139` and use the mapped helper-thread form (item 29(b)).
4. Decide the drop-under-lock order (drop inside lock, or log it in DEV web.017).
5. COORD: the `Box<Self>` reclaim in the constructor and the mutex-Box retag are Miri items (§12); not decided here.

Checked against: RULEBOOK 1.4 items 31, 36, 38 (as adopted in `docs/phase2/rulebook-1.4-changes.md`), `docs/phase2/rulebook-1.4-candidates.md` "Not rulebook" A-K, `docs/rulebook/bugs-deviations.md`, `integers-concurrency.md`, `ffi-unsafe.md`, `docs/phase2/w3-build/SH2.md`. Not re-run: `cargo test` (RF3a-1 log `ci-logs/cargo-test-p2w3-RF3a-1.log` records 384 passed; not re-verified here).
