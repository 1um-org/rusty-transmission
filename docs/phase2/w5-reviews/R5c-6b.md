# R5c-6b review: torrent.rs 6896-7825 line-by-line (torrent.cc 2201-2718)

Depth: full line-by-line. All 930 rs lines (6896-7825) and all 518 upstream lines (2201-2718) read in order, every function compared statement by statement. No sampling. Checked: names, `as` casts (R4.18 rule 5), conditions, early returns, log calls, errno save/restore, asserts, SAFETY notes, DEV tags and locators, `&mut` aliasing.

Verdict: **reject** (2 rule-violation, 0 wrong-behaviour, 0 cosmetic) plus COORD items.

## Findings

1. `torrent.rs:7359` / `7426` — aliasing rule (D-070..D-072, D-108(a)) — `rename_path_in_session_thread` takes `let this = self as *mut tr_torrent;` at 7359, then writes through `self` (`self.set_name(newname)` at 7400, `self.mark_edited()` / `self.set_dirty(true)` at 7405/7407, `self.mark_changed()` at 7415), then passes the stale `this` to the rename callback at 7426. Under the borrow model a write through `&mut self` invalidates a raw pointer derived before it, so the callback receives an invalidated pointer. Fix: take `self as *mut tr_torrent` again at the callback call site (after the last `self` use), or pass `self` through a fresh raw pointer derived after 7415. Severity: rule-violation (latent UB, observable if the callback uses the pointer).

2. `torrent.rs:7267` — "every non-rule change has a DEV" — `renameTorrentFileString` copies `tor->file_subpath(file_index)` (upstream `std::string_view{...}`, a view) into an owned `Vec<u8>` via `.clone()`. The copy is not tagged and has no DEV row in DEVIATIONS.md. Behaviour is the same (the copy is read only before `set_file_subpath`), so the fix is either a DEV row (`compile`, borrow of `tor` vs `set_file_subpath`) or a `&[u8]` view with a raw-pointer read. Severity: rule-violation.

## Checked and accepted (no finding)

- `on_piece_failed`, `on_block_received`, `tr_torrentFindFile(ToBuf)`, `set_download_dir`, `refresh_current_dir`, `renameArgsAreValid`, `renameFindAffectedFiles`, `renamePath`, `renameTorrentFileString` (bformat sites carry torrent.450), `rename_path`, `tr_torrentRenamePath`, `tr_torrentSetFilePriorities`, `tr_torrentHasMetadata` (torrent.502), `mark_edited`, `mark_changed`, `ensure_piece_is_checked`, all `ResumeHelper` methods (`load_checked_pieces` carries torrent.503).
- `n_files as tr_file_index_t` and similar casts conform to R4.18 rule 5.
- `set_local_error_if_files_disappeared(self, None)` matches the upstream default `{}`.
- DEV locators: torrent.450 (6905, 7286/7310/7318 comment lines), torrent.500 (7348), torrent.501 (7425, gap D-106(b)), torrent.502 (7525), torrent.503 (7602), torrent.552 (6917) all point at the tag lines.

## COORD

- `torrent.rs:6918` (torrent.552): `on_piece_failed` emits `got_bad_piece_` with a raw `this` pointer while `&mut self` is live. Aliasing is acceptable only if every observer uses that pointer and does not hold a `&mut` alias of the torrent. Needs a check of the `got_bad_piece_` observers (outside this range).
- `torrent.rs:7457`: `rename_path` calls `(*self.session).run_in_session_thread(...)`, which resolves to the forward stub in `crates/libtransmission/src/stubs/session.rs` (`run_in_session_thread` signature, with `unimplemented!` elsewhere in the file). Confirm the real session implementation is the one linked for this build.
