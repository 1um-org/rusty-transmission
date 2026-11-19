# RW-12 handshake.rs state machine (A59, fixer note)

last-1to1:3839a956 (`git log -1 --format=%h 83ae89c4 -- crates/libtransmission/src/handshake.rs`)

## What changed
- handshake.rs is declared rewritten (PLAN.md section 4): both sections carry `//@ rewritten-from:` (handshake.h, handshake.cc), the `//|` mapping is gone, line-check skips it. LEDGER note for paperwork: `1:1 mapping dropped (RW-12), last-1to1:3839a956`, line_checked = n/a (rewritten).
- Typed `tr_handshake__State` enum (was a u8 newtype with 11 consts) with `name()`; `Step { Now, Later, Done(bool) }`; one `step()` dispatch, 11 `read_*(&mut self, io: &mut tr_peerIo) -> Step` methods (were `unsafe fn(*mut Self, *mut tr_peerIo)`).
- Trampolines (`can_read`, `on_error`, timer) borrow handshake and io, step, drop both borrows, and only then call `on_done` through a `Finish` value that owns the callback and the result (so on_done runs with no borrow of the handshake alive, once; later calls get the no-op callback as before).
- Messages built as `Vec<u8>` with `to_be_bytes` (StackBuffer/add_uint* gone); `cstr_to_sv` replaced by a NUL split; `build_handshake_message` returns `Option<Vec<u8>>`.
- Public API unchanged: `tr_handshake::new(*mut dyn Mediator, SharedPtr<tr_peerIo>, mode, DoneFunc) -> Box<Self>`, Mediator trait, Result, TorrentInfo, constants, `pad_len_from_buffer_size`. No edits to peer_mgr.rs, peer_io.rs, session_modes.rs (compiled without changes).
- Wire behaviour: same write order and granularity (req1+xor written in the clear, then encrypt_init, then VC/provide/pad/IA message; plaintext select reply before encrypt_disable). Verified by the golden tests.

## Unsafe (count-unsafe method)
handshake.rs 44 -> 8 (ci-logs/unsafe-A59-RW12-after.log); handshake_test.rs 11 -> 11 after the review fix-up (the golden tests' recv helper now goes through safe `sys_net::sys_recvfrom`, with a zeroed-free `sockaddr_storage` from `tr_socket_address::to_sockaddr__2()`). Remaining 8 in handshake.rs, all with SAFETY notes:
- ctor (3): Box::into_raw/from_raw (the address is registered with the io callbacks and the timer; API returns Box<Self>), and the init block dereferencing the own pointer and the io.
- timer closure (1) and `timeout_finish` io deref (1).
- `can_read` / `on_error` trampolines (2): the extern fn pointer type of peer_io.rs hands raw pointers.
- mediator accessors (2): `mediator_` stays a raw pointer because `new` takes `*mut dyn Mediator` (peer_mgr.rs not editable). Deferred: owning the mediator needs an API change in peer_mgr.rs/RW-15; the 3 ctor/trampoline sites need peer_io.rs callbacks taking `&mut`/ids.
- Known risk kept (as before): `io.reconnect()` is called while the handshake and io are borrowed; it does not call back into the handshake synchronously.

## DEV tags (for paperwork)
Kept in code: handshake.001, .002, .003, .154, .202, .203, UB-handshake-101/102. Dropped with their lines (rows to withdraw as superseded by RW-12): handshake.101-114, .151-153, .155, .201 (the raw-pointer protocol of done/fire_done is replaced by Finish).

## Tests
- 9 new golden tests `HandshakeTest_rw12_*` (all pass on the base commit before the rewrite: ci-logs/gr-A59-RW12-golden-base.log, 17 passed): plaintext incoming reply bytes, plaintext outgoing first bytes, MSE outgoing wire bytes (Ya, req1, xor, decrypted VC/provide/PadC/IA/handshake, then completion), MSE incoming wire bytes (Yb, VC/select/PadD/handshake reply), bad protocol prefix, encryption-required rejects plaintext, wrong info hash, connected to self, peer hangup (on_error). Each asserts on_done fired exactly once with the right result.
- After: `cargo test -p libtransmission --lib handshake -- --test-threads=4`: 17 passed (7 existing HandshakeTest cases, 9 golden; the filter also matches one peer_msgs_test case), run twice (ci-logs/test-A59-RW12-handshake.log). Existing assertions untouched.
- `cargo build --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`: clean (ci-logs/*-A59-RW12-*.log). line-check on handshake_test.rs OK. Not run here: devcheck (needs DEV row updates), GPe (cell gate).

## Review fix-up
1. HIGH: the timer closure no longer calls a `&mut self` method that fires `on_done`. `timeout_finish(&mut self) -> Finish` traces and builds the Finish; the closure does `let f = unsafe { (*this_ptr).timeout_finish() }; f.fire();` so the borrow ends before `on_done` (which may free the handshake). Unsafe count unchanged (8 / 11).
2. Struct field order restored to the base order (reverse of upstream declaration), teardown timer, io, on_done, dh as before.
3. Test recv through `sys_net::sys_recvfrom`; handshake_test.rs back to 11 unsafe.
4. DEV tags: all already present in the code at this head (handshake.001 :187, .002 :252, .003 :258, .154 :395 in `finish`, .202 + UB-handshake-101 in read_yb, .203 + UB-handshake-102 in read_ya); nothing added. Line numbers shift with this commit, so paperwork re-points locators from the file. devcheck (real upstream copy root, module handshake): 19 findings, all c-anchor, exactly the rows to withdraw (.101-.114, .151-.153, .155, .201); a-id, b, d, e, f all 0.
5. KISS: `read_vc` and `read_pad_a` share `skip_to` (enum `Scan { Found, Later, Missing }`); same trace text; `read_peer_public_key` returns bool.
- New test `HandshakeTest_rw12_timeout_fires_on_done_once_with_failure`: a hand-fired manual timer (Rw12TimerMediator) expires the handshake; on_done fires once with is_connected=false, nothing read, no peer id; a second expiry and a later peer handshake do not fire it again (exactly once). Reconnect fallback (uTP, outgoing, AwaitingYb) not tested: it needs a uTP io, not feasible with the socketpair fixtures.
- Tests: `cargo test -p libtransmission --lib handshake -- --test-threads=4` 18 passed, twice (ci-logs/test-A59-RW12-handshake.log); build, clippy -D warnings, fmt clean.
- Residual for DEV .201 / paperwork: raw `this_ptr` stays in the timer and io callbacks (peer_io.rs callback type hands `*mut c_void`), and `Box::from_raw` in the ctor rebuilds a Box from a pointer the callbacks also hold (aliasing a Box<Self> with the registered raw pointers); the callbacks never run while a Box borrow is live, but a Box move/retag is formally a risk until the io callback API takes ids or Rc.
