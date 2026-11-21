# RW-19b S6 code review (95-RS6): items 15 / 15b, commit 36c8d47f

Reviewer 95-RS6 (read-only, no builds). Inputs: `git show 36c8d47f`; design `../A92/RW-19b-design.md` r3 sec. 1, sec. 2
rows 15/15b, sec. 4 G15, sec. 5 row 6; note `RW-19b-S6-note.md`; upstream `upstream/libtransmission/torrent.h`,
`torrent.cc`, `torrent-magnet.cc`; logs `ci-logs/A95-S6-{before,after,checks,mutations}.log`; DECISIONS D-685, D-19045,
D-19050.

## Verdict: FIX (F1 code, structural revert; F2 records). Soundness, order and the golden are accepted.

## 1. Soundness (accepted)
- `on_have_all_metainfo(this: *mut)` (torrent_magnet.rs:620): `(*this).use_new_metainfo(..)` (:633) is a call-scoped
  `&mut` reborrow; it returns an owned `Option<tr_torrent_metainfo>` (no lifetime tied to the torrent), so the
  autoref ends with the call and carries no protector when `set_metainfo_raw(this, ..)` (:639) runs the chain
  install -> drain -> `onMetadataCompleted` -> finish -> `on_metainfo_completed` -> completeness callback ->
  tr_torrentRemove. On `true` it returns at once; nothing reads `this` after a removal. The warning
  (`tr_logAddWarnTor!((*this), ..)`) and the reset run only on the not-removed path. Statement-scoped `&mut` only.
- `tr_torrentSetMetainfoFromFile(tor: *mut)` (torrent.rs:3388): `&*tor` (has-metadata), `(*tor).use_metainfo_from_file`
  (head, `&mut` ends with the call), `set_metainfo_raw(tor, metainfo.clone())` (:3407) with no reference live, `return
  true` on removal; `(*tor).metadata_download_`, `(*tor).magnet()`, `(*tor).error()` only on the live path. Sound.
- Queued closure (torrent_magnet.rs:756-760): `(*s.get()).torrents_.get(id)` is a place access (`tr_torrents::get(&self)`,
  torrents.rs:64; C6), the null check and the call are as before; no new early return, a missing torrent is skipped
  exactly as on the base. The pointer is the Box root since S5 (C7).
- Remaining protector over the free inside `set_metainfo_finish_(&mut self)` / `on_metainfo_completed(&mut self)`: item
  24, S7 (design; D-19050). Not this stage.

## 2. Order of effects (accepted)
Base vs commit, step by step:
- Item 15: base `on_have_all_metainfo` -> `use_new_metainfo` [checksum, parse, save .torrent, remove .magnet,
  `set_metainfo` (gone -> return true; caller returns)] -> `!ok` warning -> reset. Commit: head returns `None` at
  each of the four upstream `return false` points (:539, :563, :583, :592) -> `ok = false` -> warning -> reset; on
  `Some`, `set_metainfo_raw` (removed -> return) -> `ok = true` -> reset. Same effects, same order, same early exits.
- Item 15b: base `use_metainfo_from_file` [copy (fail -> false), remove .magnet, `set_metainfo` (gone -> true and the
  caller returns true), reset, true] -> error branch -> true. Commit: head [copy, remove .magnet] -> `set_metainfo_raw`
  (removed -> return true) -> reset -> error branch -> true. Identical, including the copy-failure path (head false,
  error set, error branch runs).

## 3. F1 (FIX, code): the removed `set_metainfo` is an upstream function; restore it
- Upstream declares `void set_metainfo(tr_torrent_metainfo tm);` at `upstream/libtransmission/torrent.h:194`, defined
  `torrent.cc:1052`, called at `torrent-magnet.cc:138` and `:244`. The port's `tr_torrent::set_metainfo` (base 457127d7
  torrent.rs:5170-5175, present since 00ab6b0c) is that function's Rust entry; `set_metainfo_install_` /
  `_session_` / `_finish_` / `set_metainfo_raw` are the RW-27 split of its body. D-19050: upstream's function structure
  is kept; dropping functions is the DC units' work. Design row 15 asks for "`&mut` prepare + raw `set_metainfo_raw`",
  not for removing `set_metainfo`. The removal at torrent.rs:5181 (between `set_metainfo_finish_` :5167 and the RW-27
  raw-entry comment :5182) must be reverted.
