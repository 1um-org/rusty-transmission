# RW-19b S9 code review (A98, reviewer 98-14 opus)

Reviewed: `git diff 91609e5c 9416982b` on branch A98-S9. Commits 541ce27e (goldens), b49c3b13 (code), 9416982b (note,
design r2). Docs: `RW-19b-S9-design.md` r2, `RW-19b-S9-design-review.md`, `RW-19b-S9-note.md`. Evidence:
`ci-logs/A98-S9-mutations.log`, `ci-logs/A98-S9-miri.log`, `ci-logs/A98-S9-goldens-base.log`. Upstream:
`upstream/libtransmission/webseed.cc`, `peer-mgr.cc`. Rulings: D-19045, D-19050. Lines are of 9416982b, under
`crates/libtransmission/src/` unless named. I checked everything by reading the code. Nothing was built or run, and no
claim needed a run.

## Verdict: ACCEPT WITH CHANGES

The code is sound for the webseed object, given P8. The unsafe count is +2 production (RootCell::get, RootCell::get_mut),
as booked, and +2 tests. Behaviour and the order of effects are unchanged. The goldens and the mutations are real. No
existing test line changed and no `//|` line moved.

Three must-fix items:
- two SAFETY texts are not true as worded (F1, F2);
- no test pins the port's lock-first order for UB-webseed-001 (F3).

None of them changes production code or the unsafe count.

Findings: Medium 3 (F1, F2, F3, all must-fix), Low 5 (F4-F8).

## Checks (no change asked)

### (1) Soundness of RootCell on every path
- **Creation.** `new` (webseed.rs:371-405) builds the value. The timer closure captures only `Arc<Core>`. Nothing in
  the object is self-referential: `tr_peer::new` (peer_mgr.rs:3979) stores pointers to the session and swarm, and
  `CStrTemp` is a `Vec`. So the move into `Rc::new` is the same kind of move the base made into `Box::new`.
  - `make_handle` (:408-412) stores `as_ptr()` only after the move. Its tag comes from `&UnsafeCell` through `Rc`'s
    deref, so it is SRW.
  - The `&Impl` from `cell.get()` on the same line is a dead SRO above it.
  - The `Box` in `create` (:751) and the push at peer_mgr.rs:2706 retag only the 8-byte handle.
  - T1 is closed.
- **Swarm through the Box.**
  - Bad piece, peer_mgr.rs:2978-2981 -> `add_strike` :2724-2745: `&mut **webseed` covers the handle. Each
    `(*peer).base_mut()` / `display_name()` / `ban()` forms one `get_mut`/`get` borrow that ends within its statement.
    The `&mut tr_peer` from `base_mut` is used for one field access.
  - `ban` -> `stop` (:443-448) reaches only the timer, the slab and the `Core.shared` mutex. Nothing reaches `Core.peer`.
  - Reads: `count_active_webseeds` :2256, the mediator :3447, `tr_peerMgrWebseed` :5045. Each is a `get()`, and
    `get_view` / `get_piece_speed` reach only the `Core.bandwidth` mutex.
  - T2 and T4 are closed.
- **Through the address `Core.peer`.**
  - `with_peer` :261-268.
  - The GotBlock arm, peer_mgr.rs:3153-3155: two one-statement `base_mut()` writes. `cancel_all_requests_for_block`
    only compares addresses (:2784 `addr_eq`), with no deref.
  - The `has_piece` closure, peer_mgr.rs:4083: a read. At :4080 the mediator's `get()` reads alongside it, and two
    shared reads are fine.
  - SentRequest and GotRej (`peer_callback_common` -> `handle(None, ..)`) and GotPieceData do not dereference the peer.
  - None of these paths overlaps a handle borrow: they run from `run_steps` / `on_idle` after `with_peer` has returned,
    and no peer_mgr caller keeps a handle reference across a call that reaches `Core`.
