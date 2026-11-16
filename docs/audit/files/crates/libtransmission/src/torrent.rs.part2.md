# crates/libtransmission/src/torrent.rs lines 1327-2566
lines: 1240 | unsafe: 21

## BUG?
- crates/libtransmission/src/torrent.rs:1546,1580,2465 — the signal receiver is a raw `this` taken from `&mut self` and the emit runs while that `&mut self` is still live, so an observer re-entering the torrent aliases it (the comment itself admits this is outside the Miri-safe set).
- crates/libtransmission/src/torrent.rs:2456,2459,2460,2461 — the session lock guard is built from `self as *const tr_torrent`, then `&mut` writes to `files_wanted_` and `completion_` happen while the guard and the raw alias are still in use.
- crates/libtransmission/src/torrent.rs:2453,2459 — `pub fn set_files_wanted__2` is a safe fn that takes a raw pointer plus length and forwards them to `tr_files_wanted::set__2` (file_piece_map.rs:691), which builds a slice unsafely, so null or dangling input is reachable from safe code.
- crates/libtransmission/src/torrent.rs:1891 — safe `do_idle_work` calls the safe `pub fn tr_torrentStop(*mut tr_torrent)` (torrent.rs:4388), which dereferences the pointer, so the unsafe boundary is unchecked.
- crates/libtransmission/src/torrent.rs:1997,2000 — the safe `operator_call` takes `*const tr_torrent` arguments and dereferences them without an unsafe boundary, so any safe caller can pass a dangling pointer.

## UNSAFE
- crates/libtransmission/src/torrent.rs:1363,1374,1385,1486,1495,1537,1858,1861,1962,2363,2366,2426 — removable-with-refactor (replace the raw `session` back-pointer deref with a safe `&tr_session` handle or accessor passed in) — each dereferences `self.session` only on the strength of a SAFETY comment saying the session is live.
- crates/libtransmission/src/torrent.rs:1546,1580,2465 — removable-with-refactor (run observers after the `&mut` borrow ends, or pass safe values instead of a raw receiver) — the raw-receiver emit exists only to satisfy aliasing (deviation D-111(a)).
- crates/libtransmission/src/torrent.rs:1972,1976,1980,1983 — removable-with-refactor (take `&mut tr_torrent_queue` and collect changed ids, then mark changed after the queue borrow ends) — `set_queue_position` takes a raw `this` so the loop can reach the torrent through the session (deviation torrent.557).
- crates/libtransmission/src/torrent.rs:2000 — removable-with-refactor (take `&tr_torrent` arguments instead of `*const`) — the comparator dereferences raw pointers inside an otherwise safe method.
- crates/libtransmission/src/torrent.rs:2456 — removable-with-refactor (borrow the session lock from `&self` rather than a raw receiver) — the raw receiver exists only to avoid a `&tr_torrent` across the lock (deviation D-081).

## RUSTIFY
- crates/libtransmission/src/torrent.rs:2113,2115,2116,2117 — `tr_torrent__VerifyState` is a `u8` newtype with associated constants; a real `enum` fits, and its `None` variant shadows `Option::None` inside the impl.
- crates/libtransmission/src/torrent.rs:1461,1469,2488 — the `VerifyState` checks compare integer-style constants; a Rust enum allows `matches!` directly.
- crates/libtransmission/src/torrent.rs:1701,1787 — `||` chains over `tr_idlelimit`/`tr_ratiolimit` constants; use `matches!` on a real enum.
- crates/libtransmission/src/torrent.rs:2235 — `operator_mul`/`operator_add`/`operator_div` are C++ operator emulations; plain `*`, `+`, `/` impls on `Speed` read more clearly.
- crates/libtransmission/src/torrent.rs:1997,2009 — the C++ functor is emulated by a unit struct, an `operator_call` method and an associated const; a plain comparison fn is enough (the callers at session.rs:4932 and torrent.rs:3864 pass raw pointers as well).
- crates/libtransmission/src/torrent.rs:2453 — `*const tr_file_index_t` plus `n_files: usize` is manual pointer-and-length; `&[tr_file_index_t]` removes the unsafe at the boundary.
- crates/libtransmission/src/torrent.rs:2384,2394,2401,2403 — `is_none()` then `unwrap()` pattern; `let (Some(..), Some(..)) = ... else { return None; }` removes the unwraps and the redundant `wrapping_sub`.
- crates/libtransmission/src/torrent.rs:2426 — `limit.is_some() && limit.as_ref().unwrap().is_zero()` becomes `matches!(limit, Some(l) if l.is_zero())`.
- crates/libtransmission/src/torrent.rs:1606,1616,1722,1749,1808,1835,2162,2564 — needless `return` at the tail of a function (clippy `needless_return`).

## DRY / YAGNI / KISS
- crates/libtransmission/src/torrent.rs:1330,1340,1392,1418,1557,2129 — 70 `impl` blocks in this range, most holding a single method; one `impl tr_torrent` per section is enough.
- crates/libtransmission/src/torrent.rs:1363,1374,1385,1486,1495,1858,1861,2363,2366,2426 — each repeats `unsafe { (*self.session).X() }` with the same SAFETY comment; a single `fn session(&self)` accessor removes twelve copies (see UNSAFE).
- crates/libtransmission/src/torrent.rs:1341,1680,1699,1729,1785,1816 — the setter pattern `if field != v { field = v; set_dirty(true) }` is repeated six times; one generic helper covers them.
- crates/libtransmission/src/torrent.rs:1924,1934,2453 — `error()`/`error__2()` differ only by mutability and `set_files_wanted__2` duplicates `set_files_wanted` (torrent.rs:896); the `__2` suffixes are overload-collision artifacts.
- crates/libtransmission/src/torrent.rs:2196,2268 — `new()` duplicates the `Default` impl written directly below each; keep one constructor.
- crates/libtransmission/src/torrent.rs:1766,1980,2426 — stray `{ ... } }` wrapper blocks from generated code obscure the control flow.

## COMPLEXITY
- crates/libtransmission/src/torrent.rs:1458 `activity()` — about 8 branches, five sequential `if`s with `&&` short-circuits.
- crates/libtransmission/src/torrent.rs:2379 `idle_seconds_left()` — about 6 branches, four early returns plus a ternary.
- crates/libtransmission/src/torrent.rs:2281 `seconds_downloading()` — about 4 branches, nesting depth 3.
- crates/libtransmission/src/torrent.rs:2313 `seconds_seeding()` — about 4 branches, nesting depth 3.
- crates/libtransmission/src/torrent.rs:1972 `set_queue_position()` — about 4 branches, a loop with two nested `if`s and unsafe reads.

## REWRITE?
no — the chunk is mostly one-line accessors; the raw session back-pointer and the raw-receiver signal emits are local design problems to fix in place, not a reason to rewrite the file section.
