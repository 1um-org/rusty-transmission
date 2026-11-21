# BUG-86b review 2 (reviewer 85-R7, cell B83, COORD 85)

Commit reviewed: 31c0726e (fix round 1, on add33365). Against BUG-86b-review1.md F1 to F4. Read-only: nothing built or run.

**Verdict: ACCEPT**

## F1: resolved
- `torrentSet` (rpcimpl.rs:1183-1189 at 31c0726e) maps `getTorrents` to a `Vec<tr_torrent_id_t>` before any turn runs (every pointer is live at that point), then calls `tr_torrentFindFromId` at the start of each turn and `continue`s on None. There is no dedupe and the order is kept. `apply`, `gone` and the notify skip are unchanged.
- Result: a skipped id does not touch `first`, so the result stays success and `first.map(|()| empty map)` is unchanged. A torrent from `getTorrents` is always in the table, so every id resolves unless an earlier turn removed it. In every defined run the behaviour is the same as upstream.
- Test `bug86b_torrent_set_duplicate_id_after_removal`: `"ids":[id,id]`, `files_unwanted:[0]`, the removing completeness callback, and checks of hits == 1, the torrent gone and a success result. This is what review 1 asked for.
- Red: `asan-B83-BUG86b-before2.out.txt` shows heap-use-after-free in `tr_torrent::id` <- `apply` rpcimpl.rs:1068 <- `torrentSet` :1184. :1184 is the `apply` line at add33365, so the run was on the pre-fix code. Freed by `tr_torrentRemove` <- `remove_now` <- `on_completeness_set`. That is the correct defect.
- Green: `asan-B83-BUG86b-after2.log` has 9 passed, rc=1 and LEAK-EXIT+LEAK(harness), with no ASan error. `gr-B83-BUG86b-after2.log` has 64 passed, 0 failed.

## F2 to F4: resolved
- F2: the fixer note now says rc=1, verdict pass (LEAK-EXIT, harness leaks only).
- F3: the RW-19 / BUG-55a rest (`set_file_dls`, the `gated` closure type) is added to the PLAN BUG-86b status line and to the fixer note.
- F4: the DEV rpcimpl.508 row says "after the sequential_download drain (sequential_download itself is not gated)" and is extended for F1. Its locators 1064, 1183 and 1194 match the three tags at 31c0726e.
- F5: the probe log (asan-B83-BUG86c-probe.log, torrent-remove [id,id] red) and the note for the OWNER are recorded. BUG-86c is already opened (D-19033).

## Wire, tests, unsafe
- Wire: no change to the result, the error strings, the key order or the response map. The notify is skipped only for a gone torrent (as in round 0). A skipped duplicate id sends no notify only because the torrent no longer exists.
- Tests: the diff in bug86_regress.rs is +49/-0, one new function only. No other test file was touched.
- Unsafe: production +0, tests +2 (`sess_mut` blocks, same pattern as before, each with SAFETY).
- The commit has no co-author line.

## Nit (no fix needed)
- The first paragraph of the fixer note still says "tags at rpcimpl.rs:1064, :1188", which is out of date. The round-1 section and the DEV row give the correct locators (1064, 1183, 1194).
