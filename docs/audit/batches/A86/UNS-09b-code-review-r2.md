# UNS-09b rest round 2, code review (A86, worker 86-10 opus)

Diff `a378dafa..04e487f1` (one commit, 04e487f1). Answers round-1 review L2 items a/b/c. Read-only review; no tests
re-run (the fixer's r2 logs cover the touched filters and the full-file ASan groups).

**Verdict: ACCEPT. 0 BLOCKER, 0 HIGH, 3 LOW.**

## (1) Pointer provenance
- `new` (peer_msgs.rs:1108) now only builds the value: no pointer to the object is taken or stored in it (`tor_` is a
  pointer to the torrent, `base` reads `io_in` only). The value is moved into `Box::new` inside the
  `from_box_cyclic` closure (peer_msgs.rs:5077), then the Box (not the pointee) moves into the `Arc`. No pointer
  exists before that, so no move can invalidate one.
- `this_ptr` (peer_msgs.rs:5082) is `ret.get_unsized()`, i.e. `&raw mut **a.get()` (shim/ptr.rs:35), derived from
  the final allocation. Every pointer handed out in the body comes from it: `set_callbacks(.., this_ptr)` (io
  userdata); the sends only queue bytes (`write_bytes` -> `flush_outbuf_soon`, peer_io.rs:1877) and store nothing.
  The `&mut` autorefs in `(*this_ptr).method()` are children of `this_ptr`'s tag and end with each call, so the io's
  copy (same tag) stays valid under Stacked and Tree Borrows. No `&`/`&mut` to the object is live while the
  SharedPtr pointer is used; `ret` holds only the Arc.
- This removes the old `Box::from_raw` retag after `set_callbacks` (the into_raw/from_raw form, as still in A52's
  72bb8426 for peer_io `new`), which popped the tag registered with the io. Stricter than the A52 form; matches
  peer_io.rs:955 (`from_box_cyclic`).
- Pex timer (peer_msgs.rs:2640-2651): the closure's pointer is `strong.get_unsized()` from a fresh lock, derived from
  the same Arc; the `dyn -> tr_peerMsgsImpl` cast is sound (weak_this exists only on tr_peerMsgsImpl, built only by
  create_with_sink).

## (2) Behaviour
- Construction order: base/fields, then ltep handshake, bitfield, dht port, `set_callbacks`,
  `update_desired_request_count`, `update_active`: same statements, same order, same conditions. The only thing
  between them that moved is the Box/Arc wrap, which has no observable effect.
- Drop order: `from_box` and `from_box_cyclic` both give `Slot::Boxed(Arc<UnsafeCell<Box<dyn>>>)`; struct field
  order unchanged; `Drop for tr_peerMsgsImpl` (peer_msgs.rs:1176) unchanged. Same.
- weak_this set during the body: the only lockers are `did_write` (:4239), `can_read` (:4274) and the pex timer.
  The io callbacks are registered by the body's `set_callbacks` after all sends; the sends do not flush
  synchronously (`flush_outbuf_soon` defers); `update_desired_request_count` / `update_active` (:1643, :1507) only
  compute and `set_active`. Nothing in the body reaches a lock. Even if one did, the lock would now return a live
  strong handle (refcount 1 -> 2 -> 1), which is upstream's `shared_from_this` intent; nothing reads `use_count`.
- Pex timer, peer gone: the timer is owned by the peer (`pex_timer_`) and is disarmed by its drop; the timer bridge
  waits for a running callback from another thread (timer_ev.rs:679). In the single-thread case the tick cannot run
  after the peer is gone: identical to the old code. In the drop-in-progress window (strong 0, timer not yet
  dropped), `lock()` returns null and the tick is skipped, where the old raw pointer would be use-after-free:
  strictly safer. Peer alive: same call (`send_ut_pex`), plus a keep-alive across it. `send_ut_pex` only reads the
  swarm and queues bytes (:2743), so it does not remove the peer synchronously; the keep-alive changes nothing
  observable.

## (3) Unsafe booking (D-685)
`unsafe-A86-UNS09b-after.log` vs `-r2-after.log` differ in exactly two lines: peer_msgs.rs 35 -> 33 (SAFETY
40 -> 39), TOTAL 1779 -> 1777 (1835 -> 1834). Site check: before = `new` body block, `Box::from_raw`,
weak_this write, base read, pex closure; after = create_with_sink body block, base read, pex closure. Removed 2
(weak_this write, from_raw), moved 1 (body, new -> create_with_sink), added 0: correct, nothing hidden in a helper.
SAFETY comments: :5083 true (after `set_callbacks` the io holds a pointer, not a reference; "references" holds);
:2649 true. :2644 is a SAFETY line above a closure, not an unsafe block (see L2).

## (4) Files, line-check, evidence
Changed: peer_msgs.rs, the fixer note, four ci-logs (`test-A86-UNS09b-r2-after.log`, `-r2-asan.log`,
`-r2-checks.log`, `unsafe-A86-UNS09b-r2-after.log`). No test file touched. `//|` lines of the body kept in `new` in
upstream order; the moved code carries `// C++:` comments; `-r2-checks.log`: fmt, clippy -D warnings, line-check
(`OK peer_msgs.rs (2 sections, 2417 lines)`), devcheck 0 findings, all rc 0. `-r2-after.log`: 130 passed, 0 failed,
rc=0 (same count as round 1). `-r2-asan.log`: peer_msgs_test 35 ok, rw15b_regress 20 ok, harness-leak exits as
accepted by the script, rc=0. Consistent with the note.

## Findings
L1 (LOW, records). DEVIATIONS.md rows now false: `DEV peer_msgs.303` (line 750) says `new` returns `Box<Self>`, is
moved into `SharedPtr::from_box`, `weak_this` set from `downgrade()`, and the Box move retags under Stacked Borrows
(Miri list); `DEV peer_msgs.300` (line 747) says weak_this is "filled by create" and set to `WeakPtr::new()` in the
ctor. Required (paperwork, not this diff's files): rewrite 303 to "`new` returns `Self` taking `weak_this`;
create_with_sink builds with `SharedPtr::from_box_cyclic` and runs the ctor body on the pointer from the final
allocation (UNS-09b r2); no Box retag" and drop the Miri-list clause; fix 300's "filled by" clause accordingly.

L2 (LOW, code comments). peer_msgs.rs:2644 is a `// SAFETY:` line on the `.create__2(` call, which has no unsafe block
(the real one is :2649 with its own SAFETY); it inflates the SAFETY count by one. peer_msgs.rs:5074 doc comment
"the body of `create` (moved here unchanged)" is no longer true: it now also holds the ctor body. Required: turn
:2644 into a plain comment (or drop it) and amend :5074 to "... plus the tr_peerMsgsImpl ctor body (UNS-09b)".

L3 (LOW, records). The pex timer now captures a weak handle and locks it per tick instead of upstream's `[this]`
(peer-msgs.cc, `create([this]() { send_ut_pex(); })`, peer_msgs.rs:2602): a keep-alive across the call and a
skip once the peer is gone. Behaviour-safe (see (2)), but it is a deviation with no tag or row. Required: a
`[deviation: peer_msgs.<n>]` tag at :2640 and its DEV row (category as the other UNS rows), or fold it into the
rewritten 303.

## Verdict
ACCEPT: provenance is correct, construction and drop order unchanged, early weak_this unobservable, timer failure
path equal to or safer than before, booking right. L1-L3 are records/comments for the paperwork step.