- **Threads.**
  - `Rc` is never cloned. There is no `Clone`, no `Weak`, and `RootCell` exposes no `Rc` method. It is created and
    dropped on the session thread.
  - The only off-thread move is bug72's `SendBox` (tests/bug72_regress.rs:44-46). It moves the single owner while
    nothing touches it and drops it back on the session thread, so no refcount operation happens off-thread.
  - `Box<dyn tr_webseed__virtual>` was already `!Send`, and the swarm already holds `Rc`s (`PeerInfoPtr`,
    peer_mgr.rs:1988). The thread status of the swarm does not change.
  - `Core` holds no `Rc`, so the `Arc<Core>` clones in the curl-thread closures are still `Send + Sync`.
  - Curl-thread `publish` (:270-275, from `on_data_received` :652): it loads the address and casts it to a raw fat
    pointer, with no retag. The swarm callback and the test callbacks (`record` rw10:31, `slow_publish` bug72:22) never
    dereference the peer for GotPieceData.
- **Drop order.**
  - When the swarm clears or drops its Vec (peer_mgr.rs:2690, swarm drop), the Box drops the handle. `Rc` then runs
    `drop_in_place`, which calls `Drop for tr_webseed_impl` (:606-617): session lock, `stop`, clear `Core.peer`, take
    bandwidth. Then the fields drop (`idle_timer_` and its `Arc<Core>`) and the allocation is freed.
  - This is the same sequence as the base Box. A curl callback inside `publish` holds the lock, so Drop waits (BUG-72),
    and the callback does not dereference the address.
- **Re-entrancy.**
  - Under `with_peer`'s `&mut`, the closures (`max_available_reqs`, `request_spans`, `partial_data_fetched`,
    `on_rejection`, `unset_span`) reach only the object, the torrent (reads), the `Core` mutexes and the session lock.
  - The one far-reaching call is `on_block`'s `write_block_in` (:599), which is P8 (see F2).
  - `request_blocks` through the handle (:700-702) queues its steps. A `get_mut` borrow never encloses a `with_peer`.

### (2) SAFETY texts
- `new` :372, :375 and `on_idle` :319 are true.
- `RootCell::get`/`get_mut` (:344, :348) and `with_peer` (:266) are not fully true: F1 and F2.

### (3) Behaviour and order of effects
- Creation: upstream ctor (webseed.cc:173-185: `set_has_all`, `start_repeating`), then `make_unique` (:512). The port
  runs `new` (the same two calls), then `make_handle`, then the Box. The timer cannot fire before the event loop runs
  again, so nothing observable lies between.
- No method body changed: the `new` / `create` / `bug72_create` hunks and the trait impls are the whole code diff.
- The handle forwards the 8 required `tr_peer__virtual` methods, and `maybe_cancel_block_request` keeps its default,
  as on the object.
- `get_view` goes to the inherent `tr_webseed_impl::get_view`.
- peer_mgr.rs is untouched.

### (4) Goldens, Miri and mutations
- **G9a** (rw10:532-553) is deterministic.
  - The whole done-function chain runs in one session-thread task: `remove_task` inside `partial_data_fetched`, then
    the inline `Block` steps.
  - So no snapshot can see `has_all` with a task still in the slab, and `!is_downloading` is stable.
  - The 30 s bound is about 15 idle periods.
- **G9b** (rw10:561-592) is deterministic at 2.
  - Round 1 is one span, one task and one range, so it gives 4 strikes.
  - The trailing `Step::Idle` starts round 2. Its first `Block` step is strike 5, so `ban` -> `stop`.
  - The remaining `Block` steps of round 2 still publish GotBlock: `Core.peer` is not cleared by `stop`, which matches
    upstream, where the block lambda holds the webseed. They only add strikes.
  - The trailing Idle returns at :311.
  - The base run observed 2.
