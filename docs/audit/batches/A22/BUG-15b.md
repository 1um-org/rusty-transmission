# BUG-15b: shim thread-safety bounds (SHIM-B1, SHIM-B2, SHIM-B5, SER-B9)

Branch A22, rebased onto `port` 1ec5cb53. Commits: 91711097 (AssertSend::new + announcer_udp.rs site), be9a54b2 (port_forwarding_upnp.rs site, after RW-28), ea205ccf (definitions, other sites, tests, logs).
The upnp commit comes before the definitions commit so that every commit compiles: the private field breaks every site that has not been converted yet.

## Changes (file:line, new numbering)
- shim/ptr.rs:83-106, 198, 222-225, 265-280 — `SharedPtr`/`WeakPtr` Send+Sync only for `T: Send + Sync`; `DeleteGuard` likewise; `with_deleter` needs `T: Send + Sync`; compile_fail doctests (SHIM-B1).
- shim/ptr.rs:372-386, 566 — `AssertSend` field private, `pub unsafe fn new` with `# Safety`; compile_fail doctest; the in-file test uses `new` (SHIM-B2).
- shim/global.rs:10-26, 67 — `UnsafeGlobal<T>` Send/Sync only for `T: Send + Sync`; compile_fail doctest; the `Rc` payload test `non_sync_payload_in_static` removed with the impl it exercised (SHIM-B5, as the review row asks).
- shim/slice.rs:180-212, 300 — `TypeMap<V: Send>` = `Mutex<Option<HashMap<TypeId, V>>>` with `with::<T, R>(init, f)` under the lock; no raw pointers, no unsafe impls, `get_or_insert_with` removed; compile_fail doctest; new test `type_map_two_threads_same_type`; `nullptr_and_typemap` adapted to `with` (same assertions).
- serializer.rs:366, 398-410 — converter storage through `TypeMap::with`: lookups copy the two fn pointers out (the converter runs with the lock released), `Converters::add` writes under the lock (SER-B9).
- rpcimpl.rs:3784, 3787 — `SessionGetter`/`SessionSetter` boxes are `+ Send + Sync` (stored in `UnsafeGlobal` MAP_STORAGE).
- AssertSend sites, each `unsafe { AssertSend::new(..) }` with a `// SAFETY:` line directly above (sites already inside an `unsafe` block or unsafe closure call `new` there), destructuring via `into_inner()`:
  announcer_udp.rs:911,915; port_forwarding_upnp.rs:513; peer_io.rs:2281,2289,2310,2316,2348,2357,2370,2379; session_thread.rs:452,456;
  torrent.rs:4153,4157,4403,4408,4430,4435,5139,5142,6037,6041,6118,6128,7606,7611,7616; torrent_magnet.rs:723,732; verify.rs:621,625; web.rs:775; webseed.rs:992,997;
  tests/cache_session_thread_test.rs:25,32; tests/cache_test.rs:106,113; tests/p6_ue_regress.rs:38; tests/peer_msgs_test.rs:44,66,246,269,279; tests/tb17_regress.rs:35,60,72,77,88,94; tests/web_test.rs:78,81.
- tests/serializer_tests.rs:746 — new GR/GM test `bug15b_converters_8_threads`.

## Behaviour change
None at runtime apart from SER-B9: converter-storage reads and writes are now serialised by a lock (upstream: an unsynchronised static).
The other changes are compile-time only: bounds, a private field, and `unsafe` at each site.

## Deviation markers
- `serializer.014` (serializer.rs:398): converter storage under a lock, read-copy of the fn pointers.
- No other markers: the bounds and the `AssertSend` sites do not change behaviour against upstream.

## Tests and evidence
- compile_fail doctests (6): `shim::ptr::SharedPtr` (2: `SharedPtr<Rc>: Send`, `with_deleter(Rc)` sent to a thread), `shim::ptr::WeakPtr` (`WeakPtr<Cell>: Sync`), `shim::ptr::AssertSend` (`AssertSend(Rc)` in safe code), `shim::global::UnsafeGlobal` (static of `Rc`), `shim::slice::TypeMap` (static of `Rc`).
  - Before: 6 FAILED, "Test compiled successfully, but it's marked `compile_fail`".
  - After: 6 ok.
- `tests::serializer_tests::bug15b_converters_8_threads`:
  - Before: passes natively; Miri SB reports "Data race detected between (1) retag write on thread `unnamed-2` and (2) retag write of type `Box<dyn Any>` on thread `unnamed-3` ... shim/slice.rs:208:18".
  - After: ok natively; Miri SB clean and TB clean.
- `shim::slice::tests::type_map_two_threads_same_type`: new API, no before run (the old API had no `with`).
- Module tests (filters shim:: serializer rpc peer_io port_forwarding_upnp session_thread torrent verify web cache p6_ue_regress peer_msgs tb17): 291 passed, 0 failed, 4 ignored.
- `cargo test --workspace --no-run`: OK.
- Doctests: 6 passed.
- fmt: OK.
- line-check: OK on the 13 changed files that have `//@ upstream:`.
- count-unsafe.sh: rc 0 (every unsafe has a SAFETY line).
- clippy: clean except `difftest` (see Deferred).
- Logs:
  - ci-logs/gr-A22-BUG-15b-before.log
  - ci-logs/gr-A22-BUG-15b-after.log
  - ci-logs/gm-A22-BUG-15b-before-sb.log
  - ci-logs/gm-A22-BUG-15b-after-sb.log
  - ci-logs/gm-A22-BUG-15b-after-tb.log

## unsafe counts (`grep -c unsafe`, port 1ec5cb53 -> A22; PD-8 exception: one `unsafe` block per AssertSend site)
shim/ptr.rs 19->22, shim/global.rs 5->4, shim/slice.rs 8->3, serializer.rs 3->2, rpcimpl.rs 113->113, announcer_udp.rs 118->119, peer_io.rs 59->61, port_forwarding_upnp.rs 12->13, session_thread.rs 22->23, torrent.rs 322->330, torrent_magnet.rs 7->8, verify.rs 5->6, web.rs 168->169, webseed.rs 91->92, tests/cache_session_thread_test.rs 5->6, tests/cache_test.rs 5->6, tests/p6_ue_regress.rs 2->3, tests/peer_msgs_test.rs 10->14, tests/web_test.rs 1->2, tests/serializer_tests.rs 0->0, tests/tb17_regress.rs 9->12. Total 984 -> 1008.
The shim/ptr.rs count includes doc-comment mentions of `unsafe`.

## difftest_peer fallout (OWNER-approved, file added to the A list)
tools/difftest/src/bin/difftest_peer/session_modes.rs:393, 396, 656, 659 (new numbering): `#[allow(clippy::arc_with_non_send_sync)]` with a reason line on the four `Arc<Mutex<..>>` lets (`state`, `io_cell` x2, `result`); `SharedPtr<tr_peerIo>` is no longer Send/Sync. Rc<RefCell> was not used: the cells are shared between the test thread and the session thread (`on_session` closures), so a non-atomic count would race. Clippy -D warnings on the whole workspace, fmt and `cargo build -p difftest --bins` pass: ci-logs/clippy-A22-BUG-15b-2.log.
