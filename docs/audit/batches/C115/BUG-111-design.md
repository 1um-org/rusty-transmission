# BUG-111: the session constructor's post-spawn writes: design (115-W3)

Base 474a8ef5e (`crates/libtransmission/src/session.rs`, all lines at that commit unless named). Read-only; no build, no run.
D = the thread in `tr_session::new_with_rpc_func` (8497-8659), S = the session thread. Sources: PLAN-units-bugs.md
BUG-101/111/112 and A106 BUG-101-H1-note.md, BUG-109-design.md (A106-RB); upstream session.cc:607-613, 2275-2289.

## 1. The window at 474a8ef5e

S runs from `<dyn tr_session_thread>::create()` (8503). The session is boxed at 8517; the SAFETY note at 8576-8578
already names the overlap as BUG-111's. D's writes after S can run (first unsafe block 8580-8619, second 8621-8629):

| line | write / arm | what can run on S before it (readers) |
|---|---|---|
| 8583 | `register_session_loop` (posts and `run_in_session_thread` from other threads now reach S) | - |
| 8589 | `ip_cache_` (arms two 30 min timers, ip_cache.rs:533) | nothing in time |
| 8592 | `web_` (tr_web::create; curl thread posts to S) | web callbacks (none queued: no request yet) |
| 8600 | `announcer_` (store after `tr_announcer::create` armed upkeep, 500 ms, announcer.rs:640) | upkeep (announcer.rs:3680-3700): whole `&tr_session`; never reads `announcer_` (readers 3419/3563 need a torrent; none exist) |
| 8601 | `peer_mgr_` (store after tr_peerMgrNew armed bandwidth 500 ms, rechoke 10 s, peer-info 1 min, peer_mgr.rs:3686-3690) | bandwidth_pulse / reconnect_pulse: whole `&tr_session` (peer_mgr.rs:6181, 6909); readers of `peer_mgr_` (session.rs:8674, 8700; torrent.rs:4286; peer_mgr.rs:3952) need a torrent or socket |
| 8605-8609 | `rpc_server_` store, then `start()` | **BUG-112, fixed here**: the store (8606) is before the post (8608); the start is posted only with rpc-enabled (direct `new`); tr_sessionInit hands an empty map (4660). Excluded. |
| 8613/8615/8617 | `now_timer_`, `queue_timer_`, `save_timer_` stores | everything above, plus any RPC request (direct-new path: whole `&mut tr_session`, rpcimpl.rs:1837) |
| 8624/8626/8628 | `start_repeating` through `as_deref_mut` (`&mut` into the field while S may form whole `&tr_session`) | on_now_timer / on_queue_timer read their own timer (4744/4749 ...) only after their own arm |
| 8649-8656 | config-dir warning, reads by place (`config_dir_lock_`, `config_dir_`; S never writes them) | - |

Every row is borrow-only (whole `&`/`&mut tr_session` on S overlapping D's place writes); no row is a reachable
same-field read through tr_sessionInit once BUG-112 holds. They are ordered today only by the timer intervals (>= 500 ms).

## 2. Chosen form: a start gate, posted first and released at the constructor's end

Right after `register_session_loop` (8583) D posts one closure to S that blocks on an mpsc `Receiver<()>`; D keeps the
`Sender` and sends (then drops it) as the constructor's last statement before `this_ptr` (8658). Every timer callback,
socket callback and posted closure is a turn of S's one loop, so while S sits in the gate closure (inside
`on_work_available`, session_thread.rs:745-752) none of them runs; when D sends, all writes and arms of section 1 are
ordered before S's next turn by the channel (happens-before). Rejected:
- **Build in the posted init closure on S** (under the session lock): moves announcer_, peer_mgr_ and three timer
  members out of the constructor into tr_sessionInit's closure (4675-4709). `tr_session::new` would return a half-built
  session to its direct callers (bug112_regress, tests); `//|` lines 8623-8627 would move with them; it reorders
  upstream's member initialisers across the constructor/initImpl boundary. Largest departure.
- **Spawn S after the writes**: needs a two-phase `tr_session_thread::create` (session_thread.rs:854) because
  `timer_maker_` takes S's event base (8504, upstream 2282), and the arms (8624-8628) would then run with no loop:
  a session_thread.rs change and a second DEV there; it inverts member order `session_thread_` (2281) vs the rest.

Why the gate:
- **Upstream order kept.** No statement moves; member-initialiser order (2281 spawn, 2285 peer_mgr_, 2286 rpc_server_,
  2287-2289 timers) and tr_sessionInit's order (607-613) are as today. Two added Rust-only statements.
- **1:1 line form.** No `//|` line moves (D-642/D-643). The new lines carry a `[deviation: session.641]` tag.
- **No new hang or deadlock path.** (a) D never waits on S inside the constructor: posts are non-blocking pushes
  (SessionLoops::post, session_thread.rs:956); `arm_timer` takes `state` only and does not wait on a running turn
  (ev_loop.rs:1089-1104); only `del`/`free_event`/`disarm_timer` wait, and only for the same event id, and no
  constructor step frees S's work event. (b) The gate closure takes no lock (not the session lock, not `state`), so it
  joins no lock order. (c) D unwinds (panic in a constructor step): the `Sender` drops, `recv` returns `Err`, S goes
  on; the session leaks as today. (d) Refused post: impossible right after `register` (fresh entry, not closed); if
  `post` returns false the gate is simply absent (`TR_ASSERT!` it; behaviour = today). (e) BUG-109: the gate closure
  cannot panic (`let _ = rx.recv();`), so it adds no abort site. (f) tr_sessionInit posts its init closure after the
  constructor returned, i.e. after the release; its wait (4718) is unchanged.