- **Mutations.** M9a-M9f are each killed with rc 101. The failing assert tuples and run times (30 s / 60 s bounds) are
  consistent with the stated mutations. M9e and M9f pin the handle forwarding of `base` / `base_mut` / `ban`, which is
  the part S9 adds. F4 covers the base-run log form.
- **MS9a** (rw10:612-635) models the real shapes:
  - a Box move into a Vec and a reallocation;
  - the `&mut **b as *mut dyn` upcast (peer_mgr.rs:2980);
  - a protected `get_mut` borrow passed to a fn;
  - a write through `p`, then a `get()` read, then drop.

  It is clean under SB and TB. The control fails under both at the write through `p` (miri log :25, :65), which shows
  the test can tell the two shapes apart. F8 covers the log form.

### (5) Existing tests and `//|`
- The diff only appends to `tests/rw10_webseed_golden.rs` (from :472).
- 0 `//|` lines are in the diff.
- The 25 removed lines are all in webseed.rs (code and comments) or are the replaced comment lines.
- bug72_regress.rs is unchanged, and `bug72_create` keeps its signature.
- The note's D-697 statement is correct: the only edit to a committed test line is the rustfmt wrap in this unit's own
  `ws_snapshot`.

### (6) T9 and P8
- **T9** (note :90-99) is correct.
  - `on_client_got_piece_data` (peer_mgr.rs:3185-3193) writes the torrent and session from the curl thread under the
    session lock.
  - `on_idle` -> `tr_peerMgrGetNextRequests_raw` (:4079-4080) forms `&mut tr_swarm` / `&tr_torrent` with no lock.
  - It is the same at base and upstream, and the webseed object is not involved.
- **P8** (note :101-105) is correct and complete: `write_block_in` at :599 is the only call under the `with_peer`
  `&mut` that can reach far. The SAFETY text must say so (F2).

### (7) Row texts: see F5 (webseed.014), F6 (webseed.013 CORRECTION) and F7 (UB-webseed-001)

## Findings

**F1 (Medium, must-fix). The SAFETY texts of `RootCell::get` (webseed.rs:344) and `get_mut` (:348) are not true as
worded.**

Three problems:
- (a) "which are statement-scoped in the trait forwards below" is false for the forwards that return the borrow:
  - `tr_webseed__virtual::base` / `base_mut` (:667-672);
  - `tr_peer__virtual::base` / `base_mut` / `has` (:682-687, :694-696).

  Their lifetime is set by the callers. All the callers are one-expression uses (peer_mgr.rs:2731-2742, :2940-2950,
  :3447; rw10 / rw15a tests), but the text must say that.
- (b) The `has_piece` closure is listed as a `&mut T` source, but it forms a `&T`.
- (c) One `&mut T` source is missing: `Drop for tr_webseed_impl`, run by `Rc`'s `drop_in_place` when the owning handle
  drops.

Change :344 to:
```
        // SAFETY: references to the object come only from: `get`/`get_mut` (borrowck keeps them apart); the address `Core` keeps (`as_ptr`), turned into a `&mut` by `Core::with_peer` and by the swarm's GotBlock arm reached from `Core::publish` (peer_mgr.rs blocks_sent_to_client/blame writes), and into a `&` by the `has_piece` closure of `tr_peerMgrGetNextRequests_raw` (from `on_idle`), each statement-scoped on the session thread and none while a `get`/`get_mut` borrow is live; and `Drop`, which `Rc` runs only when the one handle is dropped, so no borrow from it is live. The forwards below hand `get`'s borrow to their callers (`base`, `has`), which use it within one expression (peer_mgr.rs add_strike, maybe_add_strike, the mediator's has_piece fold, count_active_webseeds, tr_peerMgrWebseed); the curl thread's GotPieceData publish never dereferences the address
```
Change :348 to:
```
        // SAFETY: as `get`, with `&mut self`: no `get` borrow is live; the address paths (`Core::with_peer`, the GotBlock arm via `Core::publish`, the `has_piece` read from `on_idle`) are statement-scoped on the session thread and none runs while this borrow (handed to the caller by `base_mut`, used within one expression in peer_mgr.rs add_strike/maybe_add_strike) is live; the curl thread's GotPieceData publish never dereferences the address
```
Count: unchanged.

