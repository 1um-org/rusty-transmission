# RS-04 code review (A91, torrent.rs), reviewer for COORD 102

Scope: `git diff 34b6d4e3..HEAD -- crates/` (commit 12352620, torrent.rs, 6 lines changed), RS-04-map.md, RS-04-note.md. Line numbers are on A91-RS04 HEAD.
Read-only review: no cargo, no docker.

## Verdict

Code: PASS. All 5 edits are behaviour-identical, no `//|` line moved, no `unsafe` added, removed or moved.
Skip decisions: PARTIAL. 8 items were skipped (or listed as "do" and then not done) that fit inside torrent.rs without moving a `//|` line, changing a raw receiver or ownership, or editing another file. They are listed below.

## (1) The 5 edits

| Line | Old | New | Finding |
|---|---|---|---|
| 238 `CumulativeCount::reduce` | `if cur_ >= count { cur_.wrapping_sub(count) } else { 0 }` | `cur_.saturating_sub(count)` | Identical for u64: the wrap never happens in the taken branch, and the else branch is the saturated 0. |
| 2488 `is_piece_transfer_allowed` | `limit.is_some() && limit.as_ref().unwrap().is_zero()` | `limit.as_ref().is_some_and(\|l\| l.is_zero())` | Identical, short-circuit kept. `limit` is not consumed. |
| 3536 `did_files_disappear` | `if x.is_some() { x.unwrap() } else { tor.has_any_local_data() }` | `x.unwrap_or_else(\|\| tor.has_any_local_data())` | Identical. The closure is lazy, so `has_any_local_data()` runs only on `None`, as before. |
| 3903 / 3924 `torrentCallScript` | `script: &Vec<u8>`, `[script.as_slice()]` | `script: &[u8]`, `[script]` | Identical. The one caller (4007, `session_ref().script(type)`, a `&Vec<u8>`) coerces by deref, unchanged. `is_empty()` is the same on the slice. |
| 7356 `tr_torrentSetTrackerList` | `text.is_some() && tor.set_announce_list__2(text.unwrap().to_bytes())` | `text.is_some_and(\|text\| tor.set_announce_list__2(text.to_bytes()))` | Identical. `Option<&CStr>` is Copy, and the setter runs only on `Some`. |

`//|` check: every changed line is a Rust line, and the `//|` text and order in the hunks is byte-identical. Unsafe: none of the hunks touches an `unsafe` token. The pre-existing `unsafe { &*tor }` at 3912 on a `&tr_torrent` is unchanged and out of scope. The note's 202/202 count agrees.

Must-fix (documentation only, code is fine):
- M1. RS-04-map.md marks the `is_none()`+`unwrap()` sites 2447-2466, 4636-4639, 4825-4830 and 6395-6400 as "do". The commit does none of them, and the note neither lists them as done nor gives a skip reason. Either do them (D1-D3 below) or record why they were skipped.
- M2. RS-04-note.md names the function at 7356 `tr_torrentSetAnnounceList`. It is `tr_torrentSetTrackerList`. The phrase "`Speed`-like `CumulativeCount::reduce`" is also wrong: it is `tr_torrent__CumulativeCount::reduce`.

## (2) Skip decisions

