# RF5c-1 applied (fixes for the 5c reviews, D-111 (b)-(i); item (a) aliasing is RF5c-2)

Inputs: R5c-1 (+1b), R5c-2 (+2b), R5c-3, R5c-4, R5c-5, R5c-6 (+6b), R5c-7, BF5c "Notes for review". Scope: torrent.rs, parts/torrents_test.cc.01.rs.part, tests/torrent_queue_test.rs, DEVIATIONS.md. No `//|` or `//@` line changed, no test assertion or test logic changed.

## Findings

- R5c-1 1, 2 (torrent.552 tags at the sequential-download emits, untagged): APPLIED (tag + locators). The aliasing itself (R5c-1 3) is (a), RF5c-2.
- R5c-1 4 (placeholder_fpm stack local, cosmetic): APPLIED with R5c-2 2/3, see below. DEV torrent.011 text updated.
- R5c-1b 1 (`unique_lock` raw receiver without tag/row): APPLIED. Tag and new DEV torrent.553 (D-081).
- R5c-2 1 (set_queue_position, emits, aliasing): NOT in this task, (a), RF5c-2.
- R5c-2 2, 3 (placeholder_fpm dangling stack pointer): APPLIED. `placeholder_fpm` is now a `Box` moved into the new field `placeholder_fpm_` (torrent.011 tag at the field); `files_wanted_`/`file_priorities_` start with its pointer. Null is not possible (the constructors read `file_count()`). The pointer is taken before the Box move and is only read inside the struct literal before the move; the reassignment after construction is unchanged.
- R5c-2 4 (c_str getters, D-106(b)): APPLIED. NUL-terminated copies with `[deviation: torrent.352]`: `error_c_` (refreshed in `stats()`), `file_subpath_c_` (one per file; refreshed in `new`, `set_metainfo`, `set_file_subpath`), `comment_c_`, `creator_c_`, `source_c_` (refreshed in `new`, `set_metainfo`). `name` stays `name_c_` (torrent.550). The `[gap:]` tags are gone.
- R5c-2 5 (SAFETY on the torrents_test part): APPLIED. 12 `// SAFETY:` lines (the `walk` loop already had one).
- R5c-2b C1 (host rustfmt): not a finding (D-111(h)), no change.
- R5c-2b 3 (cosmetic, range layout): not applied, see "Not applied".
- R5c-3 1 (`seed_ratio_` f32): REJECTED by D-111(c), no change.
- R5c-3 5 (`TR_IF_WIN32` resolved): APPLIED. `TR_IF_WIN32!(b"\\", b"/")` (existing macro, rule form, no DEV row).
- R5c-3 6 (stale `name_c_` texts): APPLIED. torrent.201 tag text and DEV torrent.201 row text now say the field is in `struct tr_torrent` (torrent.550).
- R5c-3 C3 and R5c-4 5 (`{}` return sites without tags, torrent.357): APPLIED. Every `tr_return_val_if_fail!` with a value carries the torrent.357 tag (29 sites; the bool site at 7576 stays torrent.502). Done modules have no precedent (grep: no other module uses the macro), so the "every site carries the tag" branch of D-111(f) is taken. Locators of torrent.357 regenerated.
- R5c-4 1 (c_str getters): APPLIED, see R5c-2 4.
- R5c-4 2 (`tr_torrentPeersFree` null): APPLIED. Early return for a null `peer_stats` (D-093(a), no DEV row, D-111(d)).
- R5c-4 3 (`int volatile*` stores): APPLIED. `std::ptr::write_volatile` at the three stores (set_location, set_location_in_session_thread, the done/error store). DEV torrent.554 with three tags (D-111(e)). No loads of `setme_state` exist in the port.
- R5c-4 4 (`&tr_torrent::on_tracker_response` as boxed closure, untagged): APPLIED. Tag and DEV torrent.556: callbacks-statics.md has no form for a member pointer, so a DEV row is used (D-111(f)).
- R5c-4 6 (announcer callback body aliasing): NOT in this task, (a), RF5c-2. Only the tag/DEV row (556) is added here.
- R5c-4 7 (cosmetic): APPLIED for the safe-call SAFETY line (4495) and the two doubled SAFETY lines (download_dir, incomplete_dir). NOT applied for "5152, 5178 SAFETY placement": the `// SAFETY:` line already sits directly above the `unsafe` expression, after the `//|` mirror lines, which is the precedent placement; no change.
- R5c-5 1, 2 (`on_verify_done` callback, `on_piece_checked`): NOT in this task, (a), RF5c-2.
- R5c-5 3 (duplicate comment in save_resume_file): APPLIED.
- R5c-5 4 (duplicate SAFETY on the bformat log site): APPLIED (the first SAFETY line, for a safe macro argument, removed; the one above the `unsafe` kept).
- R5c-5 5 (`fmt_runtime` with bare `b"..."`): APPLIED (`__!(b"...")`, as the sibling site).
- R5c-5 6 (`_ => {}`): APPLIED as the comment branch: the tracker event `Type` is a u8 newtype, so the match is not exhaustive in Rust and the arm stays, with a comment.
- R5c-5 layout (6661-6794, column-0 bodies and nested bare blocks): NOT applied. These are the translator's mirror layout for upstream braces; re-indenting is behaviour-neutral but touches about 40 lines with no finding of wrong behaviour. Left for the VR5c pass if it still counts.
- R5c-6 1 (rename szold/sznew c_str): APPLIED as a withdrawal with evidence. `szold`/`sznew` are `tr_pathbuf` = `tr_strbuf<u8, 4096>`, which keeps its NUL (tr_strbuf.rs:627), so `c_str()` is already NUL-terminated; no copy needed. DEV torrent.501 is WITHDRAWN and a CORRECTION row added. The same holds for the info hash (`tr_sha1_string`, a tr_strbuf): the hash_string gap tag is removed (torrent.352 CORRECTION).
- R5c-6 2 (`file_subpath` copy in renameTorrentFileString): APPLIED. Tag and DEV torrent.555.
- R5c-6 2 COORD (torrent.552 at 6918): aliasing, (a), RF5c-2.
- R5c-6b 1 (rename stale `this`): NOT in this task, (a), RF5c-2.
- R5c-6b 2 (copy at 7267): APPLIED, see above.
- R5c-7 (cosmetic, `let _ = tr_file_read`): APPLIED as a comment only. The result is still not asserted, as before, so no test assertion or logic changed.
- R5c-1b 1 / R5c-3 5 / R5c-4 4 / R5c-6b 2: covered above.
- BF5c note 1 (c_str gaps): APPLIED, see R5c-2 4 and R5c-6 1.
- BF5c note 2 (torrent.552 tags at 1531/1564): tags added; the aliasing is (a).

