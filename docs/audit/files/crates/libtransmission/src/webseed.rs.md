# crates/libtransmission/src/webseed.rs
lines: 1272 | unsafe: 91

## BUG?
- crates/libtransmission/src/webseed.rs:1010,1014 — the session-thread closure captures the raw `webseed` pointer (993-994) and derefs it after checking only that the torrent exists (1005-1006), never that the task is alive or the webseed is still registered, so a webseed destroyed while its torrent lives is a use-after-free.
- crates/libtransmission/src/webseed.rs:976,997-1001 — `block_buf` is leaked if `run_in_session_thread` never runs the closure, because its only owner is the closure's `Box::from_raw`.
- crates/libtransmission/src/webseed.rs:449,457 — `tor` is stored as a raw pointer from `tor_in`, then `tor_in.bandwidth()` (torrent.rs:492, `&mut self`) reborrows mutably, which under Stacked Borrows invalidates `tor` before the later derefs at 656, 689, 765, 795 (UB under Miri); the raw `tor` also outlives the `&mut` passed to `create` (1262-1269).
- crates/libtransmission/src/webseed.rs:263-265 — `wrapping_sub` on `n_tasks_` hides a double `task_finished`: with TR_ASSERT compiled out the count wraps to usize::MAX, and `slots_available` (300) then returns 0 forever, stalling the webseed.
- crates/libtransmission/src/webseed.rs:1065 — `n_bytes as u32` truncates the usize chunk length; this matches the C++ `uint32_t` parameter and only matters above 4 GiB.
- crates/libtransmission/src/webseed.rs:174-176 — `end.wrapping_sub(1)` on an empty span wraps to usize::MAX and is passed to `block_loc`, masking a precondition that should be asserted.
- crates/libtransmission/src/webseed.rs:1205,1208,1231 — `wrapping_sub` on byte deltas hides underflow; if `file_offset` exceeds the file size or `downloaded_loc.byte` exceeds `end_byte_`, `min()` silently picks the other bound, and `this_chunk == 0` yields an inverted range end, guarded only by TR_ASSERT at 1212.
- crates/libtransmission/src/webseed.rs:603-608 — `stop()` clears `tasks` without freeing them, so ownership passes to the fetch callback (1086-1089) and a task whose fetch never completes leaks (same as upstream `tasks.clear()`).

