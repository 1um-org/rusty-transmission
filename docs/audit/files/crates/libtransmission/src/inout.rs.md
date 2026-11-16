# crates/libtransmission/src/inout.rs
lines: 567 | unsafe: 5

## BUG?
- crates/libtransmission/src/inout.rs:129-152 — `read_entire_buf` loop has no progress guard: if `tr_sys_file_read_at` returns true with `n_read == 0` while `buflen > 0`, the loop never ends.
- crates/libtransmission/src/inout.rs:165-182 — `write_entire_buf` has the same zero-progress hazard when `tr_sys_file_write_at` returns true with `n_written == 0`.
- crates/libtransmission/src/inout.rs:147-149 — `wrapping_add`/`wrapping_sub` on `n_read` assume `n_read <= buflen`; a callee overrun would silently wrap instead of failing (write-side equivalent at 178-180).
- crates/libtransmission/src/inout.rs:297 — `file_offset.wrapping_add(buflen) <= file_size` inside `TR_ASSERT!` hides u64 overflow, so an overflowing pair can pass the check; `checked_add` is the correct form.
- crates/libtransmission/src/inout.rs:535-538 — `with_session` is a safe `fn` that turns a raw `*mut tr_session` into `&mut tr_session`; soundness depends on every caller passing a live pointer, so it should be `unsafe fn` or take a reference.
- crates/libtransmission/src/inout.rs:147,151,178,182,393 — `as usize` casts from u64 truncate on 32-bit targets.

## UNSAFE
- crates/libtransmission/src/inout.rs:272 — removable-with-refactor (have `tr_strerror` in `utils.rs:871` return `&'static [u8]` instead of `*const c_char`) — the block only converts the raw C-string pointer to a slice.
- crates/libtransmission/src/inout.rs:421 — removable-with-refactor (give the torrent a safe accessor to its session's cache, or pass the cache slot in, instead of `&raw mut (*tor.session).cache`) — raw deref of `tor.session` to take a field address.
- crates/libtransmission/src/inout.rs:441 — removable-with-refactor (pass `&mut Cache` from the session at the call site, removing the `*mut` round-trip into `cache::read_block` at `cache.rs:516`) — raw deref and reborrow to call an `unsafe fn`; the SAFETY comment exists only to justify it.
- crates/libtransmission/src/inout.rs:537 — removable-with-refactor (thread `&mut tr_session` or a session handle through `get_fd`/`read_or_write_bytes` instead of `*mut tr_session`) — the only block in `with_session`, converting a raw pointer to `&mut`.
- crates/libtransmission/src/inout.rs:555 — removable-with-refactor (have the test fixture return a safe `&tr_torrent` reference) — test-only raw deref of the fixture pointer; the test itself stays.

## RUSTIFY
- crates/libtransmission/src/inout.rs:126,162 — `read_entire_buf`/`write_entire_buf` take raw `*mut u8`/`*const u8` plus a `&mut tr_error` out-param and return `bool`; slices and `Result<(), tr_error>` replace all three.
- crates/libtransmission/src/inout.rs:323,334 — the `bool` results of `write_entire_buf`/`read_entire_buf` are discarded; errors are only seen through the out-param.
- crates/libtransmission/src/inout.rs:199 — `get_fd` returns `Option` plus an `error` out-param; `Result<tr_sys_file_t, tr_error>` removes the out-param and the `error.set` at 263-269.
- crates/libtransmission/src/inout.rs:222-226 and 528-529 — `is_some()` followed by `unwrap()` (`found.as_ref().unwrap()`, `hash.is_some() && hash.unwrap() == ...`); `if let` or `is_some_and` removes the unwrap.
- crates/libtransmission/src/inout.rs:272,349 — runtime-format shim `fmt_runtime` with `&dyn Display` arrays; the messages are literals (322, 331), so `format!` with named args would remove the shim.
- crates/libtransmission/src/inout.rs:432-474 — manual `let mut block` / `while block < end_block` with `block.wrapping_add(1)`; `for block in begin_block..end_block` expresses it.
- crates/libtransmission/src/inout.rs:492,504 — `loc.clone()` is passed by value to `read_or_write_piece`; passing `&loc` through avoids the clone.
- crates/libtransmission/src/inout.rs:156,187,274,494,518 — explicit `return x;` on tail expressions (C++-ism).

## DRY / YAGNI / KISS
- crates/libtransmission/src/inout.rs:204-211,222-228,244-256 — three near-identical "try `openFiles().get(...)`, return if some" blocks, each wrapped in a `{ let fd = ...; if fd.is_some() {...} }` shape; one helper or `if let` chain would dedupe.
- crates/libtransmission/src/inout.rs:243 — `tr_pathbuf::new__2((&base.sv(), &b'/', &..., &suffix))` builds a path from a tuple of references to mimic a C++ variadic constructor; `push`/`format` is simpler.
- crates/libtransmission/src/inout.rs:428,472,477 — `n_bytes_checked` is only read inside `TR_ASSERT!` at 477, so it is a dead accumulator when assertions are compiled out.
- none for TEST-ONLY: `tr_ioRead`, `tr_ioWrite`, `tr_ioTestPiece` have production callers (`cache.rs:387,529`, `torrent.rs:6651`).

## COMPLEXITY
- crates/libtransmission/src/inout.rs:199 `get_fd` — about 6 branches (writable check, four `if`/`if let` on fd and found, suffix ternary), nesting 3 via the `{ let ...; if ... }` blocks.
- crates/libtransmission/src/inout.rs:409 `recalculate_hash` — about 6 branches (assert, cache-read failure check, two block-edge `if`s, loop), nesting 3 inside the block loop.

## REWRITE?
no — the logic matches the C++ line for line and is small; the raw `*mut tr_session` plumbing, the error out-params, and the unsound `with_session` are fixed in place.
