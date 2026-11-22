# Review: BUG-100 / BUG-101 / BUG-102 drop-sequence design (107-RD102)

Reviewer 107-RD102 (opus, separate design reviewer), COORD 107, cell A106. Read only, nothing built or run.
Object: `BUG-100-101-102-drop-design.md` and `BUG-100-miri-model.rs` on A106-D102 7ca07060 (code = e5712829).
Rulings checked: D-19061, D-19062, RD100 0ede0e53 (M1-M4, S1-S4), RX99 F1, and COORD 107's relay of the OWNER's
Q1-Q3 conditions. Line numbers are those of e5712829.

## Verdict

**ACCEPT WITH CHANGES.** The core mechanism is sound: web_ is joined on the session thread, and the promise is set by
a guard closure queued behind every done closure the curl thread posted. It closes the curl-posted part of the class
on both exits and on a panicking late closure. The (c) race is real. The design does **not** yet close the whole
class: F-102a is left open, and a torrent added in the close window leaves session-thread work behind the guard
(M1). Three OWNER conditions are not yet in the design: normal-path close time and its evidence (M2), H1 absent from
non-test builds (M3), and F-102a as its own commit (M1). It also has a DEV id clash (M4).

## (a) Soundness of the sequence; Q1 conditions

**Q1 (i): no lock is held across the join, and the curl thread never blocks on the session thread.** These are all
the curl-thread calls into session state. Before S4 they go through MediatorRef (web.rs:211-222). After S4 they go
through the owned mediator. They all reach `tr_session__WebMediator` (session.rs:636-661).