## New DEV rows and rewritten rows (DEVIATIONS.md)

- torrent.011 rewritten (new field `placeholder_fpm_`, locators 351, 2811).
- torrent.201 text (field is in struct, torrent.550); locator 3128.
- torrent.352 rewritten (copies: error_c_, file_subpath_c_, comment_c_, creator_c_, source_c_; info hash and szold/sznew are not copies); locators regenerated.
- torrent.357 rewritten (all 29 value sites); locators regenerated.
- torrent.501 WITHDRAWN, CORRECTION row added.
- torrent.550 text (other copies are torrent.352); locators regenerated.
- torrent.552 locators regenerated (1539, 1573 added).
- New: torrent.553 (unique_lock, D-081), torrent.554 (volatile stores, D-111(e)), torrent.555 (file_subpath copy), torrent.556 (announcer member-pointer closure).
- All other torrent.rs rows: locators regenerated by tag search (same as the difflib mapping, checked).

## Evidence

- Tag/locator check: `python3 -I .../scratchpad/tools/devcheck.py . torrent resume session`: checked 114, bad 2. The two mismatches are pre-existing and in files this task did not touch (session_id.005 at session_id.rs 288; torrents.001 at stubs/torrents.rs, file absent). 0 new mismatches.
- `target/host/debug/line-check --upstream upstream crates/libtransmission/src/torrent.rs`: OK (2 sections, 4171 lines).
- CI under the D-064 lock: `scripts/dev.sh timeout 3000 bash /w/scripts/ci-inner.sh` prints `CI PASSED` (ci-logs/ci-run-p2w5-RF5c-1.log). unsafe 2981 / SAFETY 2972 in the CI count (no torrent.rs row missing).
- cargo test totals (sum of all `test result` lines in the CI log): 571 passed / 0 failed / 9 ignored.

## Notes for the RF5c-2 and VR5c

- The `placeholder_ptr` pointer is derived before the Box move (the Box is moved into the struct literal after the two pointers were copied); the pointer is only read inside the literal, before the move, and is overwritten after construction. Put on the Miri list if D-106(a) style items are collected.
- The `&mut` aliasing items (a) (R5c-1 3, R5c-2 1/2, R5c-3 2-4, R5c-4 6, R5c-5 1/2, R5c-6 2, R5c-6b 1) are untouched.