- A verbatim revert of the base lines (`pub fn set_metainfo(&mut self, tm) -> bool`) would bring back a safe `pub`
  `&mut self` entry whose call may free `self`: UB reachable from safe code, the very form items 15/15b remove and
  D-19050 forbids for entries that may free the torrent. So restore it with the raw receiver (D-19050 form B), at the
  same place:
  ```rust
      // [deviation: torrent.590] RW-19b items 15/15b: upstream's set_metainfo; raw receiver, since the completion it runs
      // may remove (free) the torrent (a completeness callback), so no `&mut tr_torrent` is protected across it
      /// # Safety
      /// `this` must be a live torrent registered in its session, with no reference to it live; the caller is on the
      /// session thread, as upstream.
      // SAFETY: the caller upholds the `# Safety` contract above
      #[must_use]
      pub unsafe fn set_metainfo(this: *mut tr_torrent, tm: tr_torrent_metainfo) -> bool {
          // SAFETY: as the contract; set_metainfo_raw derives only call-scoped references from the pointer
          unsafe { tr_torrent::set_metainfo_raw(this, tm) }
      }
  ```
  and the two callers call it under upstream's name: torrent_magnet.rs:639 `tr_torrent::set_metainfo(this, metainfo)`,
  torrent.rs:3407 `tr_torrent::set_metainfo(tor, metainfo.clone())` (both already inside their blocks: no count change
  there). Text updates: torrent.rs:5138 RW-27 comment ("`set_metainfo` and `set_metainfo_raw` below run them in this
  order; RW-19b items 15/15b: `set_metainfo` takes the raw pointer, its two callers pass it"); :5157 comment back to
  "the drain follows in `set_metainfo` / `set_metainfo_raw`"; the "(`set_metainfo_raw`, raw pointer)" mentions at
  torrent_magnet.rs:402, :418, :524, :602, :637 and torrent.rs:3404 may name `set_metainfo`; note lines 32-35 and 49
  ("Removed `set_metainfo` block (-1)") replaced.
- Count after the fix (count-unsafe.sh, D-685): torrent.rs 176 -> **178** unsafe (SAFETY 171 -> 173): `unsafe fn` +1,
  its block +1 (the commit had netted the removed base block, -1, so vs base 175: +3). Production 1170 -> **1172**
  (+5 vs base 1167, inside the design's +3..+6 band for S6; booked becomes +5). Tests unchanged at 654. TOTAL 1824 ->
  **1826** (SAFETY 1881 -> 1883).
- (Alternative, not recommended: the verbatim safe `&mut self` wrapper gives torrent.rs 177 / production 1171 but
  keeps an unsound safe entry; it would have to be re-opened in S7.)
- Re-run after the fix: `cargo check --workspace --tests`, filter `rw19b_metainfo_completion_order` and `magnet bug86
  rw27`, count-unsafe; G15 needs no change (it calls `on_have_all_metainfo` and `tr_torrentSetMetainfoFromFile`). M15
  stays as is (`set_metainfo_raw` unchanged).

## 4. Unsafe counts and SAFETY texts (accepted for the commit as it stands)
`ci-logs/A95-S6-checks.log`: before TOTAL 1820 (base 1818 + G15's 2), after 1824; torrent_magnet.rs 5 -> 7, torrent.rs
175 -> 176, bug86_regress.rs 26 -> 27, rw18_regress.rs 72 = 72 (G15 present in both); production 1167 -> 1170 (+3,
booked +3 per design rows 15 +3 / 15b +3 shared; D-685 counting, no macro hiding). Every new unsafe has a SAFETY line;
the two `pub unsafe fn` carry a `/// # Safety` contract that names liveness, no live reference and the session thread;
the block texts state the statement-scoped reborrows and the no-read-after-removal rule, which match the code.

