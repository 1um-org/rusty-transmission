# UNS-01 fixer note (B50)

## Changed
- rpcimpl.rs: `MAP_STORAGE`, `sync_handlers`, `async_handlers` are `std::sync::LazyLock<BTreeMap<..>>`. `MAP_STORAGE` is now built inside the LazyLock initialiser (the `is_empty` re-check and raw `*mut` return are gone); `session_accessors()` returns `&'static BTreeMap`. Callers (`get_session_fields`, `sessionSet`, `sessionGet`, handler dispatch) use shared access, no unsafe.
- To make the table `Sync` and shared-readable, `SessionGetter`/`SessionSetter` changed from `Box<dyn FnMut ..>` to `Box<dyn Fn ..>`: no accessor closure mutates captured state (the compiler accepted it unchanged). `Send + Sync` bounds were already present.
- peer_mgr.rs: `static Msec` is `const BANDWIDTH_MSEC: i64 = BandwidthTimerPeriod.count()` (duration_cast milliseconds to milliseconds is the identity). The one remaining unsafe there is the `(*this).session` deref; shim pointer `.get()` sites untouched (D-675).
- Tests (rpcimpl.rs `uns01_tests`): sync (20) and async (4) tables keep the same keys, `Some` handlers and side-effect flags; tables and `session_accessors()` readable from two threads with equal contents.

## Unsafe (grep -c unsafe)
- rpcimpl.rs 159 -> 152
- peer_mgr.rs 270 -> 270 (one unsafe block kept, its Msec `.get()` call removed; count is lines containing the word)

## Tests run (Docker, all green)
- `cargo test -p libtransmission --lib uns01`: 2 passed
- `cargo test -p libtransmission --lib rpc`: 50 passed, 2 ignored
- `cargo test -p libtransmission --lib peer_mgr`: 43 passed
- no `rpc_test` target exists in libtransmission (not run)
- `cargo build --workspace --all-targets`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --all -- --check`: clean

## Behaviour change
None.

## The rest (after A47/C49 land)
`shim::UnsafeGlobal` has no user left in this branch. Still to do: delete `shim/global.rs`, its `mod.rs` lines and the `Rc` test (mod.rs held by tracks A and C this cell). Also leftover shim pointer `.get()` sites belong to track A.
