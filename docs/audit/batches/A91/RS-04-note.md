# RS-04 note (A91, torrent.rs)

Done (commit 12352620): `tr_torrent__CumulativeCount::reduce` uses `saturating_sub`; `did_files_disappear` uses `unwrap_or_else`; `tr_torrentSetTrackerList` uses `is_some_and`; `is_piece_transfer_allowed` limit check uses `is_some_and`; `torrentCallScript` takes `&[u8]` (callers pass `&Vec<u8>`, coerces, no other file changed).

Review fixes (code-review D1-D8, second commit): `idle_seconds_left`, new-seed file loop and `update_file_path` use `let ... else` / `unwrap_or_else`; `on_verify_done` uses `if let Some(time_started)`; `update_file_path` and `renameTorrentFileString` build the path once and append the suffix; `tr_torrent__CumulativeCount` derives `Default`; dead alias `tr_torrent__Speed` (no user in the workspace) replaced by a `[no-equivalent]` marker. Still skipped: `delete_func` (4629-4639, would leave `//|` lines without Rust). Earlier status of the `is_none()`+`unwrap()` sites: 3536 done in 12352620; 2447-2466, 4825-4830, 6395-6403 NOT done then (map said do), done in the review-fix commit; 4636-4639 skipped.

Skipped (reason in RS-04-map.md): all enums, Option sentinels, Result out-params, slices of raw `(ptr,n)`, S4-S7 helpers and macro merge, mem::take (not in torrent.rs), S11 test helpers (tests outside granted files), hot-spot splits (would reorder `//|` / effects, D-19050; raw-receiver paths RW-19b). Alias `tr_torrent__Speed`: first kept, later replaced by a marker (see review fixes).

Rests (need lines in other files): `&Vec<u8>` to `&[u8]` for `file_subpath`, `webseed`, `name`, `comment`, `creator`, `source`, `errmsg`: callers use `.as_slice()` (str_as_str unstable on `&[u8]`): inout.rs:260, resume.rs:356,694,696, rpcimpl.rs:763,765,799,827 and others; enum types for verify state/ctor mode/priority/limits/completeness: uses in session.rs, rpcimpl.rs, peer_mgr.rs, torrent_ctor.rs.

Unsafe in torrent.rs: 202 before, 202 after (SAFETY 197/197).
Tests: `cargo test -p libtransmission --lib -- torrent move rename resume`: 175 passed before and after, identical name lists. fmt --check clean; cargo check --workspace --all-targets rc=0. No existing test line changed.

## S11 (test DRY): skipped, no test file changed

Located again: `torrent_test.rs` (4 fixture loops, `TorFilenames` at 37), `torrent_queue_test.rs` (fixture loops at 141, 213, 292; `TorFilenames` at 97), `torrents_test.rs` (fixture loops ~347-506; two `Filenames` lists at ~405 and ~469; 51 `expected_log_size += 1`).
All three files are 1:1 ports: every Rust line sits directly under its upstream `//|` line (150 `//|` lines in torrent_test.rs, 500 in the other two). Each copy keeps its own `//|` block (the C++ `std::transform`, `for (auto const& name : TorFilenames)`, the `TorFilenames` / `Filenames` array text, each `++expected_log_size;`). A shared helper, shared list or macro would have to remove or merge those `//|` blocks, or leave `//|` lines with no Rust under them. The rules forbid that, so each extraction was skipped:
- Fixture setup (torrent_test.rs 4x, torrent_queue_test.rs 3x, torrents_test.rs 3x): per-line `//|` interleaving; torrent_test.rs also has `// SAFETY:`-commented `unsafe` in the same blocks, which may not move into a helper (D-685).
- `TorFilenames` / `Filenames` lists: each copy is the Rust line of its own `//|` array text; sharing deletes one.
- `expected_log_size += 1` x51: each is the Rust line of `//|     ++expected_log_size;`; replacing it with a macro would only change the line for no gain.
Changed lines of existing tests: none. Baseline/after test runs not needed (no code change); unsafe count unchanged by construction.

## Skips under D-695 (OWNER ruling)

Items skipped because the change would move or merge `//|` lines. Reason per D-695: the 1:1 line form outranks the rustification.

| item | lines | reason |
|------|-------|--------|
| `delete_func` (the `//\| if (delete_func == nullptr)` block) | 4629-4639 | the 1:1 line form outranks the rustification (D-695) |
| S4 setters helper (`set_dirty` setters) | not numbered (RS-04-map.md) | the 1:1 line form outranks the rustification (D-695) |
| S5 duplicate pairs (`StartNow`, `set_tracker_*`, `set_local_error`/`clear`, `load_*_dir`) | 3345-3390, 6212-6260, 8402-8430 | the 1:1 line form outranks the rustification (D-695) |
| S6 queue move helper (move-up/down block) | not numbered (RS-04-map.md) | the 1:1 line form outranks the rustification (D-695) |
| S7 one log macro | 3153-3193 | the 1:1 line form outranks the rustification (D-695) |
| hot-spot splits (stats, start, activity, renameTorrentFileString, on_tracker_response, recheck_completeness, set_location_in_session_thread, set_download_dir) | various (RS-04-map.md) | the 1:1 line form outranks the rustification (D-695) |
| download-dir fallback (upstream's own if / else-if, `//\|` interleaved) | 4980-4991 | the 1:1 line form outranks the rustification (D-695) |
| S11 test copies: fixture loops and `TorFilenames` in torrent_test.rs | torrent_test.rs 37 and the 4 fixture loops | the 1:1 line form outranks the rustification (D-695) |
| S11 test copies: fixture loops and `TorFilenames` in torrent_queue_test.rs | torrent_queue_test.rs 97, 141, 213, 292 | the 1:1 line form outranks the rustification (D-695) |
| S11 test copies: fixture loops and `Filenames` lists in torrents_test.rs | torrents_test.rs ~347-506, ~405, ~469 | the 1:1 line form outranks the rustification (D-695) |
| S11 test copies: `expected_log_size += 1` | 51 sites (torrents_test.rs) | the 1:1 line form outranks the rustification (D-695) |
## getters (OWNER grant D-647)

Done: `comment`, `creator`, `source`, `errmsg` return `&[u8]`; rpcimpl.rs:763, 765, 827 drop `.as_slice()`. `errmsg` has no caller needing a change.
Rests (getter stays `&Vec<u8>`, workspace would need an ungranted line):
- `name`: torrent.rs:3959 (`tor_ref.name().as_slice()`); the granted resume.rs:696 and rpcimpl.rs:799 stay unchanged.
- `file_subpath`: torrent.rs:7831 (`name.as_slice() == oldpath`) and torrent.rs:7921 (`.clone()` to `Vec<u8>`); granted inout.rs:260, resume.rs:356, 694 stay unchanged.
- `webseed`: rpcimpl.rs:594 `tor.webseed(idx).clone()` would become a no-op reference copy (new clippy `noop_method_call` warning, passes `&[u8]` instead of an owned `Vec`).
Evidence: `cargo check --workspace --all-targets` rc 0; `cargo test -p libtransmission --lib -- torrent move rename resume rpc inout`: 293 passed, 2 ignored before and after, sorted name lists identical (the webseed revert came after the after-run; it only restores the original signature); fmt --check rc 0; clippy on the lib 0 warnings; unsafe torrent.rs 202/197, inout.rs 4/4, rpcimpl.rs 26/26, unchanged. No test line changed.