## 5. Golden G15 and mutations (accepted)
- G15 (rw18_regress.rs:2075) pins got_metainfo_ before `onMetadataCompleted` (the session metadata callback, "cb"),
  both before the dirty/edited tail (`dirty=false edited=false` in all four probes) and before the download reset
  (`dl=true`), on both paths; end lines pin tail and reset. That is the design's G15 ordering, plus the reset order this
  stage moves. Head-before-install is pinned by `tfile=true mfile=false`. One closure, no unwrap/assert inside, asserts
  on the test thread (C9).
- Calling the completion step (`tr_torrent::on_have_all_metainfo(tor_a)`) inside the closure instead of via the queue:
  acceptable. G15 stores the piece through `metadata_download_.set_metadata_piece`, not `set_metadata_piece_slice`,
  so no queued closure is enqueued and none runs after the snapshot; the queued lookup + call is exercised end to end by
  `rw27_magnet_to_metainfo_trace` (unchanged, passes before and after).
- Mutations (`ci-logs/A95-S6-mutations.log`): M15 (drain below `set_metainfo_session_`) killed by cb/got swap
  (:21-22, :87-88); M15r killed by torrent 1 `dl=false` (:42, :107); M15f by torrent 2 `dl=false` (:63, :126). Each
  fails at the probe-order assert (rw18_regress.rs:2151) for the effect it reorders. 6/6 killed for the right reason.
- Leaks: both torrents are freed by `rw19_stop` (`tr_sessionClose` frees every table torrent), `metainfo`, `tags` and
  the CString are owned locals dropped in the closure, the metadata callback is removed before the closure ends. No
  leaked Box or allocation by inspection. ASan was not run by the worker (batch-level gating); the COORD's after-batch
  ASan run is the evidence, as in S5.
- Tests: before/after 337 passed, 1 ignored, identical name lists (`A95-S6-before.log`, `A95-S6-after.log`).

## 6. Changed test lines and records
- bug86_regress.rs:354 (comment) and :355-356 (SAFETY line + `unsafe` call with the raw `tor`) are listed in the note
  with reasons (API changed). Accepted. Non-blocking: the existing comment at bug86_regress.rs:324-326 still says
  `use_metainfo_from_file (`metadata_download_ = None`)`; the reset now runs in tr_torrentSetMetainfoFromFile. If it is
  updated, it is one more changed test line to list; leaving it is acceptable.
- **F2 (FIX, records).** As in S5 (review F1, now DEVIATIONS.md:2308 on A95-RW), the `torrent.590` row (DEVIATIONS.md:2141)
  describes only the queued signals; this commit reuses the tag for receiver and signature changes that are not direct
  translation (`docs/rulebook/bugs-deviations.md:33`). Append one line, e.g.:
  `CORRECTION torrent.590 | RW-19b S6 (items 15/15b): tr_torrent::on_have_all_metainfo is `pub unsafe fn(this: *mut tr_torrent)`
  and tr_torrentSetMetainfoFromFile is `pub unsafe fn(tor: *mut tr_torrent, ..)`; use_new_metainfo returns the parsed
  metainfo (None = false) and use_metainfo_from_file runs only the file head; their set_metainfo step (raw receiver)
  and metadata_download_ reset run in those two callers on the raw pointer, skipped after a BUG-86 removal; the queued
  completion looks the torrent up by place access (C6); same calls, same order.`
  The note's "No DEVIATIONS row" (note :111) should name this line. DEVIATIONS.md is shared append-only: the COORD may
  append it at landing; no re-stack needed for F2.
- No DECISIONS line expected from the worker.
