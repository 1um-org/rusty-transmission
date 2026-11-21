# RS-07b review 1 (reviewer 85-R4, cell B83, COORD 85)

Commits 9eb01ed4 (RS-06a fix round 1) and 3ccd5ad5 (RS-07b) on B83-R (base 25902279). Read-only: diffs, fixer notes, committed logs, spec (review/announcer.md:137, PLAN-units-rustify-dc.md RS-07), upstream transmission.h/torrent.cc/announcer.cc. No tests run (inspection plus committed logs were enough).

## Verdict: FIX (F1, F2; both small, test/doc only; the product change itself is correct)

## 9eb01ed4: RS-06a F1/F2
- F1 fixed: the early `return` after the RS06_DUMP write is gone; the assert always runs (rs06_rpcimpl_golden.rs:217-233). Log gr-B83-R6-t1-rs06-dump.log: passes with the dump set.
- F2 fixed: `tr_torrentRemove(torr_mut(tor), false, None, null_mut())` before the assert; `tor` is not used after it (`failures`/`dump` already built). A panic inside `exec` still leaks; acceptable (failing test only).
- F3 homes (DC-03) and F4 line list are in the fixer note. OK.

## 3ccd5ad5: checks
1. Wire unchanged, both protocols.
   - Counts: old `saturate_count(x.unwrap_or(-1))`, new `x.map(saturate_count)` then `.unwrap_or(-1)` in rpcimpl.rs:595/596/616/621. Since `saturate_count(-1) == -1` (`i32::try_from(v).unwrap_or(i32::MAX)`, announcer.rs:3735), the two are equal for every input: None -> -1; Some(v) -> saturate(v), including Some(-1) -> -1, any negative v -> v, v > i32::MAX -> i32::MAX. No input maps differently.
   - manualAnnounceTime: old `ret == i64::MAX ? -1 : ret`, new `None`/`Some(ret)` then `.unwrap_or(-1)` (rpcimpl.rs:760). Equal for every ret, including a real -1.
   - The legacy and JSON-RPC forms share make_tracker_stats_vec / the TORRENT_FIELDS entry, so one mapping covers both. Golden rs07b_trackerstats_golden pins unknown (all -1), real 11..14, saturated 3e9 -> 2147483647 and min-over-tiers 3000, in both forms; passing before (gr-B83-R6-t2-before.log) and after.
2. Producers.
   - The tracker setters (announcer.rs:1167-1253) only store values `>= Some(0)`, so a count is None or Some(>=0); no computed -1 existed. Even if it did, check 1 shows identical output.
   - announcer.rs:1432 (`downloader_count().unwrap_or(-1) + leecher_count().unwrap_or(-1)`) reads the tracker, not the view: untouched, unchanged.
   - `tr_tracker_view::new()` = `Some(0)`: correct. Upstream `tr_tracker_view{}` value-initialises `int seederCount = {}` etc. to 0 (transmission.h:1308-1312), returned by `tr_torrentTracker` on `!tr_isTorrent` (torrent.cc:1458) and `tr_announcerTracker` after `TR_ASSERT(false)` (announcer.cc:1771); `trackerView` overwrites all four. Same wire as before (0).
   - Readers: only rpcimpl.rs (4 counts + manual_announce_time) and tests. torrent.rs:5778 passes the struct through. No extern "C" user of tr_tracker_view (grep crates/ tools/), so the nominal `#[repr(C)]` with `Option<i32>` fields has no FFI consumer (info, see I1).
3. Changed existing test lines, all same meaning (-1 -> None, x -> Some(x)), all listed in the fixer note:
   - announcer_test.rs 507 (-1 -> None), 512 (3000 -> Some(3000)), 545-548 (i32::MAX -> Some(i32::MAX) x4), 766-769 (11..14 -> Some), 809/810 (2, 3 -> Some), 812 (-1 -> None), 815 (allowed -> Some(allowed)).
   - rw20b_regress.rs 199 (-1 -> None), 205 (4242 -> Some(4242)).
   - Doc example announcer.rs:4118 (`-> i64` to `-> Option<i64>`): see F1, the compile_fail sibling was not updated.
   - No test removed; no assertion weakened.
4. `git diff 25902279 3ccd5ad5 -- crates | grep '^[-+] *//[|@]'`: empty. Deviation tag announcer.655 kept on the rewritten line.
5. Unsafe: see F2.
6. No `*mut tr_session` signature and no announcer `unsafe fn` entry touched. The only signature change is `tr_announcerNextManualAnnounce(&tr_torrent) -> Option<i64>` (safe fn). RW-19 boundary untouched.

## Findings
- F1 (FIX, low-medium) announcer.rs:4109-4114, BUG-55c `compile_fail,E0308` example still reads `fn f(tor: *const tr_torrent) -> i64 { tr_announcerNextManualAnnounce(tor) }`. With the Option return the body now fails E0308 for the return type too, so the doc test passes even if the function took a raw pointer again: the BUG-55c guard is vacuous. Fix: change that example's return type to `Option<i64>` so the only error left is the pointer argument (doc-B83-R6.log then re-run for `announcer`).
- F2 (FIX, low) tests/rs07b_trackerstats_golden.rs:53-56 and :93 add 2 `unsafe` (TOTAL 1750 -> 1752). They are copies of existing helpers in tests/announcer_test.rs: `bug23_ref` (:479), `rw20_impl` (:607), `bug23_announcer` (:484), `rw20_scrape_done` (:612, the same `onScrapeDone` call). No safe injection path exists in the announcer (the `announce_test_sink` scrape sink drops `on_response`, the trait's safe `upkeep` cannot feed a response), but reuse brings the added count to 0: make those four helpers `pub(crate)` in announcer_test.rs (visibility only, no test line meaning changed; list it in the record) and call them, or move the golden test into announcer_test.rs. Re-run the unsafe count after (expected TOTAL 1750).
- I1 (info, no action in this unit) transmission.rs:1918 `tr_tracker_view` stays `#[repr(C)]` with `Option<i32>` fields; there is no C/extern consumer today, so this is harmless, but the attribute now promises nothing for those fields. Candidate for the DC/dead-attribute sweep, not this unit.
- I2 (info) RS07B_STATS_DUMP in the new golden does not skip the assert (unlike the RS-06a F1 pattern); fine.
