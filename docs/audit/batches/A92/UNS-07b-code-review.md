# UNS-07b code review (A92, reviewer 92-R7, opus)

Commit reviewed: 0a1a70db (branch A92-U7, base f3c2ce21). Plan entry: "### UNS-07b" in docs/audit/PLAN-units-unsafe.md. Fixer note: docs/audit/batches/A92/UNS-07b-note.md.

## Verdict: FIX (4 findings)

The code change itself is correct and behaviour-neutral. The fixes are one SAFETY comment, the deviation record, and one wording claim.

## What was checked

- **Behaviour-neutral.** `rename_path_in_session_thread` calls the callback at the same point: after `mark_changed()`, once, inside `if let Some(cb)`. It gets the same values (`this`, `szold`, `sznew`, `error`) and runs on the same thread (the `run_for_torrent` closure, on the session thread). The error paths (EINVAL for invalid args or no affected files, the `renamePath` errno) are unchanged. When the torrent is gone, the callback is still never called. The closure is dropped on the session thread, and the reply is still leaked through the `ManuallyDrop` in rpcimpl.rs, as at base (UNS-07, D-9471). `tr_torrentRenamePath(..., None)` still logs and returns through `tr_return_if_fail` (torrents_test.rs:305).
- **All callers moved.** A grep of `crates/` for `tr_torrentRenamePath`, `.rename_path(`, `rename_path_in_session_thread` and `tr_torrent_rename_done_func` finds only rpcimpl.rs:1275 and the tests: c30_tor_regress, rw27_regress, rename_test, torrents_test and uns07b_regress. crates/daemon and crates/utils do not call it; utils/remote.rs only sends the RPC string.
- **No `void*` user data left.** `callback_user_data` appears only in `//|` C lines. The `*mut c_void` parameter is gone from the alias (transmission.rs:1228) and from all three functions. The test build has no unused-import warnings.
- **`//|` lines.** None moved: the diff has no added or removed `//|` lines.
- **Changed lines of existing tests.** All are listed in the note with a reason: c30 (closure plus the dropped argument), rw27 (parameter plus call), torrents_test (call), rename_test (the closure now captures the `Arc`; `into_raw`, `ManuallyDrop` and the `unsafe` are removed; call) and mod.rs. The rename_test change is also an improvement: a late callback after a timed-out wait now holds its own `Arc` clone, and no `Arc` is leaked.
- **The golden is real.** Mutation run: a second identical `cb(...)` call after torrent.rs:7844 (`rename_path_in_session_thread`) makes `uns07b_rename_callback_once_with_values_on_session_thread` FAIL ("uns07b_regress.rs:76: Expected: (2usize) == (got.len()), actual: 2 vs 4"). The test was reverted afterwards and the tree is clean. Swapped names fail too: old and new are distinct strings and are compared as an ordered tuple per call. So do a wrong error code (0 and 22 are both pinned), a wrong torrent pointer or a wrong thread. The RPC reply path through the moved `AssertSend` is covered by the rpc_test rename tests (in the `rpc` filter).
- **Tests.** `scripts/dev.sh cargo test -p libtransmission --lib -- uns07b rename c30_tor rw27 torrents rpc` gives rc 0, "test result: ok. 91 passed; 0 failed; 2 ignored", which matches the note.

## AssertSend in rpcimpl.rs: soundness

Moving the `AssertSend` into the one caller that owns the non-Send value is right, and the code is sound. Every part of `Pending` is moved into the closure. It is used only by the callback, which runs at most once on the session thread. If the closure is dropped unrun, the `ManuallyDrop` means nothing of `Pending` is dropped anywhere. The premise is the same as at base, where the `AssertSend` in torrent.rs covered the closure that held `Pending`. The SAFETY text, however, rests on a premise that is false (finding 1).

**Can the closure be `Send` without the `AssertSend`?** Not within this unit's files. `Pending` is `!Send` for two reasons:
- `session: *mut tr_session`. This could become `SessionPtr`, which is already `unsafe impl Send` in session.rs:1923.
- `callback: tr_rpc_response_func` (rpcimpl.rs:34), which is `Box<dyn FnMut(...)>` without `+ Send`.

The second is the blocker. Making it `+ Send` changes every response closure:
- rpc_server.rs:1503 captures `req: EvRequest` (a raw evhttp request).
- the batch closure at rpcimpl.rs:2336.
- the test closures.