## UNSAFE
- crates/libtransmission/src/webseed.rs:463,468,472,477,480,489 — removable-with-refactor (build the Box first and register the idle timer after construction, dropping the into_raw/from_raw round trip and the captured raw self pointer) — the timer closure only captures `this` because it is created before the object is boxed.
- crates/libtransmission/src/webseed.rs:572 — removable-with-refactor (have `tr_urlParse` return owned host bytes or an offset range instead of a raw host pointer) — reads a raw pointer into `base_url`.
- crates/libtransmission/src/webseed.rs:605 — removable-with-refactor (keep tasks as owned boxes or slab indices with a safe dead flag instead of raw task pointers) — writes through a raw task pointer in `stop()`.
- crates/libtransmission/src/webseed.rs:630,635,638,641,644 — removable-with-refactor (take `&mut self` and return events for the caller to publish, so `got_piece_data` needs no raw `this`) — raw-pointer reentrancy guard D-075(e) because `publish` can re-enter the object.
- crates/libtransmission/src/webseed.rs:654,656,665,668,677 — removable-with-refactor (same reentrancy refactor as `got_piece_data`) — raw `this` and raw `tor` derefs in `on_rejection`.
- crates/libtransmission/src/webseed.rs:687,689,693,704,707,710,713,716,720,723,726 — removable-with-refactor (iterate the caller's span slice safely and own tasks in a container rather than through `Box::into_raw`) — manual pointer walk plus raw task ownership in `request_blocks`.
- crates/libtransmission/src/webseed.rs:738,742,750,765,775 — removable-with-refactor (same reentrancy refactor; taking `&mut self` would also remove the raw `dyn` cast at 765) — raw self pointer handed to peer-mgr and back.
- crates/libtransmission/src/webseed.rs:795 — removable-with-refactor (pass the torrent by reference into `max_available_reqs`, or look it up by id) — derefs the stored raw torrent pointer.
- crates/libtransmission/src/webseed.rs:823,827,830 — removable-with-refactor (replace the callback fn pointer plus `void*` userdata with a boxed closure or trait object) — invokes a raw-pointer callback with a raw self pointer.
- crates/libtransmission/src/webseed.rs:920 — removable-with-refactor (drop the unsafe wrapper once `request_blocks` is safe) — safe trait method forwarding to an unsafe fn.
- crates/libtransmission/src/webseed.rs:935,939,943,950,954,963,966,979,987,989,991,993,996,1001,1005,1009,1026,1030,1034 — removable-with-refactor (session-thread work should take owned ids rather than raw task, torrent and webseed pointers) — every deref of the raw task, torrent and session pointers in `use_fetched_blocks`, including the session-thread closure.
- crates/libtransmission/src/webseed.rs:1049,1053,1062,1065 — removable-with-refactor (same as `use_fetched_blocks`) — raw task pointer deref in `on_data_received`.
- crates/libtransmission/src/webseed.rs:1086,1089,1097,1100,1107,1110,1113,1121,1124,1129,1135,1143,1147,1151,1154,1158 — removable-with-refactor (own tasks in a container and take ownership on completion, instead of recovering the task from a `void*` user-data pointer) — `on_partial_data_fetched` reconstitutes raw pointers and frees them with `Box::from_raw`.
- crates/libtransmission/src/webseed.rs:1173,1180 — removable-with-refactor (write into the `Vec<u8>` directly, dropping the generic output iterator and `shim::copy`) — unsafe only because the output iterator is raw.
- crates/libtransmission/src/webseed.rs:1191,1194,1198,1202,1205,1208,1216,1222,1234,1240,1245 — removable-with-refactor (pass `&tr_torrent` and session handles as safe references, and capture a task id rather than the raw task pointer in the data-received closure) — raw task, torrent and session derefs in `request_next_chunk`.

## RUSTIFY
- crates/libtransmission/src/webseed.rs:163,219,220,886 — raw back-pointers (`webseed_`, `session_`, `tor`) stored in structs; ids or borrowed handles would remove the manual aliasing.
- crates/libtransmission/src/webseed.rs:881 — `BTreeSet<*mut tr_webseed_task>` owns tasks through raw pointers; a slab or `Vec` of owned tasks with indices is the idiomatic form.
- crates/libtransmission/src/webseed.rs:445,876-877 — `*mut c_void` userdata plus a fn pointer is a C-style callback; a closure or trait object carries its own state.
- crates/libtransmission/src/webseed.rs:603-606 — `for_each` with a side-effecting closure; `for task in &self.tasks` says the same thing.
- crates/libtransmission/src/webseed.rs:660-673 — manual `while` loop with `wrapping_add`; `for block in block_span.begin..block_span.end` is the direct form.
- crates/libtransmission/src/webseed.rs:702-727 — manual pointer walk over the caller's span array with `add`; one `slice::from_raw_parts` followed by slice iteration is the idiomatic form.
- crates/libtransmission/src/webseed.rs:768-770 — `if len > max { resize(max, Default::default()) }`; `truncate(max_spans)` states the intent directly.
- crates/libtransmission/src/webseed.rs:827-830 — `is_some()` check followed by `unwrap()`; `if let Some(cb) = (*this).callback_` does both in one step.
- crates/libtransmission/src/webseed.rs:976,1001 — `Box<Vec<u8>>` behind a raw pointer, then re-wrapped in `Some(...)` on the session thread; pass a `Box<[u8]>` or owned buffer directly.
- crates/libtransmission/src/webseed.rs:1166-1180 — generic output iterator with `shim::copy`/`back_inserter`; `Vec<u8>` `extend_from_slice` and push are the idiomatic form.
- crates/libtransmission/src/webseed.rs:1177 — `tr_strv_ends_with(url, sv!("/"))` is `url.ends_with(b"/")`.
- crates/libtransmission/src/webseed.rs:872 — `#[repr(C)]` on a private struct holding `Box`, `BTreeSet` and `Option<Box<dyn Timer>>`; drop it unless C layout is actually required.

## DRY / YAGNI / KISS
- crates/libtransmission/src/webseed.rs:374,380-393 — manual `ConnectionLimiter::new()` plus `Default` impl duplicate what adding `Default` to the derive at 374 would give.
- crates/libtransmission/src/webseed.rs:411,416-428 — manual `tr_webseed_impl__RequestLimit::new()` plus `Default` duplicate what a `Default` derive would give.
- crates/libtransmission/src/webseed.rs:451-452,884-885 — the base URL is stored twice (`base_url_c_str` and `base_url`); keep one and build the C string on demand in `get_view` (533).
- crates/libtransmission/src/webseed.rs:567-573 — `parsed.as_ref().unwrap()` repeated three times after an `is_some()` check; `if let Some(p) = parsed` removes all three.
- crates/libtransmission/src/webseed.rs:169-177 — `end_byte_` and `loc_` are set to placeholders in the literal and then overwritten (169 vs 173, 170 vs 177); compute them before building the struct.
- crates/libtransmission/src/webseed.rs:1089,1110,1113,1151,1154 — `drop(Box::from_raw(task))` and `tasks.remove(&task)` repeated in three completion paths; a single `finish_task` helper removes the duplication.
- crates/libtransmission/src/webseed.rs:1267-1269 — `create` returns `Option` but is always `Some`; return the boxed object directly unless peer_mgr.rs:2734 depends on the Option.

## COMPLEXITY
- crates/libtransmission/src/webseed.rs:935 `use_fetched_blocks` — about 6 decision points (loop, two ifs, else, assert, null check in closure), nesting depth 4 (loop, else, session closure, if torrent).
- crates/libtransmission/src/webseed.rs:687 `request_blocks` — about 5 decision points (compound early-return, while loop, nested block).
- crates/libtransmission/src/webseed.rs:738 `on_idle` — about 4 decision points (is_banned, compound max_spans/max_blocks check).
- crates/libtransmission/src/webseed.rs:1074 `on_partial_data_fetched` — 3 branches (dead, !success, loc < end) plus 2 assertions.

## REWRITE?
yes — every method threads raw `this`/`tor`/session pointers with manual `Box::into_raw`/`from_raw` ownership across 91 unsafe sites, so the webseed/task/session-thread graph needs a redesign with owned task storage and id-based session callbacks rather than a line-by-line port.