Plan rule (PLAN-units-rustify-dc.md header): a simplification that would reorder `//|` lines is skipped, or the module is declared rewritten. These skips are correct: the enums, `Result` out-params, `(ptr, n)` slices (all cross files or raw-receiver entry points), S4/S5/S6/S7 (each merges `//|` blocks), the hot-spot splits, S11 (tests outside the granted file, 1:1 `//|` mirrors), the `&Vec<u8>` getter rests (callers in other files), the download-dir fallback at 4980-4991 (upstream's own if/else-if, `//|` interleaved), and `verify_progress_` -1.0 (a pub field read by `tests/c30_tor_regress.rs`). `mem::take` is n/a: torrent.rs has no swap-with-default, and the `verify_done_callback_` uses `.take()` already (2859).

### Doable inside torrent.rs (8)

Each item below changes Rust lines only, keeps every `//|` line where it is, touches no raw receiver, ownership or `unsafe`, and edits no other file.

- D1. `idle_seconds_left`, 2447-2466 (internal Option sentinel; the map said "do").
  - 2447 becomes `let Some(idle_limit_minutes) = idle_limit_minutes else {`, and its `}` becomes `};`.
  - 2457 becomes `let Some(idle_seconds) = idle_seconds else {`, and its `}` becomes `};`.
  - 2464 becomes `let idle_limit_seconds = (idle_limit_minutes as usize).wrapping_mul(60);`.
  - 2466 becomes `return Some(idle_limit_seconds.saturating_sub(idle_seconds));`.

  This is the same as the old guard, the same reasoning as the `reduce` edit.
- D2. New-seed file loop, 4825-4830 (the map said "do"). 4825 becomes `let Some(found) = found else {`, its `}` becomes `};`, and line 4830 (`let found = found.unwrap();`, a Rust-only line with no `//|` above it) is deleted.
- D3. `update_file_path`, 6395-6403 (the map said "do"). 6395 becomes `let Some(found) = found else {`, its `}` becomes `};`, and 6400 `let found = found.unwrap();` is deleted. Line 6403 `match has_file { Some(h) => h, None => self.has_file(file) }` becomes `has_file.unwrap_or_else(|| self.has_file(file))`, the same form as the landed 3536 edit.
- D4. `VerifyMediator::on_verify_done`, 6530/6534. 6530 becomes `if let Some(time_started) = self.time_started_ {`, and 6534 becomes `let duration_secs = tr_time() - time_started;`. `time_started_` is a Copy field that nothing in between writes, so reading it at the `if` gives the same value.
- D5. S10 path building, `update_file_path` 6409-6414 (all Rust lines sit below the three `//|` ternary lines). The 5-line if/else becomes:

  ```
  let mut newpath = tr_pathbuf::from_parts(&[found.base(), b"/", self.file_subpath(file)]);
  if needs_suffix { newpath.append(tr_torrent_files::PartialFileSuffix); }
  ```

  The bytes are the same and `file_subpath` is still called once.
- D6. S10 path building, `renameTorrentFileString` 7885. The same edit:

  ```
  let mut tgt = tr_pathbuf::from_parts(&[parent, b"/", newname]);
  if tr_strv_ends_with(src.sv(), tr_torrent_files::PartialFileSuffix) { tgt.append(tr_torrent_files::PartialFileSuffix); }
  ```

  The ends_with check is evaluated once, on the same `src`, as before.
- D7. S8 dead alias, 119. `pub type tr_torrent__Speed = Speed;` has no reference in the workspace (grep over crates/). The review (`torrent.md` S8 and :299) classes it as not public API. Replace the line in place with `// [no-equivalent: alias unused; Speed is used directly]`, the marker form already used in peer_io.rs:1350. The `//| using Speed = ...` line stays where it is, with a marker under it, so no `//|` line moves. The skip reason "it is the Rust line of an upstream using" does not hold: the plan's YAGNI rule allows deleting non-public dead code, and the marker keeps the 1:1 mapping.
- D8. S8 `new()` duplicates `Default`, `tr_torrent__CumulativeCount` 260-276 (no `//|` lines in the range). Add `#[derive(Default)]` to the struct and delete the hand-written `impl Default` (272-276). `new()` stays for the 3 callers at 379-381. The u64 zeros are identical. For `tr_torrent__Error` and `SimpleSmoothedSpeed`, a derive only fits if `tr_stat_errtype`/`Speed` implement `Default` with the same zero value. Check that before doing them, or leave them.

Not counted (borderline): `delete_func` 4629-4639. `let delete_func = delete_func.unwrap_or(start_stop_helpers::removeTorrentFile);` would drop the `if` and brace Rust lines under `//| if (delete_func == nullptr)` / `{` / `}`, leaving those `//|` lines without Rust. That stays a skip unless the COORD accepts empty `//|` blocks. `tr_torrentNew` 5333 `ctor.unwrap()` after `TR_ASSERT!` is a correct skip, because a `let ... else` there would change panic into return.
