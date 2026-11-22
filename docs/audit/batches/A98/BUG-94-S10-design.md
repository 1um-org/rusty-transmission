# BUG-94 S10 design (A98, designer 98-12 opus; no code, no cargo)

Base: 91609e5c + S9 design and review (branch A98-D10, 3630c62f). Rust lines are of 91609e5c, `crates/libtransmission/src/`
unless named. Upstream: `upstream/libtransmission/` (4.1.4). Inputs: `RW-19b-S9-design.md` T6, sec. 8, Q3;
`RW-19b-S9-design-review.md` F2, F3 (T9), F5, Q3. Rulings: D-19045 (soundness before the count), D-19050 R1 (lowest
count among the sound forms that keep upstream's function structure and order of effects; above +6 goes to the OWNER).
Counting: D-685, `count-unsafe.sh` per file. SB/TB = Stacked/Tree Borrows.

## 0. Verdict
- **Real at base: yes, a data race (UB) and an aliasing violation, every webseed data chunk.** The curl thread runs the
  swarm's GotPieceData arm and writes torrent and session fields under the session lock only. The session thread reads and
  writes the same fields from timer callbacks that hold no lock (sec. 1, T9a-T9c).
- **Upstream: same race** (sec. 2). Curl thread, `session_->unique_lock()` webseed.cc:415-416 -> peer-mgr.cc:869,
  :922-927; the session thread's `on_save_timer` (session.cc:738-751) and `count_queue_free_slots` (:691) take no lock.
  New row **UB-peer_mgr-001**.
- **Form Q1 (chosen): the piece-data event and `got_data` go to the session thread** through `run_in_session_thread`, in
  upstream's order (publish, then `got_data`), queued ahead of the task's done function. The bandwidth booking stays on
  the curl thread (its nodes are mutex-protected). After S10 the curl thread forms no reference to and makes no access to
  the swarm, the torrent, the session's counters or the webseed object.
- **Production: +1 booked** (webseed.rs: one `unsafe` block for `tr_session::run_in_session_thread`). It **fits S10**
  (<= +6), the order of effects on the session thread is kept, and peer_mgr.rs does not change. Tests: +3..+5 (sec. 5).
- Upstream does **not** move the work to the session thread, so this is a deliberate deviation (DEV webseed.015, sec. 6).

## 1. Trace at base (who runs what; which lock; which reference is live)
Curl thread, per accepted chunk (web.rs:345-346 `cb(bytes_used)` in the curl write callback, thread made at web.rs:736):

| step | line | access | lock held |
|---|---|---|---|
| c1 | webseed.rs:602 | `RecursiveRawGuard` on `session_mutex` | session (recursive) |
| c2 | :603 `task_live` | `Core.shared` | + Shared mutex (scoped) |
| c3 | :607-610 | `notify_bandwidth_consumed` x2: webseed node, then the parents (torrent node, session top node) | + each node's `band_` mutex (bandwidth.rs:1095); sound |
| c4 | :612 `publish` -> :265 | loads `Core.peer`, calls `tr_swarm::peer_callback_webseed(peer, ev, vs)` | session |
| c5 | peer_mgr.rs:3033 -> :2131 | `tr_swarm::unique_lock(s)` **reads** `(*s).tor` (swarm field, through the swarm root copy) | session (re-taken) |
| c6 | :3040 | **reads** `(*s).tor` again; `peer` is never dereferenced in this arm | session |
| c7 | :3189 | `(*tor).bytes_downloaded_.operator_add_assign`: `&mut` of the field; **writes** `cur_` (u64) | session |
| c8 | :3191 -> torrent.rs:1489-1497 | `(*tor).set_date_active(now)`: **whole-torrent `&mut`**; writes `date_active_`, `date_changed_` (:2593), `is_dirty_` (:2617) | session |
| c9 | :3193 -> session.rs:2663, stats.rs:113-118 | `(*(*tor).session).add_downloaded`: **whole-session `&mut`**; writes `session_stats_.single_.downloadedBytes`, `is_dirty_` | session |
| c10 | webseed.rs:613 | `got_data` on `Core.shared` | + Shared mutex; sound |

Session thread: timer callbacks run with no lock (timer_ev.rs:480-482, :756-758 "no lock is held while the callback
runs"), and the work queue runs its items with no lock (session_thread.rs:701-708). Concurrent paths:

| # | session-thread path (no session lock) | live reference / access | against | model |
|---|---|---|---|---|
| T9a | webseed idle timer -> `on_idle` webseed.rs:312 -> `tr_peerMgrGetNextRequests_raw` peer_mgr.rs:4079-4084 | `sw: &mut tr_swarm` (:4079), Active once `wishlist.next` writes; `med.tor_: &tr_torrent` (:4080) live for the walk | c5/c6 foreign read of the swarm: SB pops `sw`'s Unique, TB freezes Active `sw` and the next wishlist write is UB. c7/c8 write-retag of the torrent (field, then whole): SB pops `tor_`'s SharedReadOnly, TB disables it; the next mediator read is UB | aliasing UB (SB and TB) |
| T9b | save timer -> `on_save_timer` session.rs:5220-5248 -> `save_resume_file(&mut self)` torrent.rs:6590-6604; `stats().save_if_dirty()` stats.rs:350-362 | whole-torrent `&mut`, whole-session `&mut` (`stats(&mut self)` :2634); reads/writes `is_dirty_`, reads `bytes_downloaded_`, `date_active_`, `session_stats_` | c7-c9 write the same fields | **data race** (non-atomic write/write and read/write with no happens-before) |
| T9c | queue pump -> `count_queue_free_slots` session.rs:5071 -> `idle_seconds` torrent.rs:1796-1806 | `&tr_torrent`; reads `date_active_` | c8 | data race (read/write) |
| T9d | any session-thread code holding `&mut tr_session` across a call (e.g. `on_block` webseed.rs:557, RPC handlers) | protected whole-session Unique | c9 whole-session `&mut` retag from the curl thread | aliasing UB (SB) |

Concrete interleaving (T9b, deterministic shape, needs only a webseed transfer and a save tick):
1. Session thread, save timer: `save_resume_file` reads `is_dirty_ == true` (torrent.rs:6594).
2. Curl thread: chunk arrives; c1 takes the session lock (free: the session thread does not hold it); c8 writes
   `date_active_ = now`, `is_dirty_ = true`; c7 writes `bytes_downloaded_.cur_`.
3. Session thread: `set_dirty(false)` writes `is_dirty_` (write/write race with step 2), then `resume::save` reads
   `bytes_downloaded_` and `date_active_` (read/write race).
Effect beyond UB: the dirty mark of step 2 is lost, so the resume file can miss the chunk's bytes and activity date until
the next unrelated change; on a 32-bit target the u64 `cur_` read can tear. T9a happens on every idle tick that requests
while a chunk arrives (the curl thread is not stopped by `on_idle`, which takes no lock).

The webseed object itself is not involved (`peer` is not dereferenced in the arm), as S9's review F3 says.

## 2. Upstream
- Curl thread: `onDataReceived` web.cc:500-504 (asserts the curl thread) -> `add_data` :367-377 -> `on_data_received`
  webseed.cc:408-417: `session_->unique_lock()` :415, `got_piece_data` :416 -> :250-257 (bandwidth, `publish`, `got_data`)
  -> `peer_callback_webseed` peer-mgr.cc:865-880 (`s->unique_lock()` :869) -> `on_client_got_piece_data` :922-927
  (`bytes_downloaded_ +=` :924, `set_date_active` torrent.h:712-718, `session->add_downloaded` session.h:925).
- Session thread, no lock: `tr_session::on_save_timer` session.cc:738-751 -> `tr_torrent::save_resume_file`
  torrent.cc:1730-1740 (`is_dirty()`, `set_dirty(false)`, `tr_resume::save` reads `bytes_downloaded_.ever()`
  resume.cc:1093 and `date_active` torrent.cc:2628); `stats().save_if_dirty()`; `count_queue_free_slots`
  session.cc:691 -> `idle_seconds` torrent.h:883 reads `date_active_`.
- **Verdict: same race upstream** (C++ data race, UB). Not a port artefact. Also upstream's `connection_limiter`
  (`got_data` on the curl thread, `slots_available` in `on_idle` on the session thread, plain fields) races; the port
  already has it behind `Core.shared`.
- UPSTREAM_BUGS row (append):
```
## UB-peer_mgr-001
- upstream: libtransmission/peer-mgr.cc:924
- rust: crates/libtransmission/src/webseed.rs   (anchor: `// [upstream-bug: UB-peer_mgr-001]`)
- kind: race
- what: a webseed's data callback runs on the curl thread (webseed.cc:408-416) and publishes ClientGotPieceData; peer_callback_webseed (peer-mgr.cc:869-873) then writes tor->bytes_downloaded_, tor->date_active_/date_changed_/is_dirty_ and the session stats (peer-mgr.cc:922-927) under the session mutex.
- why-bug: the session thread reads and writes the same fields without that mutex (tr_session::on_save_timer session.cc:738-751 -> save_resume_file torrent.cc:1730-1740, stats().save_if_dirty(); count_queue_free_slots session.cc:691 -> idle_seconds), so the accesses race; a dirty mark set by the curl thread can be lost by set_dirty(false).
- translated-as: not faithful: fixed in audit (BUG-94, S10): the event and got_data run on the session thread (DEV webseed.015)
- status: open
```
  The anchor goes on the hand-off line in `on_data_received`, next to `// [deviation: webseed.015]`.

## 3. Forms costed (production unsafe, booked)
| form | what | Δp | sound | structure / order | verdict |
|---|---|---|---|---|---|
| F0 | doc only | 0 | no (T9a-T9d) | - | rejected (D-19045) |
| L lock the readers | the save timer, queue pump, `on_idle`, every unlocked torrent/session reader take the session lock | 0 | only where every reader is found; T9a also needs `on_idle` under the lock | adds locks upstream does not have, open-ended list (RPC, resume, queue, stats), contention with the curl thread | rejected |
| A atomics | `bytes_downloaded_`, `date_active_`, `date_changed_`, `is_dirty_`, stats counters as atomics; `set_date_active(&self)`, `add_downloaded(&self)` | 0..+2 | data race gone; T9a (`(*s).tor` read under `&mut tr_swarm`, torrent write-retag under `&tr_torrent`) stays unless the arm is rewritten raw-field-only | changes 1:1 struct fields and dozens of lines in torrent.rs, session.rs, stats.rs, resume.rs | rejected |
| **Q1 hand-off** | `on_data_received` keeps c1-c3 on the curl thread and queues `[Publish(GotPieceData), GotData]` through `run_in_session_thread` | **+1** | yes (sec. 4.2) | upstream functions kept; order kept (sec. 4.3) | **chosen** |
| Q2 | Q1, `got_data` stays on the curl thread | +1 | yes | the session thread can see `got_data` before the counters, the reverse of upstream | not taken (order) |
| Q1b | Q1 plus a cross-thread queue handle in `Core` (an `Arc` of the session thread's work queue and event), so the curl thread never forms `&mut (*session).session_thread_` | +3..+4 (session_thread.rs: event pointer `Send`/`Sync` +1..+2, `event_active` +1, plus Q1's +1) | yes, also closes R1 for this caller | new API in session_thread.rs | not taken here: R1 is the shared session.603 pattern, one fix for all callers (sec. 7) |

## 4. Form Q1 (coder detail)
### 4.1 Code (one hunk, webseed.rs `on_data_received`, base :595-614)
```rust
/// Data callback of the curl thread, under the session lock. It forms no reference to the webseed object, the torrent or
/// the session: the task's liveness, the bandwidth node and the limiter live in `Core` behind their own mutexes, and the
/// piece-data event (which the swarm turns into torrent and session counters) and `got_data` run on the session thread,
/// in upstream's order and ahead of the task's done function, which the web mediator queues after the data (BUG-94).
fn on_data_received(core: &Arc<Core>, key: TaskKey, n_bytes: usize) {
    if n_bytes == 0 {
        return;
    }
    // [deviation: webseed.010]
    let _lock = RecursiveRawGuard::new(core.session_mutex.clone());
    // (S9's `// [upstream-bug: UB-webseed-001]` anchor stays here)
    if !core.task_live(key.id) {
        return;
    }
    let now = tr_time_msec();
    core.bandwidth(|b| {
        b.notify_bandwidth_consumed(TR_DOWN, n_bytes, false, now);
        b.notify_bandwidth_consumed(TR_DOWN, n_bytes, true, now);
    });
    // [deviation: webseed.015]
    // [upstream-bug: UB-peer_mgr-001]
    let core2 = core.clone();
    // SAFETY: the session outlives the torrent and so every webseed and every closure queued for it (the session thread is joined, and its queue dropped, before the session is freed), as upstream; the call uses the `session_thread_` field through a place, as the web mediator's done hand-off does (session.603); the closure owns an `Arc<Core>` and a byte count and reaches the webseed only through `Core::publish`, which finds nothing once `Drop` has cleared the address
    unsafe {
        tr_session::run_in_session_thread(
            core.session as *mut tr_session,
            move || run_steps(&core2, vec![Step::Publish(tr_peer_event::GotPieceData(n_bytes as u32)), Step::GotData]),
            (),
        )
    };
}
```
- The event is built inside the closure, so the closure holds `Arc<Core>` and a `usize` only: `Send` without a new
  `unsafe impl` (`Core` is already `Send + Sync`: the data closure that holds it is `Box<dyn FnMut(usize) + Send>`,
  web.rs:115).
- `Step::GotData` (:200-201, :296) has no producer at base; this gives it one, with its own doc ("After the piece-data
  event"). `run_steps` and the `Step` enum do not change.
- No lock is added inside the closure: on the session thread `Drop` cannot interleave, and the swarm callback takes the
  session lock itself (peer_mgr.rs:3033, upstream :869).
- No task-liveness re-check inside the closure: the data arrived while the task was live (checked under the lock), and
  upstream counts it at that moment. Only the webseed's liveness is re-checked (`publish` loads `Core.peer`).
- Lock order: curl thread holds the session lock, then the work-queue mutex (session_thread.rs:573, statement-scoped).
  The drain (:701) takes only the work-queue mutex and runs the items after releasing it, so no cycle.
- Text-only updates (0 unsafe) in S9's lines, located by content after S9 lands:
  - the doc line S9 adds on `pub type tr_peer_callback_webseed` (base :34; S9 Q3/F3): "every event of a webseed is
    published on the session thread (BUG-94)"; drop "ClientGotPieceData arrives on the curl thread";
  - S9's `with_peer` SAFETY (:258) and `RootCell::get`/`get_mut` SAFETY (S9 F2 (a), (c)): drop the clause on the
    curl-thread GotPieceData publish through `r1`; after S10 there is no curl-thread use of `r1`.

### 4.2 Why Q1 is sound
- Curl thread after S10: c1-c3 (session mutex, Shared mutex, bandwidth node mutexes) and the queue push. It reads no
  swarm, torrent, session counter or webseed memory. T9a-T9d lose their curl-thread side.
- Session thread: the closure runs from `on_work_available` (session_thread.rs:690-708) at the top of an event-loop turn,
  so no `&mut tr_swarm`, `&tr_torrent` or `&mut tr_session` is live; `peer_callback_webseed` writes the counters on the
  thread that also runs the save timer, the queue pump and `on_idle`. That is the same context as the existing
  `Step::Block` closure (webseed.rs:279-290), which publishes GotBlock from a queued closure.
- Liveness: the closure holds `Core` by `Arc`. If the webseed is dropped before the closure runs, `Drop` has cleared
  `Core.peer` (:575) and `publish` returns; `got_data` touches only `Core.shared`. If the webseed lives, its swarm lives
  (the swarm owns it), so `vs` is live, as for `Step::Block`. At session close the queue is dropped unrun after the
  thread is joined (session_thread.rs:535-539).
- With S9 W2: `Core.peer` is the root-cell address; the closure dereferences nothing itself; the swarm's GotPieceData arm
  does not dereference `peer` (peer_mgr.rs:3036-3041). No handle `get`/`get_mut` is live at the top of a loop turn.
- With S8a (`Step::CacheWrite` in `on_block`): S10 adds no step kind and does not touch `on_block`, the `Step` enum or
  `run_steps`. The queued closure never runs inside `on_block`'s borrow or a `CacheWrite` step (top-level queue item),
  so P8 (S9 review F5) is unaffected. Side effect: S8a's cache-write paths (flush, `tr_ioWrite`, error paths that set
  torrent state) no longer race with curl-thread torrent writes.
- Precondition **P10**: a webseed fetch's done function runs on the session thread (production `WebMediator::run`
  session.rs:4433-4444 queues it). A test mediator with the inline `run` (web.rs:172-174) would run
  `task_finished` on the curl thread before the queued `got_data`, so `TR_ASSERT(n_tasks_ > 0)` (webseed.rs:81) could
  fire for the last task. No webseed test uses such a mediator (S9 review F2, grep). Q2 removes P10 but reverses the
  order (sec. 3); not taken.

### 4.3 Order of effects on the session thread
| step | upstream (curl thread, under the lock) | S10 (session thread) |
|---|---|---|
| chunk k: bandwidth booked | at once | at once, curl thread (unchanged) |
| chunk k: counters (GotPieceData arm), then `got_data` | at once, unordered against session-thread readers (the race) | one queue item, publish then `got_data`, FIFO after chunk k-1's item |
| task done -> blocks -> GotBlock -> next chunk / Idle | done queued by the mediator after the last chunk's callback, same curl thread | unchanged; FIFO puts it after every chunk item of that transfer (same `work_queue_`, session_thread.rs:573, :594-597) |
So the per-webseed sequence the session thread sees (Piece* then Block/Rej/Idle for each transfer; publish before
`got_data`) is upstream's. The only change is timing: the counters move at the next loop turn instead of at a random
point of a session-thread callback (DEV webseed.015). One loss: a chunk whose item runs after the webseed is dropped is
not counted (upstream counts it if it arrived before the free); bytes of a removed webseed's last chunk only.

## 5. Tests (written FIRST, on the base; mutations by script in the Linux dev container, one log
`ci-logs/A98-S10-mutations.log`, each reverted)
Rules as S9 sec. 6: one session-thread closure per step that returns a snapshot; asserts on the test thread; no
unwrap/assert in a closure (`unwrap_or_else(|e| e.into_inner())` for mutexes); own statics, server and torrent.

| test | file | steps and snapshot | base | mutations killed |
|---|---|---|---|---|
| **R94a** `bug94WebseedPieceDataIsPublishedOnTheSessionThread` (regression) | src/tests/bug72_regress.rs (append; own statics `B94_EVENTS: Mutex<Vec<(u8, u32, ThreadId)>>`, own `SendBox`) | closure 1 on the session thread: `tr_torrentStart`, `bug72_create(tor, Some(b94_record))`, return (ws, probe, `thread::current().id()`). Test thread: `thread::spawn(probe).join()` (the curl thread's call). Closure 2 (barrier, FIFO after anything the probe queued): drop the webseed, return `B94_EVENTS` snapshot. Assert `== [(ClientGotPieceData.0, 1, session_tid)]` | **fails** (the callback runs on the probe thread) | M94a (S10): the hand-off replaced by a direct `run_steps(core, [Publish, GotData])` on the curl thread -> wrong thread id. M94b (S10): the closure runs only `Step::GotData` -> empty |
| **G94b** `rw10WebseedPieceDataPrecedesEveryBlockOfItsTask` (order golden) | src/tests/rw10_webseed_golden.rs (append after S9's `rw19b_s9_*` block; uses `start_webseed`, `serve(0)`, `record`) | spans (0, 2) as the throughput test; wait for 2 `Block`; assert `ev[0]` is `Sent`, the sum of `Piece` is 32768, and the last `Piece` index < the first `Block` index | passes | M94c (S10): `on_data_received` adds `n_bytes` to a `Core.shared` sum and `partial_data_fetched` publishes one `GotPieceData(sum)` after `use_fetched_blocks`'s steps (piece data after the blocks) -> order assert fails. M94c' (base): `publish` at :612 moved into `partial_data_fetched` the same way -> fails |
| **G94c** `bug94SwarmWebseedCountsDownloadedBytes` (counters golden) | src/tests/rw10_webseed_golden.rs (append; S9's `ws_torrent(this, port, true)` helper) | closure: `tr_sessionGetStats(session).downloadedBytes` (d0), `tr_torrentStart`. Wait up to 30 s for `has_all()`. Closure snapshot: (`tr_torrentStat(tor).downloadedEver`, stats `downloadedBytes - d0`, `activityDate != 0`) == (65536, 65536, true) | passes (single task, one chunk round, real hashes; done follows every data callback) | M94d (S10): as M94b -> (0, 0, false). M94e (base and S10): `on_client_got_piece_data` body (peer_mgr.rs:3189-3193) removed -> (0, 0, false) |

- If the base run of G94c shows another `downloadedEver`, the coder records the observed value and the trace in the note
  and asserts that (as S9 review F1).
- The existing set stays unchanged and must pass before and after: rw10 (6), bug72, rw15a, S9's rw19b_s9_*. `bug72`
  still passes after S10, but its window (a curl-thread publish racing `Drop`) no longer exists: the probe now queues
  and the slow callback runs on the session thread before the queued drop. No line of it changes; R94a is the
  regression for the curl-thread publish (record in the note, D-697: nothing removed or weakened).
- Optional check (not a gate): a ThreadSanitizer run of G94c in the container on the base reports the race on
  `is_dirty_`/`date_active_` only if a save tick overlaps; not deterministic, so it is evidence, not a kill.
- Δt: R94a +3 (two closures, `SendBox`), G94b 0 (helpers only), G94c +1..+2 (closures) -> **+4..+5**, measured by the coder.
- Filters before/after: `webseed rw10 bug72 bug94 rw15a rw19b_s9 peer_mgr peer_msgs`.

## 6. Records
- **DEV webseed.015** (p6-fix; webseed.rs `on_data_received`; upstream webseed.cc:250-257, :415-416): "deliberate
  deviation (BUG-94): the ClientGotPieceData event and `connection_limiter.got_data()` run on the session thread
  (`run_in_session_thread` from the curl thread's data callback), in upstream's order; upstream runs them on the curl
  thread under the session mutex, where the swarm's handler writes torrent and session counters that the session thread
  accesses without that mutex (UB-peer_mgr-001). The bandwidth booking stays on the curl thread. The effects reach the
  session thread in the same order, ahead of the task's done function (one FIFO queue); a chunk whose queue item runs
  after the webseed was freed is not counted."
  (If S9 does not take webseed.014, the COORD renumbers.)
- **CORRECTION webseed.010**: the lock in `on_data_received` covers the liveness check, the bandwidth booking and the
  hand-off; the publish no longer runs under it on the curl thread.
- **CORRECTION webseed.013** (BUG-72): the curl thread no longer publishes; `Drop`'s lock still orders it against the
  liveness check and the bandwidth take. The bug72 test is kept unchanged (sec. 5).
- UPSTREAM_BUGS: UB-peer_mgr-001 (sec. 2).
- PLAN: BUG-94 closes with S10. S9 review F3's residual item (UNS-06b follow-up for the GotPieceData torrent/session
  writes) closes with it.

## 7. Files and lines (91609e5c; S10 lands after S9, re-located by content)
```
A98-S10: crates/libtransmission/src/webseed.rs(595-614 on_data_received; 34-35 doc line text only, S9's; 251-258 with_peer doc/SAFETY text only, S9's; S9's RootCell SAFETY text only) src/tests/bug72_regress.rs(append) src/tests/rw10_webseed_golden.rs(append after rw19b_s9_*)
A98-S10 NOT: webseed.rs(190-250 Step/Core, 270-300 run_steps: S8a's Step::CacheWrite; 552-565 on_block: S8; 336-374, 624-700: S9) peer_mgr.rs session.rs session_thread.rs web.rs tests/mod.rs rpcimpl.rs rpc_*.rs sys_net.rs and track C's test files
```
- Overlap with S9: S9 F8 adds the UB-webseed-001 anchor at :602-604 inside `on_data_received`; S10 keeps it. S10's text
  edits in S9's SAFETY/doc lines are wording only. Serialize S10 after S9 (and after S8a if S8a also edits :595-614; it
  does not, per S9 sec. 8).
- webseed.rs count: S9's 13 -> 14. **Production +1 booked**; tests +4..+5.

## 8. Residuals (not S10)
- **R1** `run_in_session_thread`/`queue_session_thread` from another thread form `&mut (*session).session_thread_`
  (session.rs:1946, :1960): a Unique retag of that field while the session thread may hold a protected whole-session
  `&mut` (e.g. webseed.rs:557). No real memory conflict (the field is only read), but a model violation under SB. It is
  the existing web-mediator pattern (session.603, every fetch done); S10 adds one caller (every data chunk). One fix for
  all callers (a cross-thread queue handle, Q1b-like, about +2..+3 in session_thread.rs) belongs to the session
  rework, not to BUG-94.
- **R2** P10 (inline test mediator) stays a documented precondition.

## 9. Questions for the OWNER
- **Q1** Form Q1 (+1, order kept, no peer_mgr.rs change) over Q2 (order changed) and Q1b (+3..+4, closes R1 for this
  caller only). Confirm.
- **Q2** UB-peer_mgr-001 as the row id (the writes are in peer-mgr.cc), anchored in webseed.rs. Confirm.
- **Q3** R1 opened as a session-rework item, not in S10. Confirm.
