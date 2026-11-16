# crates/libtransmission/src/bandwidth.rs
lines: 1196 | unsafe: 7

## BUG?
- crates/libtransmission/src/bandwidth.rs:792 — `self.parent_` stores a raw pointer derived from the `&mut` argument, whose borrow ends on return; later safe `&mut` uses of the parent (e.g. `allocate` at 922, `set_limited` at 323) retag it, so the deref at 518/523/1042/1090 is aliasing-UB under Stacked Borrows (the test at 1156-1157 does exactly this sequence).
- crates/libtransmission/src/bandwidth.rs:504 — nothing pins the node: `parent_`/`children_` hold raw addresses, but a `tr_bandwidth` can be moved out of its `Box` (`*boxed`), whereas C++ deletes move ctor and assignment (bandwidth.h:163-169), so moving a parented node dangles its children's pointers.
- crates/libtransmission/src/bandwidth.rs:1061,1090 — `notify_bandwidth_consumed` holds the child's `band_` MutexGuard across the recursive call into the parent; no inversion exists today, but the Mutex is non-reentrant, so any future parent-then-child lock path would deadlock.
- crates/libtransmission/src/bandwidth.rs:822 — `as usize` truncates the u64 product to `bytes_left_` on 32-bit targets, with no check (C++ stores it into size_t the same way, so this is a platform-width risk rather than a divergence).
- crates/libtransmission/src/bandwidth.rs:604 — `now.wrapping_sub(interval_msec)` yields a huge cutoff when `now < 2000`, so the window reads as empty; already tagged upstream-bug UB-bandwidth-001, noted only for completeness.

## UNSAFE
- crates/libtransmission/src/bandwidth.rs:518,523 — removable-with-refactor (parent links as arena indices, or `Weak`/index handles, instead of `*mut tr_bandwidth`) — deref of the raw parent back-pointer exists only because the tree stores raw pointers.
- crates/libtransmission/src/bandwidth.rs:848 — removable-with-refactor (children owned by an index-based arena, so recursion needs no raw child pointer) — raw deref of each child node to recurse.
- crates/libtransmission/src/bandwidth.rs:836 — removable-with-refactor (make `tr_peerIo` priority a `Cell<tr_priority_t>` and call `set_priority` through a shared reference) — write through a shared peer-io pointer.
- crates/libtransmission/src/bandwidth.rs:890 — removable-with-refactor (`phase_one` takes `&mut [SharedPtr<tr_peerIo>]` and borrows per flush instead of storing `*mut tr_peerIo`) — raw deref of each queued peer.
- crates/libtransmission/src/bandwidth.rs:948,1009 — removable-with-refactor (same as 890: borrow the peer-io through its shared handle, e.g. `RefCell::borrow_mut`, instead of `&mut *io.get()`) — creates `&mut` from a raw pointer twice in identical form.

## RUSTIFY
- crates/libtransmission/src/bandwidth.rs:503-512 — `children_: Vec<*mut tr_bandwidth>` and `parent_: *mut tr_bandwidth` form a raw-pointer tree; an index-based arena (`Vec<Node>` with `Option<usize>` parent and `Vec<usize>` children) removes every raw pointer and the manual unlink in `deparent`.
- crates/libtransmission/src/bandwidth.rs:807 — `allocate_bandwidth` takes an out-param `peer_pool: &mut Vec<...>` accumulator; return the collected peers instead.
- crates/libtransmission/src/bandwidth.rs:858 — `phase_one(peers: &mut Vec<*mut tr_peerIo>, ...)` passes a raw-pointer list; take a slice of owned or borrowed peer handles.
- crates/libtransmission/src/bandwidth.rs:953-979 — priority is an integer code `__c` with fallthrough emulated by chained `if __c <= n` flags; an `enum Priority` with one `match` that pushes into the right bucket(s) replaces the whole block.
- crates/libtransmission/src/bandwidth.rs:615-617,623,659-662 — ring index is `i32` with `-1` sentinel and manual wrap; `usize` with `(i + HistorySize - 1) % HistorySize` removes the sentinel.
- crates/libtransmission/src/bandwidth.rs:808-809 — `std::min(parent_priority, priority_)` hand-written as if/else; use `Ord::min` if `tr_priority_t` derives `Ord`.
- crates/libtransmission/src/bandwidth.rs:1031-1033 — manual min of `bytes_left_` and `byte_count` by if/else; `.min()`.
- crates/libtransmission/src/bandwidth.rs:1080 — manual saturating subtraction `wrapping_sub(if a < b { a } else { b })`; `saturating_sub`.
- crates/libtransmission/src/bandwidth.rs:866-872 — `thread_local! RefCell<tr_urbg>` plus `shim::shuffle` wraps the C++ static URBG; if `tr_urbg` is only a thread RNG wrapper, the standard `SliceRandom::shuffle` with the thread RNG is simpler.