That moves the `unsafe` into an `unsafe impl Send` for the request type rather than removing it. It would also free `owned_done` (rpcimpl.rs:2233) of its `AssertSend`. It is outside the A92-U7 file list (rpc_server.rs), so it is not required here. It is a candidate follow-on unit: make `tr_rpc_response_func` `+ Send` and `Pending::session` a `SessionPtr`, which removes both `AssertSend`s in rpcimpl.rs.

## Findings

1. **rpcimpl.rs:1266: the SAFETY premise is false.** "the reply is created on the session thread (RPC handlers run there)" is not always true. `tr_rpc_request_exec` runs the handler on the caller's thread. The rpc_test rename tests (rpc_test.rs:554 and following) call it from the test thread, so `Pending` is created there and moved to the session thread. The safety does not depend on where the reply was created. Required change: replace line 1266 with:
   `// SAFETY: \`Pending\` is !Send only through its raw session pointer and its response callback. It is moved whole into this closure (no part of it stays on the calling thread) and is used only by the callback, which \`rename_path\` runs at most once on the session thread, where \`tr_rpc_request_exec\` delivers async replies (as for torrent-add and port-test). A closure dropped unrun (torrent gone) drops nothing of it: the \`ManuallyDrop\` leaks it, as at base.`
   Keep it directly above line 1267.

2. **transmission.rs:1227 and torrent.rs:7870: the deviation record is missing.** Rewording the two `[deviation: UNS-07b]` tags to plain comments was needed for devcheck, because `UNS-07b` is not a valid id and would be an orphan tag. But the plain comments do not settle it. Dropping the C `void* user_data` parameter from the public alias and three signatures, and adding `+ Send`, is not a direct translation. DEVIATIONS.md requires a row for it, and the earlier `void*` removals have rows: tr_utp.011, peer_mgr.671, peer_msgs.477. (UNS-07 had no row because it changed no signature.) Required changes:
   - (a) Append to DEVIATIONS.md, using the next free torrent id. torrent.595 is free at the time of writing; the COORD reassigns it if RW-19b takes it first. Use a D- number from the COORD's range:
     `DEV torrent.595 | crates/libtransmission/src/torrent.rs | 7870 | p6-refactor | libtransmission/transmission.h:889, libtransmission/torrent.cc:2458 | UNS-07b: the rename callback takes no void* user data (tr_torrent_rename_done_func, tr_torrentRenamePath, tr_torrent::rename_path, rename_path_in_session_thread): the closure carries its own state and is + Send because it runs on the session thread, which removes the AssertSend in rename_path; it is called at the same point with the same torrent, old name, new name and error. D-98xx.`
   - (b) torrent.rs:7870: change `// UNS-07b: the callback is ...` to `// [deviation: torrent.595] the callback is \`+ Send\` and moves to the session thread as it is: no AssertSend`.
   - (c) transmission.rs:1227: change `// UNS-07b: the C ...` to `// [deviation: torrent.595] the C \`void* user_data\` is gone: the closure carries its own state; \`+ Send\` because it runs on the session thread.`
   - (d) Run `python3 -I tools/devcheck/devcheck.py <worktree>`; it must report 0 findings.

3. **uns07b_regress.rs:4 and note line 7: "Passes on the base" cannot be true as written.** The test uses the 4-argument closure and the 4-argument `tr_torrentRenamePath`, so it does not compile on f3c2ce21. Required change: either reword both places to "a base-signature copy (5-argument closure, `std::ptr::null_mut()` user data) passed on f3c2ce21: <test line>" with the actual result line from that run, or drop the base claim from both. The test itself needs no change.

4. **uns07b_regress.rs:57: `unwrap` on the session thread.** The golden's callback runs on the session thread and does `calls2.lock().unwrap().push(...)`. L2 bans assert or unwrap there: a panic would take down the session thread and hang the fixture instead of failing the test. Required change: replace it with `if let Ok(mut v) = calls2.lock() { v.push((t as usize, o, n, err, std::thread::current().id())); }` and keep `let _ = tx.send(());` after it. A lost push still fails the `ASSERT_EQ!(2usize, got.len())`.

No other findings. The two reworded comments are fine in content once they carry the id from finding 2. The SAFETY comment is directly above the `unsafe` (L2). No production assert or unwrap was added on the session thread (the test one is finding 4).