- **Unsafe delta 0** (safe `SessionLoops::post` with the address key, as `run_in_session_thread_r`, 1667). Test file
  +1 unsafe block (the probe's field reads).
- Covers only S. Other threads started in the window (curl thread of `web_`) only post to S, so their effects queue
  behind the gate too.

## 3. Edit list (sonnet fixer; file:line at 474a8ef5e)

1. `session.rs` after 8583 (inside the first unsafe block, before 8584): 3 lines + tag
   `// [deviation: session.641] BUG-111: start gate: S runs nothing until the constructor's last statement`
   `let (gate_tx, gate_rx) = std::sync::mpsc::channel::<()>();`
   `let gated = crate::session_thread::SessionLoops::post(this as usize, Box::new(move || { let _ = gate_rx.recv(); }));`
   `TR_ASSERT!(gated);` Declare `gate_tx` outside the block: move the `channel()` line above `unsafe {` at 8580 so
   `gate_tx` lives to 8658 (or bind `let gate_tx;` before 8580). If `SessionLoops::post` is not visible from session.rs,
   use `tr_session::run_in_session_thread_r(this, ..., ())` (D is not S, so it queues).
2. `session.rs` 8576-8578: rewrite the SAFETY note: S is spawned but gated (session.641) from the statement after
   `register_session_loop` until the constructor's end, so no turn of S overlaps these stores; only the register call
   itself and the gate post run with S ungated.
3. `session.rs` 8612 (now-timer SAFETY): "armed on this thread and fire on S after the gate is released".
4. `session.rs` 8620 (`// SAFETY: as above; the timers exist and are only started here.`): add "S is gated (session.641)".
5. `session.rs` 8644-8648: the session.619 comment's "timers started above may already run" -> "S is still gated; the
   field-place reads stay (session.619)". Code unchanged.
6. `session.rs` before 8658 (`this_ptr`): `// [deviation: session.641] BUG-111: release the start gate` and
   `let _ = gate_tx.send(());` (drop at scope end).
7. `session.rs` 4625-4629 and 4688-4693 comments: no change needed (they speak of the init closure); optional one
   clause "the constructor's gate is released before this post".
8. Test hook (section 4): `#[cfg(test)] pub(crate) mod ctor_hooks` next to `init_hooks` (6955-6975), same shape (keyed
   by config_dir, `run(config_dir, this as usize)`); call `#[cfg(test)] ctor_hooks::run(config_dir, this as usize);`
   placed after the gate post and before 8584 (so it runs with S gated on the head, ungated on the base where the gate
   lines are absent but the hook line is present: the test commit adds only the hook module + call + test).
9. `tests/mod.rs`: append `pub mod bug111_regress;` (after 409). New `tests/bug111_regress.rs`.
10. Records: DEV row (section 5); PLAN BUG-111 status; SAFETY count unchanged.

## 4. Regression test `tests::bug111_regress`

Hook (test builds only): `ctor_hooks::run(config_dir, addr)` in the constructor after `register_session_loop`, i.e.
after S can run and before every store of section 1. The test sets a hook for its own temp config dir that:
1. posts a probe to S via `SessionLoops::post(addr, ..)` (or `run_in_session_thread_r`); the probe reads by place
   `(*s).announcer_.is_none()`, `(*s).peer_mgr_.ptr_.is_null()`, `(*s).now_timer_.is_none()` and sends the triple on
   channel P, then sets a static `PROBE_RAN_AFTER = (all three set)` flag;
2. waits `P.recv_timeout(2 s)` and records `Some(triple)` or `None` (timeout) in a static.
D is stopped in the hook during the probe, and the probe's send / the hook's receive order the reads before D's
stores, so the probe is race-free on both commits (no UB in the test itself; Miri-clean by construction).
Then the test calls `tr_sessionInit(dir, false, &make_map)`, and asserts:
- `recorded == None`: "S ran a closure while the constructor was still writing (BUG-111)". **Base**: the probe runs
  at once on the ungated S and reports `(true, true, true)` (all unset) -> fails. **Head**: the probe is queued behind
  the gate; the timeout elapses -> passes;
- after tr_sessionInit returns: the probe ran and saw all three set (head; S drains the queue on release);
- `tr_sessionClose(session)`.
Base fails by an assertion on the test thread (no panic on S, no crash signal: safe on the macOS host).
Mutation M1 = drop the gate post line -> fails as the base. (An early release is not caught deterministically; the
SAFETY review of edit 6's position covers it.)
Where: native, `cargo test -p libtransmission --lib tests::bug111_regress` (macOS host or container); 20 repeats;
ASan in the container with the session group. Miri not needed (no new unsafe in src; the probe is ordered by channels).

## 5. DEVIATIONS row text

`DEV session.641 | crates/libtransmission/src/session.rs | <gate post lines>, <release line> | p6-fix | libtransmission/session.cc:2281, libtransmission/session.cc:2285-2289, libtransmission/session.cc:607-613 | BUG-111 (C115): after the session loop is registered the constructor posts one gate closure that blocks the session thread on an mpsc channel, and it releases the gate as its last statement; the session thread runs no timer, socket or queued closure until then, so the stores and arms of announcer_, peer_mgr_, rpc_server_ and the three timers (and their whole-session borrows on that thread) are ordered before any session-thread turn. Upstream spawns the thread as a member initialiser (2281) and relies on the timer intervals (>= 500 ms). Order change (D-695): no statement moves; the session thread's first turn moves from "at once" to "after the constructor". 0 unsafe. Test tests::bug111_regress (hook session::ctor_hooks, test builds only).`

Also a CORRECTION row for session.619 (its "timers started above may already run" text) if the fixer edits that comment.
