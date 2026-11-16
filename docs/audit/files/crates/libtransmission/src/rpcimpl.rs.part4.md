# crates/libtransmission/src/rpcimpl.rs lines 4003-5336
lines: 1334 | unsafe: 22

## BUG?
- crates/libtransmission/src/rpcimpl.rs:4058,4409,4507 — `val as usize` on an i64 RPC value wraps negative input (e.g. -1) to a huge usize with no range check; the C++ implicit int64-to-size_t conversion does the same, so this is inherited rather than introduced.
- crates/libtransmission/src/rpcimpl.rs:4098,4209,4229,4249 — `val as u16` silently truncates the idle limit, both peer limits and the peer port (e.g. 65536 becomes 0) with no validation; upstream narrows implicitly as well.
- crates/libtransmission/src/rpcimpl.rs:4369 — `val as i32` wraps queue-stalled minutes beyond the i32 range; this matches the C++ static_cast<int>, so it is inherited, not introduced.
- crates/libtransmission/src/rpcimpl.rs:5234,5275 — latent panic: `callback.as_mut().unwrap()` on the empty-batch path and inside the batch closure, but tr_rpc_request_exec_batch never defaults a None callback to noop (unlike tr_rpc_request_exec_impl at 5044); no current caller passes None (rpc_server.rs:1331 passes Some).
- crates/libtransmission/src/rpcimpl.rs:5334 — latent panic: the parse-failure path calls `callback.as_mut().unwrap()` on the Option passed through from tr_rpc_request_exec__2 (5315), so a None callback aborts instead of replying.
- crates/libtransmission/src/rpcimpl.rs:5292,5315 — `pub fn tr_rpc_request_exec` and `tr_rpc_request_exec__2` are safe functions that take a raw `*mut tr_session` and dereference it via `unique_lock` (5296) without being `unsafe fn`, so a safe caller can pass a null or dangling session.

## UNSAFE
- crates/libtransmission/src/rpcimpl.rs:4790,4821,4867 — removable-with-refactor (make session_accessors() a LazyLock/OnceLock-backed static instead of a raw `*mut` to a static map) — the accesses are short-lived reads and lookups through the raw pointer; 4867 takes `get_mut` where only a shared read is needed.
- crates/libtransmission/src/rpcimpl.rs:4828,4875 — removable-with-refactor (take `&mut tr_session` / `&tr_session` in sessionSet/sessionGet instead of re-deriving the reference from `*mut tr_session` per key) — the raw session is only forwarded to the accessor closures.
- crates/libtransmission/src/rpcimpl.rs:4846,4956 — removable-with-refactor (take `&tr_session` in sessionSet/sessionClose and notify without a raw pointer) — the pointer is only forwarded to rpcNotify.
- crates/libtransmission/src/rpcimpl.rs:4938 — FFI-required — tr_strerror returns a C string that shim::cstr_to_sv must view as bytes.
- crates/libtransmission/src/rpcimpl.rs:5137,5140,5143,5155,5164,5170,5213 — removable-with-refactor (build the tr_rpc_idle_data fully in the 5134 literal and pass an owned Box or `&mut` through the handlers instead of `*mut`) — the fields are written right after Box::into_raw, and the raw pointer exists only for the handler signatures.
- crates/libtransmission/src/rpcimpl.rs:5175,5198 — removable-with-refactor (LazyLock<BTreeMap<..>> in place of shim::UnsafeGlobal with `.get()`) — the tables are built once and only read afterwards.
- crates/libtransmission/src/rpcimpl.rs:5256,5261,5268,5275 — removable-with-refactor (Rc<RefCell<..>> or Cell-based shared state instead of shim::make_shared with raw `.get()`) — the single-thread invariant lives only in the SAFETY comments, and RefCell would enforce it.
- crates/libtransmission/src/rpcimpl.rs:5296 — removable-with-refactor (accept a safe `&tr_session`-style receiver at the public boundary) — the raw receiver is kept by the D-081 guard decision, so this needs that decision revisited first.

