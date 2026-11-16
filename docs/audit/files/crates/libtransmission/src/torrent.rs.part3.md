# crates/libtransmission/src/torrent.rs lines 2567-3982
lines: 1416 | unsafe: 62

## BUG?
- crates/libtransmission/src/torrent.rs:3296 — `tor.cast_mut()` turns a `*const` into `*mut` to call `size_when_done(&mut self)` (torrent.rs:681), so it writes through a pointer derived from a shared borrow; the "read only" SAFETY note is unproven if that method updates its cache.
- crates/libtransmission/src/torrent.rs:3632 — `if i < n` is always true inside the loop, so a trailing comma follows the last tracker; a faithful copy of the always-true check in upstream (comment at 3630).
- crates/libtransmission/src/torrent.rs:3861,3884,3968 — `shim::slice_from_raw_parts(torrents_in, torrent_count)` has no count guard; a null `torrents_in` with count 0 is legal C++ (`vector(p, p+0)`) but UB for `slice::from_raw_parts` if the shim wraps it (3927 is guarded at 3923).
- crates/libtransmission/src/torrent.rs:3665 — `torrent_dir.data() as *mut c_char` lets `tr_sys_path_native_separators` rewrite the buffer through a cast; if `data()` takes `&self`, that write is UB (signature not verified).
- crates/libtransmission/src/torrent.rs:3864,3865,3887,3888,3930,3931,3971,3972 — safe sort closures call `CompareQueuePosition.operator_call` on raw `*mut tr_torrent`; if that dereferences, the safe sort helpers are unsound (not verified).
- crates/libtransmission/src/torrent.rs:3156 — `session` is dereferenced with no null check (upstream line 3154 has the same gap), unlike the sibling functions at 3165 and 3181.
- crates/libtransmission/src/torrent.rs:3194,3204 — `tr_torrentSetMetainfoFromFile` null-checks neither `tor` nor `metainfo` before `tr_torrentHasMetadata(tor)` and `&*metainfo`; forming `&*metainfo` from null is UB even if unused.
- crates/libtransmission/src/torrent.rs:2799,2807 — `files_wanted_` is initialized against `fpm_` (upstream 2679-2681 `files_wanted_{ &fpm_ }`) in the same struct with no pinning, so a move would leave the stored pointers dangling (lifetime hazard, verify construction).
- crates/libtransmission/src/torrent.rs:3349,3381,3446,3473,3528,3555 — `&mut *tor` is held across setters (set_speed_limit, set_seed_ratio_mode, set_seed_ratio, set_idle_limit_mode, set_idle_limit_minutes) that may fire session callbacks re-entering the torrent; the D-111(a) approach at 3769 avoids this, these do not (verify callbacks).
- crates/libtransmission/src/torrent.rs:3490,3476 — ratio is stored as f32 (field at 2829), so setting 1.1 and reading back gives 1.100000023841858; faithful to upstream `float seed_ratio_` but a logic flaw.

## UNSAFE
- crates/libtransmission/src/torrent.rs:3349,3366,3381,3395,3408,3431,3446,3460,3473,3487,3501,3528,3542,3555,3569 — FFI-required — C-ABI entry derefs of `tor` after `tr_isTorrent`/`tr_return_*` null checks; could only be consolidated into one helper.
- crates/libtransmission/src/torrent.rs:2857,3135,3147,3156,3173,3185 — FFI-required — C-ABI entry derefs of `tor`/`session`/`metainfo` (3156 has no null check).
- crates/libtransmission/src/torrent.rs:3204,3217,3511,3840,3852 — FFI-required — C out-param writes and calls through `*mut tr_torrent` from the C API.
- crates/libtransmission/src/torrent.rs:3861,3884,3927,3968 — FFI-required — builds a Vec from a C array of torrent pointers.
- crates/libtransmission/src/torrent.rs:3242,3245,3260,3266 — removable-with-refactor (make private `did_files_disappear` and `set_local_error_if_files_disappeared` take `&mut tr_torrent`; their callers at 4135, 4880, 7179 pass `self`) — private helper deref of raw pointer, and 3260/3266 deref twice.
- crates/libtransmission/src/torrent.rs:3289,3292,3296,3305,3314,3320 — removable-with-refactor (private seed-ratio helper takes `&tr_torrent` and returns `Option<(u64, u64)>`) — the `cast_mut` at 3296 is the unsound one.
- crates/libtransmission/src/torrent.rs:3628 — removable-with-refactor (iterate the Rust tracker list instead of the C `tr_torrentTracker` view with `cstr_to_sv`) — reads a NUL-terminated C string from a view.
- crates/libtransmission/src/torrent.rs:3657,3748,3755 — removable-with-refactor (private `torrentCallScript` and `callScriptIfEnabled` take `&tr_torrent`) — raw deref in private helpers.
- crates/libtransmission/src/torrent.rs:3771,3775,3787,3791,3794,3801,3805,3810,3813,3816,3824 — removable-with-refactor (take `&mut self`; blocked by re-entrancy from session callbacks, so needs D-111(a) rework) — `pub unsafe fn` taking raw `this`.
- crates/libtransmission/src/torrent.rs:3873,3900,3904,3936,3944,3948,3980 — removable-with-refactor (iterate over a safe wrapper of the torrent list instead of per-element raw derefs in each loop) — repeated per-element derefs.

