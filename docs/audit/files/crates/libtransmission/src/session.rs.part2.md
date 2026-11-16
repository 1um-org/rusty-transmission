# crates/libtransmission/src/session.rs lines 1367-2739
lines: 1373 | unsafe: 23

## BUG?
- crates/libtransmission/src/session.rs:1909 — C++ `queue_session_thread(Func&&, Args&&...)` (1903-1910) forwards a variadic `Args` pack, but the Rust signature takes only `func` and drops any args; no current caller passes args (torrent_magnet.rs:725), so harmless today.

## UNSAFE
- crates/libtransmission/src/session.rs:1909,1912,1923,1926 — removable-with-refactor (plain `&self`/`&mut self` receivers, once callers no longer need the session reachable while the session thread queues work) — raw `*mut tr_session` receiver kept to avoid a live `&mut tr_session` across the queue/run call (notes at 1908, 1922).
- crates/libtransmission/src/session.rs:1986,1989 — removable-with-refactor (return a guard borrowing `&self`) — raw `*const` receiver plus `addr_of!` keeps the `RecursiveRawGuard` from borrowing the session (notes at 1985, 1988).
- crates/libtransmission/src/session.rs:2306 — FFI-required — call to C `tr_netSetDiffServ` on a caller-owned socket.
- crates/libtransmission/src/session.rs:2461,2465,2468,2470,2495,2499,2502,2504,2529,2533,2536,2538,2563,2567,2570,2572 — removable-with-refactor (`&self` receiver with callbacks stored as `Option<Box<dyn Fn>>`, dispatched without a raw `this`) — raw receiver exists so a callback may re-enter the session; each does a separate raw field deref.

## RUSTIFY
- crates/libtransmission/src/session.rs:2430-2441,2446-2453,2480-2487,2514-2521,2548-2555 — C-style `(callback, void* user_data)` registration pairs; a single boxed closure capturing its own user data removes the raw `*mut c_void` (C ABI wrappers at 7848-7889 stay).
- crates/libtransmission/src/session.rs:2168-2172,2181-2187,2195-2199,2207-2216 — integer-as-enum dispatch: `TrScript` compared with `if i == TR_SCRIPT_*` chains and indexed via `script_c_[i.0 as usize]`; a per-script array or a `match` on a real enum.
- crates/libtransmission/src/session.rs:2461-2475,2495-2509,2529-2543,2563-2577 — `if ptr.is_some()` followed by a second raw deref and `.unwrap()`; one `if let Some(cb)` read suffices.
- crates/libtransmission/src/session.rs:2088,2138,2199,2272 — hand-maintained NUL-terminated C-string shadows (`download_dir_c_`, `incomplete_dir_c_`, `script_c_`, `blocklist_url_c_`) refreshed manually in every setter; derive them on demand from the `Vec` at the C-ABI getter.
- crates/libtransmission/src/session.rs:2305-2306 — `.operator_int()` on `tr_diffserv_t` only to satisfy the C signature; a typed conversion at the FFI boundary would be cleaner.
- crates/libtransmission/src/session.rs:2402,2412,2587,2597,2636,2648,2661,2670,2679,2688,2697,2706,2715,2724,2737,2746 — explicit `return x;` in tail position copied from C++ returns; drop the `return`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/session.rs:2461-2475,2495-2509,2529-2543,2563-2577 — four near-identical callback-invoke bodies (null check, copy user_data, call); fold into one helper.
- crates/libtransmission/src/session.rs:2432-2441,2446-2453,2480-2487,2514-2521,2548-2555 — five setter bodies with the same shape (assign cb, assign user_data).
- crates/libtransmission/src/session.rs:2168-2172,2181-2187,2195-2199,2207-2216 — three-script selection repeated in `useScript`, `useScript__2`, `setScript`, `script`; one selector helper.
- crates/libtransmission/src/session.rs:1974-1978 — `torrent_queue__2` has no caller in any crate (not test-only): dead accessor.
- crates/libtransmission/src/session.rs:2420-2424 — `useAnnounceIP__2` has no caller in any crate (not test-only): dead accessor.
- crates/libtransmission/src/session.rs:1912 — `Box::new(move || func())` re-wraps a closure that `queue` could take directly.
- crates/libtransmission/src/session.rs:1875-2739 — 72 separate `impl tr_session { }` blocks, one per accessor; one block would do.
- crates/libtransmission/src/session.rs:2604-2609,2613-2618,2622-2627,2631-2638,2642-2650,2658-2663,2667-2672,2676-2681,2685-2690,2694-2699,2703-2708,2712-2717,2721-2726,2730-2739,2743-2748 — unformatted one-line `} }` closers and mis-indented bodies; formatting only.
- No TEST-ONLY items found in this range: every accessor and callback setter has a non-test caller (session.rs FFI wrappers 4981, 7848-7899; torrent.rs 3794-6403; rpcimpl.rs; peer_mgr.rs; etc.).

## COMPLEXITY
- none (highest branching is the 3-way if/else in `useScript__2` at 2181 and `script` at 2210; everything else is straight-line).

## REWRITE?
no — the range is almost entirely one-line accessors and FFI-shaped callback plumbing; the worthwhile changes are local (callback pairs, script dispatch, dead accessor `torrent_queue__2`/`useAnnounceIP__2`), not a rewrite.