**F2 (Medium, must-fix). The `with_peer` SAFETY text (webseed.rs:266) leaves out P8, and "while a step runs" names the
wrong window.**

The `&mut` lives while `f` runs, not while a step runs. One of the closures, `on_block` (:293 -> :599), calls
`write_block_in` under that `&mut`. That call is sound only given P8. The note (:101-105) and design review F5 say the S9
verdict is conditional on P8, but the SAFETY text states it unconditionally.

Replace the clause from "no reference from `RootCell::get`/`get_mut`" to the end of :266 with:
```
no reference from `RootCell::get`/`get_mut` and none formed from the published address (GotBlock arm, `has_piece`) is live while `f` runs: those are statement-scoped and none reaches `Core` (`request_blocks` queues its steps); `f` returns its `Steps` before anything is published or fetched, and reaches nothing that touches this webseed or drops its swarm, except `on_block`'s cache write, which relies on P8 (RW-19b S9 note; open until S8 lands its step form or proof)
```
Count: unchanged.

**F3 (Medium, must-fix). No test pins the port's lock-first order for UB-webseed-001.**

- `bug72WebseedDropWaitsForACallbackThatIsPublishing` (tests/bug72_regress.rs:35-98) pins only `Drop`'s lock
  (webseed.013). It still passes if `task_live` (:644) moves above the lock (:643), because its callback is already past
  both.
- `data_received_races_with_task_insert_and_remove_on_the_session_thread` (:851) never holds the session lock.
- So the upstream order (check `dead`, then lock: webseed.cc:410, :415) would survive every test. In the port, that
  mutation lets a task stopped under the lock (by `stop` / `ban` / `Drop`) still book bandwidth, publish GotPieceData
  (when `Core.peer` is non-null, e.g. after `ban`) and reset the limiter.

Add, in `mod rw10_slab_tests` after :885 (session-free, 0 unsafe, test count +1):
```rust
    /// UB-webseed-001: the curl thread checks the task's liveness only once it holds the session lock (upstream checks
    /// `dead` first, webseed.cc:410, then locks, :415). A task stopped under the lock while the callback waits for it
    /// must find nothing: no bandwidth booked, no limiter reset.
    #[test]
    fn ub_webseed_001_data_received_checks_liveness_under_the_session_lock() {
        let core = test_core();
        core.limiter(|l| l.task_started());
        let key = TaskKey { slot: 0, id: 1 };
        core.shared.lock().unwrap().live.insert(key.id);
        core.limiter(|l| l.paused_until_ = i64::MAX);
        let lock = RecursiveRawGuard::new(core.session_mutex.clone());
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        let curl = {
            let core = core.clone();
            std::thread::spawn(move || {
                let _ = tx.send(());
                on_data_received(&core, key, 100);
            })
        };
        rx.recv().unwrap();
        // the curl thread now waits for the lock (port order) or is already past the check (upstream order)
        std::thread::sleep(std::time::Duration::from_millis(200));
        core.shared.lock().unwrap().live.remove(&key.id);
        drop(lock);
        curl.join().unwrap();
        assert_eq!(core.limiter(|l| l.paused_until_), i64::MAX, "a task stopped under the lock reset the limiter");
        assert_eq!(core.bandwidth(|b| b.get_piece_speed(tr_time_msec(), TR_DOWN).base_quantity()), Some(0));
    }
```
- **Port order.** The test passes deterministically. The callback blocks at :643, then sees the key gone.
- **Mutation M9g** (move `if !core.task_live(key.id) { return; }` above `let _lock`, i.e. the upstream order). The test
  fails, unless the spawned thread does not reach the check within 200 ms. In that case it passes falsely, but it never
  fails falsely.