## RUSTIFY
- crates/libtransmission/src/torrent.rs:3201,3207 — `tr_error` out-param plus `error.operator_bool()` check; return `Result` as `tr_spawn_async` already does at 3722.
- crates/libtransmission/src/torrent.rs:3279,3335 — `setme_left`/`setme_goal` out-params and `&mut bytes_left` with a null sentinel; return `Option<(u64, u64)>` internally.
- crates/libtransmission/src/torrent.rs:3496,3508,3511 — `ratio: *mut f64` out-param with `is_null()` and `val.unwrap()`; use `if let` and keep the out-param only at the C boundary.
- crates/libtransmission/src/torrent.rs:3242 — `if has.is_some() { unwrap() } else {...}`; use `unwrap_or_else`.
- crates/libtransmission/src/torrent.rs:3587,3593,3595,3597,3602 — C++ index while-loop with comma push; use iterator and join.
- crates/libtransmission/src/torrent.rs:3617,3623,3625,3638 — C-style `for i < n` index loop; use `(0..n).map(...)` and join.
- crates/libtransmission/src/torrent.rs:3648 — `script: &Vec<u8>` parameter; take `&[u8]`.
- crates/libtransmission/src/torrent.rs:3719,3722,3723 — `let mut error = tr_error::new();` placeholder overwritten in `if let Err(e)`; bind `e` directly.
- crates/libtransmission/src/torrent.rs:3022,3043 — `if $expr {} else {...}` in the return macros; `if !($expr) {...}` is clearer.
- crates/libtransmission/src/torrent.rs:3863,3886,3929,3970 — `sort_unstable_by` with the C++ functor called twice per comparison; `sort_by_key` with `Reverse` for MoveTop and MoveDown.
- crates/libtransmission/src/torrent.rs:3227,3245,3271,3325,3516,3611,3642 — explicit `return x;` as the final statement; use tail expressions.
- crates/libtransmission/src/torrent.rs:2786,2787,2788 — C-style raw back-pointers (`session`, `torrent_announcer`, `swarm`) in the Rust struct; FFI-facing, consider typed references or ids.
- crates/libtransmission/src/torrent.rs:2771,2772,2773,2774,2775,2776,2777,2778,2779,2780,2781,2782 — observer payloads carry `*mut tr_torrent` as a tuple element; pass an id or `&Self` instead.
- crates/libtransmission/src/torrent.rs:2789 — `lpdAnnounceAt` is a non-snake-case field name kept from C++.

## DRY / YAGNI / KISS
- crates/libtransmission/src/torrent.rs:2864,2872,2880,2888,2896,2904 — six near-identical `tr_logAddXxxTor` macros; collapse into one parameterized by level.
- crates/libtransmission/src/torrent.rs:2811,2813,2814,2815,2816,2817 — six NUL-terminated `CStrTemp` caches duplicate owned strings and must be refreshed by hand (comment at 2812).
- crates/libtransmission/src/torrent.rs:2819 — `placeholder_fpm_` exists only as an initial target for `files_wanted_`/`file_priorities_`; YAGNI if the initialization can be done in place.
- crates/libtransmission/src/torrent.rs:3020,3041 — `tr_return_if_fail!` duplicates `tr_return_val_if_fail!`; define the first in terms of the second.
- crates/libtransmission/src/torrent.rs:3056,3070 — `set_tracker_warning` and `set_tracker_error` are identical except for `error_type_`.
- crates/libtransmission/src/torrent.rs:3085,3099 — `set_local_error` and `clear` repeat the same three-field reset.
- crates/libtransmission/src/torrent.rs:3113,3115 — nested `if` in `clear_if_tracker`; `matches!` expresses it in one line.
- crates/libtransmission/src/torrent.rs:3861,3863,3884,3886,3927,3929,3968,3970 — four copies of the raw-slice copy prologue and two copies of the comparator closure (duplicated per direction); one helper covers all four.
- crates/libtransmission/src/torrent.rs:3898,3942,3900,3944 — MoveUp and MoveDown loops are structurally identical and carry leftover C++ bare `{ }` blocks.
- crates/libtransmission/src/torrent.rs:3239,3279,3331,3617,3587,3648,3742,3768 — TEST-ONLY: none; each private helper here (did_files_disappear, tr_torrentGetSeedRatioBytes, build_labels_string, buildTrackersString, torrentCallScript, callScriptIfEnabled, stop_if_seed_limit_reached) has a non-test caller.

## COMPLEXITY
- crates/libtransmission/src/torrent.rs:3771 — `stop_if_seed_limit_reached`: about 7 branches, nesting depth 3 (3-condition guard, if/else-if, inner if, final if).
- crates/libtransmission/src/torrent.rs:3279 — `tr_torrentGetSeedRatioBytes`: about 5 branches (two null checks, `if let`, ternary), nesting depth 3.
- crates/libtransmission/src/torrent.rs:3881,3921 — `tr_torrentsQueueMoveUp` and `tr_torrentsQueueMoveDown`: loop with nested if/else inside a bare block, about 3 branches, depth 3.

## REWRITE?
no — the chunk is mostly thin C-ABI wrappers; the fixes are local (out-params to Option, C loops to iterators, comparator and prologue dedupe, null guards).
