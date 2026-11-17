# BUG-28 resume robustness: fix plan (read-only analysis, port branch)
Sources: docs/audit/PLAN-units-bugs.md (BUG-28); docs/audit/review/metainfo.md rows A07-B4, A07-B5, A07-B6. Paths under crates/libtransmission/src/ unless noted.
Sub-items in "What": 4 (time_checked short list; checked_add; one load_field helper for the 10 narrowing sites; blob length check). Narrowing sites confirmed: 606, 780, 807, 816, 1438, 1484, 1500, 1516, 1620, 1654 (10).

## 1. Legacy time_checked short list -> unchecked (A07-B4)
- Now: resume.rs:1231 `time_checked = i64::MAX;` then loop at :1232 `while time_checked > 0 && i <= n_pieces && (i as usize) < n_ll`. Base-only list (n_ll == 1) or a list shorter than n_pieces exits with time_checked == i64::MAX (or the min of covered pieces), so uncovered pieces count as checked.
- Change: after the loop, `if (i as usize) < n_pieces-ish (i <= n_pieces)` i.e. loop ended by `i >= n_ll`, set `time_checked = 0`. Also if the loop never ran (n_pieces < 1 or n_ll <= 1 with n_pieces >= 1), set 0. Replace the sentinel per review (`Option<i64>`) only if the surrounding code allows; minimal change is the 0 assignment.
- Test: tests/resume_test.rs (= crates/libtransmission/src/tests/resume_test.rs), extend `ResumeTest.p6TimeCheckedEmptyListLoads` (TEST_F at :823) or new TEST_F `ResumeTest.legacyTimeCheckedShortListUnchecked`: a 3-piece file, list = [base, offset 5] (piece 1 only); assert !is_piece_checked(piece 1 or 2) after load. Fails today: piece 2 reported checked at any mtime.

## 2. checked_add for base + offset (A07-B4)
- Now: resume.rs:1238 `time_checked = std::cmp::min(time_checked, if offset != 0 { base + offset } else { 0 });`
- Change: `base.checked_add(offset).unwrap_or(0)` (0 = unchecked, consistent with the offset-0 branch).
- Test: same file as above, input list [base = i64::MAX, offset = 1] for a 2-piece file; expect no panic in debug and piece 1 unchecked. Fails today: debug panic on overflow.

## 3. One range-checked load_field helper for the 10 narrowing sites (A07-B5)
- Now (each `as` narrowing):
  - :606 `tr_priority_t(priority.unwrap() as i8)` (load_file_priorities, fn at :560)
  - :780 `tr_ratiolimit(i.unwrap() as u8)` (load_ratio_limits :755)
  - :807 `imin.unwrap() as u16` (load_idle_limits :791)
  - :816 `tr_idlelimit(i.unwrap() as u8)`
  - :1438 `as u64` (Corrupt), :1484 (Downloaded), :1500 (Uploaded) — `set_prev(i.unwrap() as u64)`
  - :1516 `set_peer_limit(i.unwrap() as u16)` (MaxPeers)
  - :1620 `tr_priority_t(i.unwrap() as i8)` inside tr_isPriority check (bandwidth_priority)
  - :1654 `as tr_piece_index_t` (sequential download)
- Change: add `fn load_field<T: TryFrom<i64>>(map, flag, key, apply: impl FnOnce(T)) -> fields_t` (or per-site `T::try_from(v).ok()`), and for each site call `T::try_from(v)`; on Err leave the field unloaded (do not set its bit in fields_loaded). Note fields_loaded is set in the caller (e.g. :1440 `fields_loaded |= Corrupt`), so the helper must return the flag only on success.
- Test: tests/resume_test.rs, one new TEST_F `ResumeTest.outOfRangeNarrowingFieldsSkipped`: a .resume map with priority 257 (file priority), ratio mode 257, idle minutes 65537, max_peers 65537, uploaded -1; assert no debug abort, defaults kept, and fields_loaded lacks the MaxPeers/Uploaded bits. Fails today: priority wraps to 1, ratio mode to SINGLE, max_peers to 1, uploaded to ~2^64, and TR_ASSERT fires at torrent.rs:1703/1789 for the mode.

## 4. Blob length != (blocks+7)/8 -> needs verify (A07-B6)
- Now: resume.rs:1060 `bitfield.set_raw(raw.as_ptr(), raw.len());` in raw_to_bitfield (:1041); and :1327 `blocks.set_raw(raw.unwrap().as_ptr(), raw.unwrap().len());` in load_progress (fn :1126; `err` path at :1313/:1331 sets "Invalid value" / "Couldn't find").
- Change: in load_progress before :1327 (and in the blocks branch at :1313 before raw_to_bitfield), compare `raw.len() != (block_count + 7) / 8` where block_count = `(*tor).block_count()` (:1302); if different, set the needs-verify path (the same way the err path at :1313 leads to verify) instead of set_raw. Also bitfield.rs:769-796 (set_raw) per review is a separate A12 change; not needed here.
- Test: tests/resume_test.rs, new TEST_F `ResumeTest.oversizedBlocksBlobNeedsVerify`: torrent with N blocks, bitfield blob of (N+7)/8 + 1 bytes all 0xFF; assert torrent is not complete (has_all false) and is queued for verify. Fails today: true_count reaches bit_count via excess bytes.

## Already fixed / wrong in unit
- UB-resume-150 (empty list base) is already fixed on port: resume.rs:1221 `.unwrap_or(0)` with the p6-fix comment; its test is p6TimeCheckedEmptyListLoads. A07-B4 is the remaining gap (short list / overflow), not the empty list.
- Doubt: for a one-piece file (n_pieces == 1) the loop never runs and time_checked stays i64::MAX, so the base is never used; the 0-fallback rule should decide whether that case is "checked" or not. Confirm the intended semantics with the legacy 2.20-3.00 format before coding.
- Doubt: line numbers in the unit match the review; the unit cites 1654 and 1620 which are both present.

## COORD rulings (binding)
- Short legacy time_checked list: pieces without an entry are unchecked (time 0); sums use checked_add, overflow → unchecked. The n_pieces==1 / loop-never-runs path keeps today's behaviour (out of scope; no change).