## DRY / YAGNI / KISS
- crates/libtransmission/src/bandwidth.rs:126-135 — the constants are split across three separate `impl tr_bandwidth` blocks, and almost every method (e.g. 145-151, 177-183, 203-209, ...) is its own `impl` block; the file has roughly 50 single-method impl blocks, which should be one impl.
- crates/libtransmission/src/bandwidth.rs:237,252,268-270,290,326-328,347,364-366,382 — the `self.band_.lock().unwrap()[dir.0 as usize]` accessor is repeated about ten times; one helper returning the locked `Band` replaces them.
- crates/libtransmission/src/bandwidth.rs:268-275,326-333,364-371 — three setters repeat the same `did_change = new != *value; *value = new; did_change` body; one helper covers them.
- crates/libtransmission/src/bandwidth.rs:1031-1033 — the same `lock().unwrap()[...]` is evaluated four times in one statement; bind it once.
- crates/libtransmission/src/bandwidth.rs:68-76,417-426,454-462 — `new()` plus a hand-written `Default` impl duplicates what `#[derive(Default)]` gives for `tr_bandwidth_limits`, `tr_bandwidth__RateControl`, and `tr_bandwidth__Band`.
- crates/libtransmission/src/bandwidth.rs:146-150 — `new__2` only forwards to `new(None, is_group)`; a second constructor name adds nothing.
- crates/libtransmission/src/bandwidth.rs:122 — `pub type tr_bandwidth__Speed = Speed` is a pure alias; use `Speed` directly.
- crates/libtransmission/src/bandwidth.rs:470-474 — `fn parent(&mut self) -> *mut tr_bandwidth` has no caller in this file (YAGNI candidate; crate-wide use not checked).
- crates/libtransmission/src/bandwidth.rs:720-727 — find, swap, pop, with a convoluted `None => v.len()` fallback; `iter().position()` plus `swap_remove(i)` is the same operation.

## COMPLEXITY
- crates/libtransmission/src/bandwidth.rs:922 `allocate` — about 12 branches (two for-loops, a 4-arm match, four `if __c` flags, labeled block), nesting depth 4.
- crates/libtransmission/src/bandwidth.rs:807 `allocate_bandwidth` — about 5 branches (for/if-limited/if-let/for), nesting depth 3.
- crates/libtransmission/src/bandwidth.rs:858 `phase_one` — about 5 branches (nested while/while/if/else), nesting depth 3.
- crates/libtransmission/src/bandwidth.rs:588 `get_speed` — about 5 branches (if now==0, if cache, while, if i==-1, if i==newest), nesting depth 3.
- crates/libtransmission/src/bandwidth.rs:1024 `clamp` — about 4 branches (if limited, 3-operand && for parent), depth 2.

## REWRITE?
yes — the raw-pointer parent/child tree, the aliasing-sensitive `&mut` back-links, and a locked accessor on every field read encode the C++ aliasing model; an index-based arena with single-owner nodes would remove all seven unsafe blocks and most of the repetition.