## RUSTIFY
- crates/libtransmission/src/rpcimpl.rs:4038 — setters call C-style free functions with `tgt as *mut tr_session` (about 25 times in range), while the same table already calls methods on `tgt` directly (e.g. `tgt.set_reqq` at 4409).
- crates/libtransmission/src/rpcimpl.rs:4969,5018 — dispatch tables are held in `shim::UnsafeGlobal` global statics; a LazyLock static is the idiomatic form (see UNSAFE 5175,5198).
- crates/libtransmission/src/rpcimpl.rs:4921 — the error is reported both as a Result (matched at 4921) and by mutating a `tr_error` out-value that is checked with `operator_bool()` at 4935; returning the Err directly removes the second channel.
- crates/libtransmission/src/rpcimpl.rs:5044 — the `Option` callback is defaulted to noop and then unwrapped in every branch (5061, 5081, 5107, 5143, 5189 and others); use a non-Option callback or default it once.
- crates/libtransmission/src/rpcimpl.rs:5147 — `map.unwrap()` is repeated at 5071, 5118, 5127, 5147 and 5149 after a single is_none check, and the C++ find/end/entry_at iterator comparison is kept; `let Some(map) = ... else` plus `map.get(&TR_KEY_id)` would replace it.
- crates/libtransmission/src/rpcimpl.rs:5242 — `let mut i = 0; while i < n_requests { ...; i += 1; }` is a manual index loop; `for i in 0..n_requests` fits.
- crates/libtransmission/src/rpcimpl.rs:4757 — get_session_fields builds the set through nested `if let` levels and a manual insert loop (4786-4794); a filter_map/collect and `extend` would replace it.
- crates/libtransmission/src/rpcimpl.rs:5134 — manual memory: Box::into_raw here is freed by Box::from_raw in tr_rpc_idle_done (line 450); ownership could move as a Box through the handler chain.
- crates/libtransmission/src/rpcimpl.rs:4929,4931 — the JSON size fields use -1 as a sentinel for "unknown"; keep the wire value (RPC contract) but model the capacity as Option internally.

## DRY / YAGNI / KISS
- crates/libtransmission/src/rpcimpl.rs:4032 — the bool and i64 setter closures repeat the same `if let Some(val) = src.value_if__2::<T>() { tr_sessionSetX(...) }` shape in about 30 entries (e.g. 4035-4042, 4114-4122, 4165-4173); a small macro or helper would remove it.
- crates/libtransmission/src/rpcimpl.rs:4028,4477 — the download and seed variants duplicate each other (queue enabled 4028/4477, queue size 4048/4497, speed limit 4541/4582 and their enabled flags 4562/4603); parameterize them by direction.
- crates/libtransmission/src/rpcimpl.rs:4417,4421,4429,4665,4693 — getter closures take an unused `src` parameter; drop it.
- crates/libtransmission/src/rpcimpl.rs:4966,5015 — sync_handler_some and async_handler_some only wrap `Some(f)`, and every table entry (4971-5009, 5020-5026) is Some, so the Option and the unwraps at 5189 and 5213 are unused flexibility; store the fn pointer directly.
- crates/libtransmission/src/rpcimpl.rs:5137 — tr_rpc_idle_data is allocated with placeholder session, is_jsonrpc and callback values at 5134 and then overwritten at 5137, 5140 and 5143 with the same per-field unsafe pattern; initialize once in the literal.
- crates/libtransmission/src/rpcimpl.rs:5061 — the "build error response, then invoke the callback" expression is repeated at 5061, 5081, 5234 and 5334 with identical argument construction; one helper would cover all four.

## COMPLEXITY
- crates/libtransmission/src/rpcimpl.rs:3670 — session_accessors (in-range entries 4003-4746): one function of about 1080 lines holding about 70 table entries and about 37 if/else-if/for branch points; split by key group or generate with a macro.
- crates/libtransmission/src/rpcimpl.rs:5038 — tr_rpc_request_exec_impl: about 13 branch points, nesting depth 3, over 186 lines (5038-5224).
- crates/libtransmission/src/rpcimpl.rs:5229 — tr_rpc_request_exec_batch: 4 branch points, a while loop, and a 4-level closure nesting at 5253-5279.
- crates/libtransmission/src/rpcimpl.rs:4757 — get_session_fields: 6 branch points across three nested `if let` levels.

## REWRITE?
no — the file is a mechanical C++-to-Rust port; the issues are local (truncation guards, Option unwraps, boilerplate table entries) and can be fixed in place without redesigning the dispatch.
