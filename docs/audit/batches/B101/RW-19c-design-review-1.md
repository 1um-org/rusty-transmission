# RW-19c design review 1 (B101, worker 101-R1 opus; review only, no cargo)

Reviewed: docs/audit/batches/B101/RW-19c-design.md (r1, e95437fd) against the code at 520bd0f3 (worktree B101-D,
identical to 520bd0f3 except the design file), upstream `upstream/libtransmission/` and
`upstream/third-party/dht/dht.c`, and RW-31f design r4 sec. 2.6-2.7 (`git show C100-D:...`). Rust lines are of
520bd0f3, `crates/libtransmission/src/` unless named.

## Verdict: ACCEPT WITH CHANGES

The stage forms S1-S5 are sound as proposed, the unsafe figures are believable and booked per D-685, the
dependencies on RW-31f and A91 are right, the D-647 announcer request is complete, and F1 is confirmed. Two goldens
(G8, G10) as written call C-API functions off the session thread against their `# Safety` contract, which would put a
data race into the S0 commit and, for G10, leaves a named mutation unkillable in a sound form. Both must change before
S0 is coded. MF 2, SF 9.

## Must fix

**MF-1 G8 calls `tr_sessionFetch` off the session thread and does not reach the curl-thread `run`.**
`tr_sessionFetch` is `unsafe fn` with the contract "the caller holds the session thread" (session.rs:4461-4464). G8
calls it "from the test thread". On that thread `tr_web::fetch` reads `proxyUrl` (`settings().proxy_url.clone()`,
session.rs:4426) and `bind_address_V4/V6` (4368, 4388) through the mediator (web.rs:745-746, DEV web.611), and it
derefs `(*this).web_` (3126, 3129). The session thread can write those fields at the same time, so this is a data race
in the test. It also tests the wrong path. With an unparsable URL the done function goes through `med.run` on the
*caller* thread (web.rs:755-762). The path that S4's `Send + Sync` contract is about is `run` called on the *curl*
thread (web.rs:561).
Fix: G8 runs on S and fetches a URL that a local listener serves (G9's listener or a plain one, rw09 `serve` shape,
tests/web_test.rs:275). The done function records its thread id and must see the session thread's id. M8 (`run` calls
`func(&response)` directly, session.rs:4442) is still killed, because the done function then runs on the curl thread.
State in the row that every `tr_sessionFetch` call in the goldens runs on S.

**MF-2 G10 calls `tr_sessionUseAltSpeed` off the session thread, and M10a cannot be killed on S.**
`tr_sessionUseAltSpeed` carries the same contract (session.rs:6500-6503). Off-thread, `set_active__2` writes
`alt_speeds_` (via `addr_of_mut!((*session).alt_speeds_)`, 6507) while the session thread's now timer reads it
(`check_scheduler`), which is a data race. On S, `run_in_session_thread` runs the closure inline
(session_thread.rs:586-599), so M10a ("closure run directly", 6276) behaves the same as the base and survives.
Sec. 1.1 marks this entry "A (hop)", which also contradicts the contract.
Fix: keep G10 on S with M10b only (`update_bandwidth` after the callback: the callback sees the old limit, so it is
killed), and drop M10a (21 mutations). Alternatively drop G10: the alt-speed mediator's code is unchanged by RW-19c,
and S2 only deletes the dead field `alt_speed_mediator_` (3702; written 8424/8475/8501, never read), which the
compiler checks. Change "A (hop)" in sec. 1.1/1.3 to "S (contract, BUG-55a); the hop is upstream's form".

## Should fix

**SF-1 S4 SAFETY text: "as upstream" is false for `proxyUrl`/`bind_address_*`.** Upstream reads them on the curl
thread (web.cc:349-361 `bind_address()`, 632, 647 `mediator.proxyUrl()` in `initEasy`). The port reads them in
`fetch` on the caller's thread by deviation web.611 (BUG-15a, web.rs:742-746). The text must cite web.611 instead.
SAFETY comments have to be true (worker rules, Code rules).

