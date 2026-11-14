# RF3c-3: residuals of VC3c-2 and VC3c-1

VC3c-2:
- inout.rs open_files reused after add_file_created: done. The pointer is re-derived from the session each loop pass (DEV inout.006).
- cache.rs read_block `&mut self` across tr_ioRead: done. It is now `unsafe fn read_block(this: *mut Cache, ...)`; inout.rs passes a raw pointer (DEV cache.005). Miri (§12) still the final check.
- verify.rs self_ptr from `&mut self`: done. `add` and `remove` are unsafe fns taking `*mut tr_verify_worker`; the thread pointer comes from the caller (DEV verify.004). No Box leak is possible without an owner, so the worker must be pinned by the caller. This also covers item 4.
- verify.rs unlocked mediator SAFETY text (item 5): done (wording in the SAFETY line). Tag/SAFETY order (item 6): done. Stale SAFETY line in inout.rs (item 7): done.
- verify.rs set rebuild (item 8, suggestion): not done; kept as a documented gap.
- UPSTREAM_BUGS.md UB-inout-001 wording: done ("stale contents").

VC3c-1:
- peer_socket.rs tag/SAFETY order: done.
- bandwidth.rs trailing tag: done; DEV bandwidth.001 line is now 958.
- peer_common.rs `pub use`: done, replaced by a `[no-equivalent: free function; ...]` tag (the re-export had no users).

DEV ids new: cache.005, inout.006, verify.004.
Evidence: ci-logs/ci-run-p2w3-RF3c-3.log ends CI PASSED; ci-logs/pass-compare-p2w3-RF3c-3.txt 274/274.

## RF3c-4

- verify.rs worker pin (VR3c major): done. `new()` returns `*mut tr_verify_worker` via `Box::into_raw`; `Drop` replaced by `unsafe fn destructor(this)` that waits with field places and reclaims the Box; `Default` removed (no users). DEV verify.005.
- Set-rebuild gap reason recorded in the gap tag and DEV verify.004: done.
- UPSTREAM_BUGS.md UB-inout-001: severity moved to its own `- severity: minor` line: done.
Evidence: ci-logs/ci-run-p2w3-RF3c-4.log (CI PASSED), ci-logs/pass-compare-p2w3-RF3c-4.txt (274/274).

## RF3c-5

- (a) unlocked poll in the destructor: translation kept; UB-verify-001 added with `[upstream-bug: UB-verify-001]` anchor and an accurate SAFETY line. Done.
- (b) current_node_ aliasing: the thread takes one raw node pointer and borrows only the mediator_ field; DEV verify.006. Done.
- (c) no change.
Evidence: ci-logs/ci-run-p2w3-RF3c-5.log (CI PASSED), ci-logs/pass-compare-p2w3-RF3c-5.txt (274/274).

## RF3c-6

At 46cca64 the site formed a whole-node `&mut` after the lock (`current_node_.as_mut().unwrap() as *mut Node`). Now the node pointer is taken under verify_mutex_ (verify.rs:530) and, after the unlock, only the mediator_ field is borrowed (verify.rs:538):

```
                node = unsafe { (*this).current_node_.as_mut().unwrap() as *mut tr_verify_worker__Node };
            let mediator: *mut dyn tr_verify_worker__Mediator = unsafe { &mut **(*(&raw mut (*node).mediator_)).as_mut().unwrap() as *mut dyn tr_verify_worker__Mediator };
```

DEV verify.006 text corrected and now cites verify.cc:155 (46cca64 had not fixed it). Evidence: ci-run-p2w3-RF3c-6.log CI PASSED; pass-compare-p2w3-RF3c-6.txt 274/274.
