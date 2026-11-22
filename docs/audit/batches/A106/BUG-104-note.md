# BUG-104 note (worker 109-B104, A106-B104, unbuilt)

Three safe functions dereferenced raw-pointer arguments. clippy never saw them: they are `pub fn` inside private modules of session.rs (the lint checks exported functions only), and `allow(clippy::all)` sits at the lib.rs root. Scan: BUG-104-class-scan.md. Lines below are at c637cc2f (before) -> A106-B104 head (after) where they moved.

## Callers and upstream (no test, tool or other-file caller exists: grep over crates/ and tools/ finds only these)

| fn | upstream | callers (c637cc2f) |
|---|---|---|
| `bandwidthGroupWrite` (session.rs:3705) | `void bandwidthGroupWrite(tr_session const* session, std::string_view config_dir)` session.cc:136 | session.rs:4533 in `tr_sessionSaveSettings(session: &tr_session, ...)` (upstream call session.cc:561). Passes the `&tr_session` it was given: valid by the reference. |
| `bandwidthGroupRead` (session.rs:3601) | `void bandwidthGroupRead(tr_session* session, std::string_view config_dir)` session.cc:74 | session.rs:4638 in `tr_sessionInitWithRPCCallback` (upstream call session.cc:608). Passes the pointer `tr_session::new_with_rpc_func` just returned. Valid: the allocation is live (freed only by tr_sessionClose) and the session thread starts after this call, so it is the only access. |
| `session_load_torrents` (session.rs:6838) | `void session_load_torrents(tr_session* session, tr_ctor* ctor, std::promise<size_t>* loaded_promise)` session.cc:1565 (queued at session.cc:1622) | session.rs:6920 only: the closure `tr_sessionLoadTorrents` posts through `SessionLoops::run`. Pointers are the caller's `session`/`ctor` and the address of the local `loaded_promise`; all live until `loaded_future.wait()` returns, which is after the closure ran (a refused post drops the closure unrun and returns 0, BUG-102). The caller of `tr_sessionLoadTorrents` already carries a `# Safety` contract. |

## Form per function

- `bandwidthGroupWrite`: (c) safe signature `&tr_session`. Upstream reads through a const pointer; the sole caller holds `&tr_session`, so no new borrow and no whole-session `&mut` arises. The inner `unsafe` block is removed.
- `bandwidthGroupRead`: (a) `unsafe fn` + `# Safety`. Upstream mutates through the pointer (`getBandwidthGroup` is non-const); a `&mut tr_session` would be a whole-session `&mut` outside the lock (RW-19d/BUG-106), and the caller has only the raw constructor result. Visibility cannot express the precondition, so the contract is stated.
- `session_load_torrents`: (a) `unsafe fn` + `# Safety`. Three pointers, one of them a promise on the caller's stack, and it runs on the session thread behind a `SessionPtr` closure: references are not possible without a whole-session `&mut`. (b) would only hide it from the lint again.

## Unsafe booking (D-685)

Blocks are moved, not new: the deref sites inside the three bodies stay as they were (Read, load) or go (Write: -1); the two call sites each gain one `unsafe` block with `// SAFETY:` standing in for the deref the callee used to hide (Read +1, load +1). Net production blocks +1 (Write -1, Read +1, load +1); the contract is now visible to the caller and to clippy. `unsafe fn` themselves are not blocks. `//|` upstream lines are unchanged. Record: DEV session.627.

## Tests

No existing test file changes (locked-lines patch: none). No new regression test: all three functions are private-module items reachable only through `tr_sessionInit*`, `tr_sessionSaveSettings` and `tr_sessionLoadTorrents`, already exercised by the existing session tests (including bug102b T8 for the load path); a compile-only test would show nothing the build does not. Unbuilt: the COORD's build is the check.
