# crates/libtransmission/src/session.rs lines 5486-6835
lines: 1350 | unsafe: 74

## BUG?
- crates/libtransmission/src/session.rs:5828 — `port_forwarding_.as_deref().unwrap()` panics if called after `closeImplPart1` (line 6458) has set it to `None`; upstream would dereference null here, so this is panic-vs-UB, not a new failure mode.
- crates/libtransmission/src/session.rs:5749,5779,5788,5816,5828 — accessors read session fields through a raw pointer on the caller thread, not the session thread, so a concurrent session-thread write is a data race (UB in Rust); the same pattern covers the getter shims through line 6375.
- crates/libtransmission/src/session.rs:6547 — `save_timer_ = None` drops the timer whose callback (6497-6498) is still executing; safe only if the timer impl does not hold a borrow of itself across the callback.
- crates/libtransmission/src/session.rs:5513 — `let _ = done_rx.recv();` discards `RecvError`, so a dropped unrun session-thread task makes `tr_sessionSet` return as if settings were applied.
- crates/libtransmission/src/session.rs:5603 — `session_c_bytes_or_empty<'a>` returns `&'a [u8]` with an unbounded lifetime, so the slice can outlive the C string it borrows.
- crates/libtransmission/src/session.rs:6826 — `*buf.add(i) = *tor` writes `n` pointers when `buflen >= n` without checking `buf` for null; a null `buf` with `n > 0` is UB (caller contract, same as upstream `copy_n`).

## UNSAFE
- crates/libtransmission/src/session.rs:5618,5631,5644,5656,5670,5682,5696,5709,5721,5733,5749,5779,5788,5804,5816,5828,5862,5874,5886,5898,5912,5924,5936,5948,6044,6059,6083,6105,6121,6138,6150,6162,6174,6185,6197,6209,6221,6233,6242,6254,6269,6284,6296,6308,6322,6334,6346,6360,6375,6584 — FFI-required — C-API `tr_session*` deref after a `TR_ASSERT!` null check, the accessor/setter shims kept for the C ABI.
- crates/libtransmission/src/session.rs:5603,5608 — FFI-required — `CStr::from_ptr` on a caller-supplied `const char*` (null mapped to empty).
- crates/libtransmission/src/session.rs:5502,5758,5997,6025,6792 — removable-with-refactor (typed `Send` wrapper around the session pointer instead of raw captures) — raw session/settings pointers are captured into closures run on the session thread.
- crates/libtransmission/src/session.rs:5837,5844,6445,6497,6533,6594,6598 — removable-with-refactor (hold an `Rc`/`Weak` or handle instead of raw `this` in timer and close closures) — the raw receiver is needed because timers re-enter the session during close (D-081/D-111).
- crates/libtransmission/src/session.rs:6606 — FFI-required — `Box::from_raw` frees the session allocated by the C-API constructor.
- crates/libtransmission/src/session.rs:6723,6731,6733,6741,6743,6751,6769,6819,6826 — FFI-required — dereferences of caller-supplied `tr_ctor*`, `shim::Promise*` and `tr_torrent**` out-buffer.

## RUSTIFY
- crates/libtransmission/src/session.rs:6560,6592,6598 — C++ promise passed as a raw `*mut shim::Promise<()>` into a timer closure; a channel sent from `closeImplPart2` would drop the raw pointer and the stack-promise lifetime coupling.
- crates/libtransmission/src/session.rs:6719,6769,6796 — loaded-count returned through a `*mut shim::Promise<usize>` out-param and a raw argument tuple; a returned value or channel would remove the out-param.
- crates/libtransmission/src/session.rs:6639,6755 — `get_remaining_files` sorts the caller's `queue_order` in place (in/out parameter); returning the remainder would remove the hidden mutation.
- crates/libtransmission/src/session.rs:6646-6660,6650 — hand-rolled `set_difference` index loop that clones each name; directory entries are unique, so `files.retain(|f| queue_order.binary_search(f).is_err())` gives the same result without the loop or clones.
- crates/libtransmission/src/session.rs:6042,6057,6081,6084-6088 — `tr_direction` is an int guarded only by `TR_ASSERT!(tr_isDirection)`, and `else` silently treats any non-DOWN value as UP; a two-variant enum match would make the invalid case unrepresentable.
- crates/libtransmission/src/session.rs:6817-6828 — the `tr_torrent**` out-buffer with `buflen` sentinel could return a `Vec`/slice internally, keeping the copy only in the C-ABI wrapper.
- crates/libtransmission/src/session.rs:6800-6802 — `let n_torrents = ...; n_torrents` is a let-and-return.

## DRY / YAGNI / KISS
- crates/libtransmission/src/session.rs:5614,5626,5639,5652,5666,5678,5692,5704,5717,5729,5743,5800,5812,5824,5858,5870,5882,5894,5908,5920,5932,5944,6041,6056,6080,6102,6118,6135,6148,6160,6172,6183,6195,6207,6219,6231,6252,6267,6282,6294,6306,6320,6332,6344,6358 — repeated `TR_ASSERT!(!session.is_null())` plus one-line `unsafe { (*session).X }` body across about 50 accessor shims; a macro or one helper would generate them.
- crates/libtransmission/src/session.rs:5568,5588 — `TR_ASSERT!(len < isize::MAX as usize)` is always true (YAGNI) and is duplicated.
- crates/libtransmission/src/session.rs:5559-5571,5579-5591 — the utp and tcp blocks duplicate the remove/insert logic; one `set_transport_enabled(transport, enabled)` helper would replace both.
- crates/libtransmission/src/session.rs:5612,5690 and 5624,5702 — the download-dir and incomplete-dir setter/getter pairs are identical apart from the field.
- crates/libtransmission/src/session.rs:6729,6738 — identical `[folder, "/", name].concat()` path construction.
- crates/libtransmission/src/session.rs:6733,6743 — identical "`tr_torrentNew` returned non-null" check.
- crates/libtransmission/src/session.rs:6762,6764 — duplicated plural log branches; one `bformat!` with a suffix chosen by count would do.
- crates/libtransmission/src/session.rs:6640 — `tr_sys_dir_get_files(folder, &mut |_: &[u8]| true, None)` passes an always-true filter (YAGNI).

## COMPLEXITY
- crates/libtransmission/src/session.rs:6719 `session_load_torrents` — about 10 branch points including the closure.
- crates/libtransmission/src/session.rs:6726 `load_func` closure — about 6 branches in nested `&&` chains (lines 6727-6746).
- crates/libtransmission/src/session.rs:6639 `get_remaining_files` — about 5 branches (`while` with a 3-way match, plus partition).
- crates/libtransmission/src/session.rs:6533 `closeImplPart2` — compound `||`/`&&` condition, about 5 branches.
- crates/libtransmission/src/session.rs:6445 `closeImplPart1` — about 4 branches plus the timer closure at 6497.
- crates/libtransmission/src/session.rs:5553 `fixup_to_preferred_transports` — 4 branches, about 5 paths.

## REWRITE?
no — mostly mechanical C-ABI shims; only the close/timer path and out-param promise plumbing merit a later refactor.