| curl-thread call | site | session state it touches | what it can wait on |
|---|---|---|---|
| `now()` | web.rs:294, 799 -> session.rs:4083-4088 | none (`shim::time_now()`) | nothing |
| `clamp()` | web.rs:338 -> session.rs:4037-4046 | `tr_session::unique_lock` (session.rs:1666-1677): registry lookup (`SESSION_LOOPS` std Mutex, session_thread.rs:797-800, 875-877), then the session `RecursiveMutex`; reads `torrents_` by place | registry mutex (short, never held across a callback); session RecursiveMutex |
| `run()` (every done function) | web.rs:561 -> session.rs:4066-4076 -> `SessionLoops::run` (session_thread.rs:854-873) | none (address key only, RW-31f S4c) | registry mutex; `work_queue_` mutex (session_thread.rs:788); loop `state` mutex in `activate` (ev_loop.rs:903-925). Off the session thread this is a non-blocking push, never a wait |
| `cookieFile`, `userAgent`, `proxyUrl`, `bind_address_V4/V6` | web.rs:729, 753 (`fetch`, the caller's thread, BUG-15a) | settings / ip cache | not called on the curl thread (Task carries them, web.rs:249-252) |

The session thread holds none of these locks across `drop(web_.take())`:
- closeImplPart2 runs as the save timer's callback. The closure is created at session.rs:6423-6425 and takes no lock.
  `EvTimer::handleTimer` takes the callback out and calls it with no lock held (timer_ev.rs:340-360).
- The loop calls timer callbacks after its `state` guard is released: ev_loop.rs:844-876 is the guarded block, and
  `self.call(turn)` at 879 is outside it. So `activate` from the curl thread does not block on the loop either.
- Neither Part1 nor Part2 takes the session lock (6347-6436, 6464-6515).
- The registry and `work_queue_` mutexes are held only inside `post`/`run`/`on_work_available`'s swap
  (session_thread.rs:650), never across a callback.

The only cycle left: a third thread holds the session lock and waits on the session thread during close. The two
synchronous waits in session.rs release the lock first (4600 `drop(lock)` before 4601, and 5387 holds none).
Concurrent API calls during tr_sessionClose are excluded by its contract. **(i) confirmed, no deadlock.** Condition
for the coder, already in design 5.4: BUG-103/RW-19d must not wrap closeImplPart1/2 in the session lock. Put it in
the DEV row and the SAFETY text.

**Q1 (ii): the closer's wait.** `closed_future.wait()` (session.rs:6561) is `Future::wait` (shim/conc.rs:482-485).
It is unbounded today, after the change, and upstream (`std::future::wait`). There is no expiry, so no path exists
where the closer drops members while the session thread is still in the join or in a late closure. What bounds close
time is on the session side:
- Part2's deadline (6466-6474).
- The join: one curl turn at most, `multi.wait` 1 s plus a 100 ms sleep (web.rs:648-655). The deadline-reached turn
  ends every running and queued task (web.rs:615-631), and `fetch` refuses new ones (web.rs:747, 758).
- The late closures themselves.

That is the same set of waits as today. Today the closer runs the same join inside `web_`'s drop, then joins the
session thread at field 49 (session_thread.rs:446-454), which also waits for every late closure. Only the order
changes. Remaining limits, stated plainly:
- A late closure that never returns hangs tr_sessionClose before any member drop. Today it hangs at field 49 after
  most drops. Not new, and no drop under a running closure.
- **Closures queued behind the guard are not covered.** A late closure that calls `queue_session_thread` queues work
  that runs after the promise, concurrently with the member drops. Today the only such posters need a live torrent:
  webseed.rs:764, torrent_magnet.rs:751. session.rs:7872 needs `cache`, which is None since Part1 (6417). After
  Part1 there is no live torrent, **except one added in the close window by C8 or a client callback (F-102a)**. So
  the class is closed only with F-102a fixed (M1).

**Q1 (iii): normal-path close time.** The design does not argue it (5.4 covers the deadline cost only), so it is M2.
The argument is short. On the normal exit, Part2 runs only when web is idle (6466). Once Part1's
`startShutdown(10 s)` has set the deadline, the curl thread leaves its loop on the first idle turn (web.rs:629-630).
So the join is immediate or µs. The added cost is one queue pass for the guard closure. Gate evidence to name: close
300 with 0 lost; daemon loops 390/0; signal parity with only the 6 known lines (D-9305); GRPC session_close rows
unchanged; and a before/after tr_sessionClose duration (median and max) from the close-300 run.

**Order of effects against upstream.** In upstream, ~tr_session (session.cc:1533) runs ~tr_web on the closer
(web.cc:227-231). The late done functions then run on the session thread concurrently with the remaining member
destructors. In the port after the change they run before any member drop. Members that upstream destroys before
web_ (the Rust fields before field 13, 3318-3330) are all empty by then. Every other member with an external effect
comes after web_ in both: `config_dir_lock_` release, file close (already done in Part2), and `session_thread_`'s
join. web_ before ip_cache_ is upstream's order (design 5.1). Callbacks among themselves keep the FIFO curl order.
The one client-visible change is that every done callback has returned before the config-dir lock is released; in
upstream that is racy. **No observable reorder beyond removing the race.**

**Panic in a late closure** (design 5.3): confirmed. `on_work_available` (session_thread.rs:650-657) drops the rest
of its `Vec` on unwind, and the guard is last in it. Every later closure's captures are dropped before `set_value`.
The ev_loop's catch_unwind (ev_loop.rs:791-794) re-raises. `is_looping_` stays true, so field 49 waits its 5 s
`Deadline`, then `join` returns Err and the panic goes through `resume_unwind` (session_thread.rs:446-474), as today.
The guard cannot be dropped early by a registry miss: the session thread is alive and registered.

**Normal exit is not "nothing late"** (design sec. 6 header). A done function posted just before web went idle
(the stop announce, C1/C3) can still be queued when the Part2 timer fires. Today Part2 sets the promise first, and
that closure runs during the drops. The guard covers this too. Fix the wording (S1).

## (b) Completeness of the class

I searched independently every `run_in_session_thread` / `queue_session_thread` / `SessionLoops::post` caller and
every `std::thread::spawn` in production code:
- curl thread (web.rs:736): covered by C1-C10.
- verify thread (verify.rs:624): its posts (torrent.rs:6477, 6562) are drained before Part2, because Part1's
  `verifier_ = None` waits for the thread (verify.rs:684-712).
- upnp discover thread (port_forwarding_upnp.rs:519): holds no session pointer.
- rpc_server.rs:712, tr_lpd.rs:1585, peer_io.rs:2470/2537, tr_udp.rs:293: run on the session thread (inline) or in
  tests.
- torrent.rs 4442/5723/6281 and session.rs 5376/5624/5903/6748/6803/7140: API entry points. Concurrent use with
  tr_sessionClose is excluded.

The table C1-C11 is complete for posters. It misses one consequence: the work a C8-added torrent leaves on the loop
(M1).

## (c) The byte race

**Real.** `onBlocklistFetched_owned` (rpcimpl.rs:1359-1404) runs `tr_blocklistSetContent` (1403). That function:
- reads `settings_` through a whole-object `&tr_session` (`blocklist_enabled(&self)`, session.rs:7247 -> 1940-1946);
- writes `blocklists_` (7253);
- emits through it (7257).

On base this runs on the session thread while the closer runs `drop(Box::from_raw(session))` (6565), which drops
`blocklists_` (3346) and `settings_` (3372). The session lock it takes (7243) is not taken by the closer, so there
is no happens-before edge. The 200 path needs a normal completion posted after Part2's promise. The window is the
time between `set_value` (6514) and `startShutdown(0)` inside `web_`'s drop on the closer, when the curl loop still
processes `End::Finished` (web.rs:684-686). The window is narrow but real. Upstream has the same shape. The model's
`late_old` fails in every schedule: either an unordered write/drop pair (data race) or a write after the Vec was
freed.

## (d) Tests and hook H1

- **T3** fails on base deterministically. With a silent server, fetch timeout 30 s, web deadline 10 s and close
  deadline 1 s, Part2 exits at the deadline with the task running. H1 fires before `web_`'s drop, which is the only
  place `done` is posted. After the fix, H1 cannot fire before `done` returns. Sound.
- **T4** shows the use after free only under ASan. On base the session Box is not freed while `done` runs (field 49
  joins first). The freed object is the `tr_web` Box behind the dangling `Some` (and `settings_` through the
  mediator's `proxyUrl`, web.rs:753). "Container only" is right.
  - Wording: the refetch must happen whatever `recv_timeout` returns. As written ("after ... returns Ok"), the fixed
    path never runs the no-op refetch (S2).
- **T5** does not fail on base, honestly stated. It is a mutation guard. Its 10 s bound is too tight: 1 s deadline +
  ≤1.1 s join + 2 s H1 wait + 5 s field-49 Deadline ≈ 9.1 s, more under ASan (S3).
- **T1** and **T2** pass on base by design: they pin behaviour.
- **H1** is acceptable and minimal: one `#[cfg(test)]` static plus one call site, keyed by address, with the
  `after_join_hook_` precedent. Three points:
  - The hook must run after the registry mutex is released.
  - A send to a dropped receiver must be ignored. On the fixed path `done` has returned and dropped `hk_rx`.
  - An entry left behind by a failed test must not fire on a later session that reuses the address. Clear it on
    take.
  - The OWNER's Q2 evidence is missing (M3).
- The F-100a and BUG-99 tests must be re-run on top of BUG-102. BUG-99's argument still holds: the ip query's done is
  queued during the join and runs after the take. But its test ordering changes (S4).

## (e) Unsafe count, ids, evidence split

- **Unsafe counts are correct per D-685:**
  - BUG-101 -1 (session.rs:8205 goes; 8196 stays in its block).
  - BUG-100 0. Unsafe context reaches the closures in the macro expansion. No `unsafe` token is in a macro body, so
    `clippy::macro_metavars_in_unsafe` does not fire.
  - BUG-102 +2: `web_.take()` and `queue_session_thread`. `set_value` moves into `Drop`, booked 0. `SessionPtr::new`
    is safe.
- **Ids:**
  - `UB-session-554` is free (the last is 553).
  - `web.614` is free; S4 holds `web.613`.
  - `session.621` is free.
  - **`session.618` and `session.619` are not free.** The RW-19d design (A106-D19d,
    docs/audit/batches/A106/RW-19d-design.md:165, 195, 227, 452) claims session.618, .619 and .620. Design sec. 10
    says RW-19d uses only .620 (M4).
  - `session.617` is claimed three ways: BUG-99's code (session.rs:6508), S4 (RW-19c-wave2-design.md) and RW-19d's
    line 455. This confirms F-102b and widens it.
- **Evidence split** is honest in sec. 11, with two fixes:
  - 5.3 cites "9.3 (T5)"; T5 is in 9.2.
  - The model's `late_*` cases are "written, not run". Keep them out of "test shows" until the SB/TB logs are
    committed (RD100 S4 stays open).
- **Panic behaviour:** per-field catch_unwind also changes a second panicking field drop from abort (the glue drops
  during unwinding) to caught and discarded. Say so in DEV session.618's text (S5). It does not breach the ruling.

## (f) Findings F-102a, F-102b, F-102c

- **F-102a confirmed.** onMetadataFetched (rpcimpl.rs:1459-1474) -> add_torrent_impl (1418-1421) -> tr_torrentNew
  (torrent.rs:5324) -> `announcer_.as_mut().unwrap()` (torrent.rs:5173) panics when announcer_ is None (Part2 6493). Upstream does the same: rpcimpl.cc:1705-1708 -> add_torrent_impl -> torrent.cc:1029
  `session->announcer_->addTorrent`, a null dereference after closeImplPart2's `announcer_.reset()`, so it needs an
  UPSTREAM row.
  - Between Part1 and Part2's tail the add succeeds. The torrent is never freed, because Part1's free loop
    (6385-6401) has already run. Its session-thread work (webseed.rs:764, torrent_magnet.rs:751, swarm and timers)
    can run after the guard. **This hole keeps the class open** (M1).
  - A client done callback (C9/C10) that adds a torrent takes the same path.
- **F-102b confirmed and wider** (M4 above).
- **F-102c confirmed.** RW-19c-wave2-design.md:181 has RS-05 rest 1 make the subsystems non-`Option`, `web_`
  included (8088 `Some(..)`). BUG-102 needs `web_ = None` after Part2 (2757 `if let Some`, upstream `if (web_)`).

## MUST

- **M1 (Q3)** Fold F-102a into BUG-102 as its own commit with its own test, plus the upstream comparison
  (rpcimpl.cc:1693-1709 -> torrent.cc:1029) and an UPSTREAM row (null dereference of the reset `announcer_`; a
  torrent added after Part1 is never freed).
  - Fix: refuse the add once `is_closing_` is set. Suggested at `tr_torrentNew` (torrent.rs:5324), which covers C8
    and client callbacks. Reply with the rpc error.
  - Test: an rpc torrent-add whose fetch gets a 200 after close began. Assert no torrent added, no panic, the rpc
    done gets an error, and `torrents_` is empty at H1. The response must come deterministically after Part1, for
    example from a server released by a `#[cfg(test)]` Part1 hook or by H1's registry.
  - Change design sec. 2 and 5.2 to say the class is closed only with this commit.
- **M2 (Q1 iii)** Add the normal-path close-time argument (web.rs:629-630 above) and name the gate evidence: close
  300 with 0 lost plus a before/after tr_sessionClose duration, daemon loops 390/0, signal parity with the 6 known
  lines, and GRPC session_close rows unchanged.
- **M3 (Q2)** The record must show H1 absent from non-test builds:
  - the static and the call site both under `#[cfg(test)]` (grep with lines);
  - a non-test `cargo check`/`build` of libtransmission that passes with no hook symbol (for example `nm` on the
    release rlib shows no `CLOSE_HOOKS`).
- **M4** Re-allocate the DEV ids. session.618 and .619 clash with RW-19d (RW-19d-design.md:165, 195, 227). The .617
  clash among BUG-99, S4 and RW-19d (F-102b) is to be settled by COORD 107 before any of them is coded. Correct
  design sec. 10's statement.
- **M5 (Q1 i)** Put the lock condition in DEV session.621 and in the SAFETY line of the `web_.take()` block: "the
  session thread holds no lock across this join; the curl thread only posts (non-blocking) and takes the session lock
  in clamp", with the citations above. Also state that BUG-103/RW-19d must not lock closeImplPart1/2.

## SHOULD

- **S1** Sec. 6 header and sec. 2: on the normal exit too, done functions posted just before idle can run after
  Part2. The guard covers them; say so.
- **S2** T4: the refetch runs after `recv_timeout` whatever its result.
- **S3** T5: bound 20 s (or no 2 s H1 wait in T5). Check the hang-loop row `15|8` against T5 under ASan.
- **S4** Re-run BUG-99's and the F-100a/S4 tests on the BUG-102 head, and list them in the BUG-102 record.
- **S5** DEV session.618: a second panicking field is caught (today: abort during unwinding).
- **S6** Fix 5.3's cross-reference (9.3 -> 9.2). Keep the model's `late_*` results as "expected" until the SB and
  TB logs are committed (RD100 S4).
- **S7** H1: run the hook outside the registry mutex, ignore send errors, and clear the entry on take.

## RD100 items and rulings

- **M1** is met (7.1).
- **M2** is met (sec. 2 table, with the corrections above).
- **M3:** F-100a is removed by S4, under the condition that S4 lands before BUG-100's gate. The fallback is the
  raw/`*mut dyn` form. Both follow D-19062.
- **M4** is met (`close_drop_impl` PASS).
- **S1**, **S2** and **S3** are met.
- **S4** is open until the logs are committed.
- D-19062 BUG-100 form is met: one macro list, an exhaustive guard (E0027/E0025), declaration order, and the panic
  behaviour kept.
- BUG-101: `*mut Self`. Lines 4553, 8052, 8058, 8196, 8204-8205 verified. Only 4553 calls the constructor.
- RX99 F1 is closed by the design: `web_` is None before any late closure runs (2757 `if let Some`).