- The coder runs M9g in the Linux container and appends it to `ci-logs/A98-S9-mutations.log`. The test is also a Miri
  candidate: it has threads, no session and no FFI.
- Paperwork: the UB-webseed-001 row names this test (F7).

**F4 (Low). The base-mutation log does not show the mutations or the reverts.**

- In `ci-logs/A98-S9-mutations.log:1-30`, every `git` call failed with "fatal: not a git repository", and the header
  reads "base mutations on " with no commit.
- So for M9a, M9c and M9d the log has only the labels and results, with no diff and no revert check.
- The note (:38) says "every mutation reverted with cmp/diff checked". That is true only of the S9 section (:31-75).

The results are credible: distinct assert tuples, and 30 s / 60 s timings that fit the mutation. Change note :38 to:
"... each reverted; the S9 section shows each diff and the revert check, while the base section (M9a, M9c, M9d) has
labels and results only, because `git` was not available in the container". No re-run is asked.

**F5 (Low, record text). DEV webseed.014 (note :112-116): "the address comparisons in peer_mgr.rs involve BitTorrent
peers only" is not exact.**

The cancel walk (peer_mgr.rs:2784 `addr_eq(peer, muted)`) compares each BitTorrent peer with the GotBlock event's peer.
For a webseed, that peer is the object's address, and the comparison never matches (as at base). The row also leaves out
the two new trait impls on the handle.

Replace the third and fourth sentences with: "Nothing compares the two: the only comparison that sees the webseed's
address is the cancel walk in peer_mgr.rs (`maybe_send_cancel_request`, `addr_eq` with `muted`), which compares it with
BitTorrent peers and never matched before either. `tr_webseed__virtual` is implemented on the handle, and a new
`tr_peer__virtual` impl on the handle forwards the eight required methods to the object (statement-scoped)."

**F6 (Low, record text). The webseed.013 CORRECTION (note :117-118) leaves out the moved lines.**

The DEV row (DEVIATIONS.md:2221) says webseed.rs:570. The tag is now at webseed.rs:608 (`impl Drop` :606), and the second
tag at :625 (`on_partial_data_fetched`). Text: "webseed.rs:608 (`impl Drop for tr_webseed_impl` :606; second tag :625).
`Drop` is unchanged. Since RW-19b S9, `Rc` runs it when the swarm drops the webseed's `RootCell` handle, as the Box did."

**F7 (Low, record text). The UB-webseed-001 entry (note :119-129) leaves out two fields of the UPSTREAM_BUGS format
(UPSTREAM_BUGS.md:7-16).**

Add `- rust: crates/libtransmission/src/webseed.rs   (anchor: `// [upstream-bug: UB-webseed-001]`, :641)` and
`- status: open`. Extend translated-as to: "not affected: liveness is checked under the session lock, the lock `stop`
and `Drop` clear `live` under (test `ub_webseed_001_data_received_checks_liveness_under_the_session_lock`, F3). Differs
from upstream only in the race case."

**F8 (Low, evidence form).**
- `ci-logs/A98-S9-miri.log` names only the failing control. It shows MS9a clean only through the summary count
  ("1 UB, 1 clean" of 2 matched). That is enough by elimination. The next Miri log should name the clean row.
- The note cites ruling D-10402 (note :4, design r2 :223), which is in neither DECISIONS.md on `port` nor on this branch.
  The COORD records it, or the note cites D-19045 / D-19050 instead.

No change to code or tests is asked by F4-F8.

## UB-webseed-001 lock-first test: status
None exists (F3). Put it in webseed.rs `mod rw10_slab_tests` after `data_received_races_with_task_insert_and_remove_on_the_session_thread`
(:885). It needs no session and no unsafe, and it is killed by M9g (the upstream check-then-lock order).
