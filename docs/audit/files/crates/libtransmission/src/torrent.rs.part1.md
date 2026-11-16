# crates/libtransmission/src/torrent.rs lines 1-1326
lines: 1326 | unsafe: 7

## BUG?
- crates/libtransmission/src/torrent.rs:834 — `n_tabs as usize` converts the C++ `int n_tabs` with `as`, so a negative count becomes a huge length passed to `amount_done`.
- crates/libtransmission/src/torrent.rs:437-439 — `files_wanted_`, `file_priorities_` and `completion_` hold raw pointers into the heap object returned by `Box::from_raw` at line 442; moving the struct out of that Box would leave them dangling.
- crates/libtransmission/src/torrent.rs:1194,1205,1226,471 — `(*self.session)` is dereferenced with no null check, while `session` is initialized to null at line 371, so these calls on a not-yet-attached torrent are a null deref.
- crates/libtransmission/src/torrent.rs:1021-1023 — an out-of-range `i` is skipped silently by `get_mut`, leaving the NUL-terminated subpath cache stale with no assert or log.
- crates/libtransmission/src/torrent.rs:721 — `span.end.wrapping_sub(span.begin)` turns an inverted span into a huge count instead of failing; this matches the C++ unsigned math but hides bad spans.
- crates/libtransmission/src/torrent.rs:375-376,401 — `stats_`, `error_` and `eta_speed_` use `Default::default()` placeholders marked `[gap]`; confirm they match C++ value-initialization.

## UNSAFE
- crates/libtransmission/src/torrent.rs:435,442 — removable-with-refactor (allocate the Box first and wire the self-referential fields after, or use indices instead of raw back-pointers) — writes through `this_ptr` to fill self-referential fields, then reclaims the Box.
- crates/libtransmission/src/torrent.rs:468,471 — removable-with-refactor (take `&self` once deviation torrent.553 is revisited) — `pub unsafe fn` takes a raw `*const tr_torrent` and derefs `session` to take the lock; the raw pointer is kept so no `&tr_torrent` is held across the lock.
- crates/libtransmission/src/torrent.rs:1194,1205,1226 — removable-with-refactor (hold the session as a checked handle, or pass `&tr_session` into these three accessors) — raw deref of the possibly-null `session` pointer.

## RUSTIFY
- crates/libtransmission/src/torrent.rs:228 — `operator_add_assign` returns `&mut Self` under a non-idiomatic name; implement `std::ops::AddAssign<u64>` instead.
- crates/libtransmission/src/torrent.rs:241 — manual underflow guard; `self.cur_ = self.cur_.saturating_sub(count)` is equivalent.
- crates/libtransmission/src/torrent.rs:189 — `ResumeHelper` stores `*mut tr_torrent`; a `&'a mut tr_torrent` field removes the raw pointer and its `unsafe` hazard.
- crates/libtransmission/src/torrent.rs:832 — `tab: *mut f32, n_tabs: i32` is a C out-param pair; take `&mut [f32]` and drop the count.
- crates/libtransmission/src/torrent.rs:886,896 — `files: *const tr_file_index_t, n_files: usize` pair; take `&[tr_file_index_t]`.
- crates/libtransmission/src/torrent.rs:923 — `&file as *const ...` with a count of 1 to pass one index; use `std::slice::from_ref(&file)`.
- crates/libtransmission/src/torrent.rs:997,1067,1101,1244,1254,1264 — accessors return `&Vec<u8>`; return `&[u8]`.
- crates/libtransmission/src/torrent.rs:671,681 — `left_until_done` and `size_when_done` take `&mut self` for read-only getters (deviation torrent.010), forcing `&mut` on callers; take `&self` if the completion getters allow it.
- crates/libtransmission/src/torrent.rs:176-180,296-301 — `let mut this = Self { .. }; this` pattern; return the struct expression directly.
- crates/libtransmission/src/torrent.rs:212,232,483,494,503,539,549,558,568 — explicit `return` on tail expressions; drop the `return` and `;`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/torrent.rs:465,480,491,509 — each method sits in its own `impl tr_torrent { }` block (about 90 such blocks in 349-1326); merge them into one impl block.
- crates/libtransmission/src/torrent.rs:353,394,436 — `tr_file_piece_map` is built three times and `files_wanted_`/`file_priorities_` twice (402-403, 437-438) only to satisfy constructor ordering; build once after boxing.
- crates/libtransmission/src/torrent.rs:118 — `tr_torrent__Speed` alias has no references anywhere in the crate; dead.
- crates/libtransmission/src/torrent.rs:1181-1183,1213-1215 — `store_filename` and `store_file` repeat the same `has_metainfo()` selector.
- crates/libtransmission/src/torrent.rs:1191-1226 — `torrent_file`, `magnet_file` and `resume_file` repeat the same `(*self.session).<dir>()` deref; one helper would cover all three.
- crates/libtransmission/src/torrent.rs:1-1326 — no TEST-ONLY functions found; callers were checked by name (e.g. `set_prev` in resume.rs, `init_files_wanted` in torrent_ctor.rs, `store_filename` in session.rs).

## COMPLEXITY
- crates/libtransmission/src/torrent.rs:350 `tr_torrent::new` — about 95 lines of field initializers plus a 3-step fix-up with unsafe; 0 branches, but the longest function in range.
- crates/libtransmission/src/torrent.rs:1021 `set_file_subpath` — 1 branch (`if let`); no other function in range has more than 2.

## REWRITE?
no — the range is almost entirely one-line forwarding accessors; the only structural problem is the self-referential constructor at 350-443, which can be fixed locally.
