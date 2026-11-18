# UNS-01 retire shim::UnsafeGlobal users, part 1 (B50)

- What: the three rpcimpl tables (`MAP_STORAGE`, `sync_handlers`, `async_handlers`) become `std::sync::LazyLock<BTreeMap<..>>`. `MAP_STORAGE` is built inside the LazyLock initialiser (no `is_empty` re-check, no raw `*mut` return), and `session_accessors()` returns `&'static BTreeMap`. Callers (`get_session_fields`, `sessionSet`, `sessionGet`, handler dispatch) use shared access. `SessionGetter`/`SessionSetter` change from `Box<dyn FnMut ..>` to `Box<dyn Fn ..>` so the table is shareable; no accessor mutates captured state. In peer_mgr.rs the `static Msec` (`shim::UnsafeGlobal`) becomes `const BANDWIDTH_MSEC: i64 = tr_peerMgr::BandwidthTimerPeriod.count()`; duration_cast from milliseconds to milliseconds is the identity.
- Files: crates/libtransmission/src/rpcimpl.rs; crates/libtransmission/src/peer_mgr.rs (the `Msec` hunk only); tests `uns01_tests` in rpcimpl.rs.
- Tests: `uns01_tests` (sync table 20 and async table 4 keep the same keys, `Some` handlers and side-effect flags; tables and `session_accessors()` readable from two threads with equal contents). `cargo test -p libtransmission --lib uns01`: 2 passed; `--lib rpc`: 50 passed, 2 ignored; `--lib peer_mgr`: 43 passed. No `rpc_test` target exists in libtransmission. `cargo build --workspace --all-targets`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --all -- --check` clean (Docker).
- Unsafe (grep -c unsafe, before -> after): rpcimpl.rs 159 -> 152; peer_mgr.rs 270 -> 270 (the `Msec` `.get()` call is gone, but the `(*this).session` deref keeps the count; the count is lines containing the word).
- Behaviour change: none.
- E0530 note: the DEV row rpcimpl.501 keeps the reason for the `MAP_STORAGE` name (a Rust `let` cannot shadow a static).
- Rest left and why:
  - `shim/global.rs` deletion, its `shim/mod.rs` lines and the `Rc` test: `shim/mod.rs` is held by tracks A and C this cell. Delete after A47 and C49 land. `shim::UnsafeGlobal` has no user left on this branch, so the deletion is mechanical.
  - Leftover shim pointer `.get()` sites in peer_mgr.rs belong to track A (A47, D-675 overlap ruling); this cell does not touch them.
- D-number: D-5610. Commits: ab1d75c6 (on B50).