**SF-2 S4 widens the Send/Sync claim to a public type with a safe constructor.** `tr_session__WebMediator` is `pub`.
`pub fn new(session: *mut tr_session)` is safe (session.rs:601-605), and its methods deref `session_` in safe fns
(4336, 4368, 4388, 4408, 4426, 4442). With `unsafe impl Send/Sync` on that type, safe code can move a mediator holding
any address to any thread. Today the claim sits on the private `MediatorRef` (web.rs:211-216), which only `create`
can build. Keep the same count (2) but scope the claim: put the two impls on a private wrapper in session.rs, built
only at 8507 (`Box::new(SendWebMediator(tr_session__WebMediator::new(this)))`). Otherwise record why the wider claim
is acceptable. (The safe constructor with derefs in safe methods is the pre-existing pattern of all eight mediators.
Note it, but it is not this unit's job.)

**SF-3 S4 test-line list and Q3 cost are undercounted; one web.rs grant is missing.** Each rw09 golden creates its
own web object. The creation lines are tests/web_test.rs:340, 373, 394, 416, 439, 458, 479, 491, 514, 551, 570, 582,
596, 611 and 635 (15). Each has its `let mut med = Med {..}` binding on the line above (339 ... 634), which becomes an
`Arc` (or gets a following clone line). The three upstream-ported tests need a `Box::new(..)` per loop iteration
(128/135, 155/162, 184/187). bug40_regress.rs needs 14, 57 and 96 with their `let mut mediator` lines, plus
bug54_regress.rs:28, uns06b_regress.rs:141 and utils show.rs:641. That is about 35-45 changed test lines, not "about
10" (Q3). The changed lines also include the creation lines in the per-test bodies, which goes against web_test.rs's
own "only the two helper functions know the API shape" (web_test.rs:207-209). List every line in the S4 row, restate
Q3 with the real cost, and add to the D-647 request the web.rs insertion point for the new
`impl<T: tr_web__Mediator + ?Sized> tr_web__Mediator for Arc<T>` (not in "209-221, 277, 701-734, 740").

**SF-4 Inventory misses two stored session back-pointers in session-owned subsystems.**
(a) `tr_session__tr_udp_core::session_` (session.rs:914): `session()` forms a whole `&tr_session` (tr_udp.rs:340-342)
for readers at 363-503 and 603, and the field is the libevent userdata of the UDP read callback (tr_udp.rs:225).
(b) `tr_session__BoundSocket::cb_data_` (session.rs:223), the incoming-peer callback's session address.
Both serve loop-dispatched callbacks, like the ones Q1 asks to close as recorded. Add them to sec. 1.1/1.3 and to the
Q1 list, or state why they are outside RW-19 items 1/12 (A88 RW-19-design.md:57 lists only the seven mediators). Most
of tr_udp.rs is granted to C100 (205-330, 410-520), so a record is the only form available now.

**SF-5 F1: a second synchronous path, and a simpler fix with 0 unsafe.** F1 is confirmed (sec. 7). It is also reached
from `announce_torrent(&mut self)` (tr_dht.rs:887-892, called from `on_announce_timer(&mut self)` 905-948): libdht's
`dht_search` calls the callback synchronously for peers it has stored locally (dht.c:1337-1358,
`DHT_EVENT_VALUES/VALUES6`). The callback then reads `(*self__).mediator_` (1050/1060) through `self_` while
`&mut self` is protected. Add this path to Q5. Fix sketch: upstream passes `this`. Passing
`self as *mut Self as *mut c_void` (a child of the protected reference) instead of `self.self_` at 892 and 996 makes
the callback's read a child access, with no unsafe change. This works because libdht uses the closure only during the
call (dht.c:1123, 1261, 1351, 2165 all use the `closure` argument; nothing stores it). That form is closer to upstream
than a separate context allocation (0..+1).

**SF-6 G3 is not deterministic when the container has network.** `tr_ip_cache` runs its own global-address fetch
(`update_addr` -> `update_global_addr`, ip_cache.rs:663-681, web fetch of the IP-echo services). If that completes
between the `onAnnounceDone` call and the read, it overwrites `global_addr_` (ip_cache.rs:642-644). Run the 8.8.8.8
call, its read, the 192.168.133.133 call and the second read in one session-thread task: done functions also run on
S, so none can interleave. Say so in the row.

**SF-7 Paths that S2/S3/S4 change but no golden pins.**
(a) The `on_save_timer` call `to_file` (session.rs:5248) is one of S2's three call sites and has no mutation. Add to
G1 a call of `tr_session::on_save_timer` on S after the queue move: queue.json is written before close. Add M1d (skip
the call at 5248).
(b) The case on which S3's soundness rests (sec. 1.3: a done function that fetches again, inline) is not pinned. Add
to G7: the done function calls `tr_sessionFetch` again with an unparsable URL, both done functions have run when the
outer call returns, outer first. ASan cannot see the Stacked Borrows fault, but the behaviour is pinned.
(c) `clamp` through the session's WebMediator (curl thread, web.rs:338), which S4 now reaches through the owned Box:
name the existing coverage (rw10_webseed_golden with a speed-limited webseed?) or add a check.

**SF-8 G11 guards no behaviour-bearing change.** S1 touches only SAFETY text at 4233/4313, and S5 changes the
`tr_lpd` holder (tr_lpd.rs), not the session-side LpdMediator. G11 is still a fair pin of the session side, but its
"stage guarded" column should say "none (pins the session side kept as recorded, Q1)". G12 is the S5 guard.

**SF-9 S4 drop text.** "or on the curl thread if its Arc is the last" cannot happen. `Worker::run` owns
`thread_shared`, which is dropped when the thread ends, before `thread.join()` in `Drop for tr_web` returns
(web.rs:802-810). `tr_web`'s Arc is always the last, so the mediator is always dropped on the thread that drops
`web_`, which is the session-close thread (field order: `web_` 3695 drops before `torrents_` 3699 and
`session_mutex_` 3717, so the curl thread is joined before the fields that `clamp` reads go away). State that instead.

## Checks done (by point of the task)

1. **Soundness of the forms.**
   - S1: `torrents__2(&self)` (session.rs:1989) with `get`/`get__2`/`iter` all `&self` (torrents.rs:64, 258, 381).
     The `&tr_torrents` at 3584 lives across the loop body, which only reads the announcer map (the announces go out
     after the loop). A shared `&tr_session` retag replaces a whole-session Unique retag, a strict improvement under
     both models. `set_global_address(&self)`: the body is `ip_cache_` (an `Rc`, a separate allocation) ->
     `set_global_addr(&self)` under its own mutex (ip_cache.rs:634-657) and a log line. It runs no callback and writes
     no session-inline byte. Its only caller is announcer.rs:2628, reached from loop dispatch (HTTP done task or the
     B79 gate drain), and no session-inline `&mut` is protected above it. Sound.
   - S2: `&(*this).config_dir_` and `&(*this).torrents_` are disjoint from `&mut (*this).torrent_queue_` (3710).
     `tr_torrent::store_filename` -> `torrent_filename`/`magnet_filename` pass `&[]` as the directory
     (torrent.rs:1215-1237) and do not reach the session, so no whole-session reference forms under the protected
     `&mut tr_torrent_queue` (I checked this, it was the one candidate). The tb17 test (tb17_regress.rs:179) is
     unaffected. Sound.
   - S3: the `&Option<Box<tr_web>>` temporary ends at `as_deref`. The `&tr_web` points into the Box allocation, not
     into session bytes, so an inline done function that writes session fields does not touch it. A nested fetch
     forms a second `&tr_web`, which is fine. Today's `&mut tr_web` protected across the inline done function
     (3129, web.rs:740 `&mut self`) does conflict with a nested fetch: confirmed.
   - S4: the shape is sound (Shared needs `Send + Sync` for the `Arc` sent to the curl thread, and the curl thread
     calls only `now`, `clamp` and `run`: web.rs:294, 338, 561, 791). See SF-1, SF-2 and SF-9 for the text. It also
     removes a pre-existing Stacked Borrows hazard that the design does not name: today `MediatorRef` derives from
     `&mut (*this).web_mediator_` (8508), a field inline in the session. Any later whole-session `&mut` retag (the
     five announcer `torrents()` sites, for example) pops that tag, and the curl thread's next `get()` then uses an
     invalid tag. Worth one line in sec. 1.3 as a further reason for S4.
   - S5: the Box field is retagged once, when `Self` is moved into `Box::new` (tr_lpd.rs:547), and never moved again.
     `mediator()`/`mediator_mut()` derive from `&self`/`&mut self` exactly as today's raw forms do. The drop order
     (field 3, after the Drop body, before `events_`/timers) matches today's free at the end of the body. Sound.
2. **Inventory.** The 8 session-side mediators (session.rs:260, 329, 412, 527, 583, 634, 738, 840), the holders
   (tr_dht.rs:1542, tr_lpd.rs:1353, web.rs:211/277, the owned Boxes) and the announcer's `session` (1018) and tier
   `session` (1710) are complete and their line references are correct (spot-checked: 5649, 5681, 5705, 6507, 7490,
   4136, 4233, 4313, 8422-8508). Missing: SF-4. The stale SAFETY texts at 4233 and 4313 are confirmed (they say
   `torrents(&mut self)`, but the code reads the field place `torrents_.get__2`).
3. **Order of effects and structure.** Unchanged in S1, S3 and S5. S2 (per-call mediator) and S4 (ownership) are
   data-layout deviations with DEV rows named in S6. Upstream `create(Mediator&)` (web.h:176) becomes an owning
   signature: the DEV row must say so (S6 names "web mediator ownership").
4. **Unsafe figures.** S1 -2 (3013 `unsafe fn`, 3016 block; 2628 keeps one block). S2 -2 (568, 4209; the call sites
   sit in existing blocks or in the `unsafe fn` body at 6740). S4 -4 +2 (web.rs 214, 216, 220, 733; two impls moved,
   booked 0). S5 -3 (632, 646, 651). All believable; nothing goes into a helper. S3: the deref at 3129 is a real
   removal, because no unsafe operation is left at that point. I agree with Q4's recommendation (-1), and the range
   0..-1 is stated.
5. **Dependencies.** RW-31f sec. 2.7 confirms that `SessionLoops` is keyed by address and owns no session, so S4's
   "run touches no session memory" needs S4c. The miss rule (closure dropped on the caller) is compatible with the
   S4 text. tr_lpd.rs is C100's whole file (inflight-C.txt), so S5 waits for RW-31f to land. A91: RW-19c needs no
   line in peer_mgr.rs or torrent.rs, and S4 keeps `mediator.get()` at web.rs:338 and does not touch session.rs
   ~4404 (`clamp` body). Correct. RW-31f's 8494 registration insert is a textual neighbour of S2's 8496-8503; the
   rebase note is right. The D-647 announcer request (780-782, 1514-1516, 2431-2433, 2627-2628, 3121-3123,
   3582-3584) covers every `torrents()` call through the announcer's pointer (grep: only 782, 1516, 2433, 3123,
   3584), the SAFETY line above each, and the 2628 call. Complete. announcer_udp.rs and announcer_http.rs need no
   line (announcer_http.rs:543-547 already ends its `&tr_session` before `fetch`).
6. **Goldens.** G1, G2, G4, G5, G6, G7, G9 and G12 pin observable behaviour, and each named mutation is killed as
   stated. G2: `get_remaining_files` sorts by name (session.rs:6937-6938), so "directory order" is deterministic. G9:
   libcurl sends no User-Agent by default, so M9b is killed. G3: see SF-6. G8 and G10: MF-1 and MF-2. G11: SF-8.
   Missing pins: SF-7.
7. **F1: confirmed** with the code path. `on_periodic_timer(&mut self)` (965) and `handle_message(&mut self)` (676)
   call `periodic(&mut self)` (986). It passes `self.self_` (the `Box::into_raw` root) as the closure (996), and
   `dht_periodic` calls `callback` synchronously for `DHT_EVENT_VALUES/VALUES6` replies (dht.c:2165-2169). The
   callback reads `(*self__).mediator_` through the root (1050, 1060). Under Stacked Borrows that read pops the
   protected Unique of `&mut self`: UB. Under Tree Borrows the protected reference is still Reserved at that point
   (nothing writes through it in `periodic` before the call), so the foreign read is not UB there. The design's
   "UB under Stacked Borrows" is therefore exact. Second path and fix form: SF-5.
