# RS-04 map (torrent.rs, A91), line numbers on port 34b6d4e3

Rule basis: module is on the 1:1 `//|` mapping (D-19050); R3 lines 505-575 and `.bandwidth()` callers are reserved; raw receivers untouched (RW-19b, D-19045).

| Item | Lines | Decision |
|---|---|---|
| `is_none()` + `unwrap()` pairs to `let ... else` / `get_or_insert` / `Option` combinators | 2447-2466 (idle_seconds_left), 4636-4639 (delete_func), 4825-4830 (find loop), 6395-6400 (update_file_path), 3536 | status: 3536 done (12352620); 2447-2466, 4825-4830, 6395-6400 not done at first, done in review-fix commit; 4636-4639 (delete_func) skipped: leaves `//|` lines without Rust |
| `reduce` underflow guard to `saturating_sub` | 236-238 | done (12352620) |
| `&Vec<u8>` returns to `&[u8]` | 1051, 1121, 1155, 1295, 1305, 1315, 2225, 3903 | do only if the workspace compiles with no line changed outside torrent.rs; else rest |
| enums (verify state, ctor mode, priority, idle/ratio limits, completeness) | torrent.rs fields and `tr_stat`/RPC use them | skip: every use crosses into session.rs, rpcimpl.rs, peer_mgr.rs, torrent_ctor.rs (rests) |
| Option sentinels / Result out-params | `tr_error` out-params, `tr_torrentGetSeedRatioBytes`, `renamePath` | skip: public signatures with callers in other files or raw-receiver paths (rests) |
| slices for `(ptr, n)` pairs | `set_files_wanted*`, `set_file_priorities`, `load_checked_pieces`, `signal_files` | skip: raw pointer parameters of raw-receiver entry points, callers elsewhere |
| S6 queue move helper | move-up/down block | skip: mirror loops sit between `//|` lines of upstream's own duplicated functions; merging reorders `//|` |
| S7 one log macro | 3153-3193 | skip: one `#define` per macro, merging moves `//|` lines; `#[macro_export]` names are used elsewhere |
| S4 setters helper | `set_dirty` setters | skip: each setter body is one `//|` block with its own upstream structure |
| S5 duplicate pairs (`StartNow`, `set_tracker_*`, `set_local_error`/`clear`, `load_*_dir`) | 3345-3390, 6212-6260, 8402-8430 | skip: would collapse `//|` blocks |
| `mem::take` | no swap-with-default in torrent.rs (those are torrent_ctor.rs) | n/a |
| test fixture helpers S11 | tests live in tests/ and src/tests, not torrent.rs | skip: outside granted files |
| hot-spot splits (stats, start, activity, renameTorrentFileString, on_tracker_response, recheck_completeness, set_location_in_session_thread, set_download_dir) | various | skip: split reorders `//|` / effects (D-19050); several are raw-receiver paths |
| dead alias `tr_torrent__Speed` | 119 | done in review-fix commit: Rust line replaced by a `[no-equivalent]` marker, `//|` line kept |
