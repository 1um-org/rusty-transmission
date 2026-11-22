# RW-19c design r2: per-call session context in the 8 mediators and the announcer (B101; r1 worker 101-D1 opus, r2 worker 101-D2 opus; no code)

Base: 520bd0f3 (branch A98-RW, track A's gated RW-19b wave 3). Rust lines are of that base, `crates/libtransmission/src/`
unless named. Upstream lines are of `upstream/libtransmission/`.
Scope (D-10600 Q1, D-19056 (b)): RW-19 item 1 (mediators keep `*mut tr_session`; context per call), item 12 (announcer
`*mut tr_session`, UNS-06 rest, D-19027) and the data part of item 3 (DEV session.100 `fetch`, session.101
`set_global_address`). Not in scope: the run/queue/lock part of item 3 and R1 (RW-31f S4c, `SessionLoops`), R3
`WebMediator::clamp` (A91, RS-04 first step, D-19055 (e)), BUG-95 (timer closures, after RW-31f).
Read: A88 RW-19-design.md sec. 2 (items 1, 3, 12), 5, 8 (R3); PLAN RW-19, RW-19b; review session.md "Ownership model"
and rewrite candidate 3; RW-31f design r4 (C100-D) sec. 2.6, 2.7, 2.9, 7; D-685, D-19045, D-19050, D-10600, D-19056;
review docs/audit/batches/B101/RW-19c-design-review-1.md (r1 review).
Unsafe base (scripts/count-unsafe.sh on 520bd0f3): total 1948, production 1160, tests 788; session.rs 261,
announcer.rs 65, announcer_udp.rs 13, tr_dht.rs 44, tr_lpd.rs 12, web.rs 9, port_forwarding.rs 9,
session_alt_speeds.rs 8, ip_cache.rs 1, torrent_queue.rs 0.

## r1 -> r2 changes
Review 1 (opus, ACCEPT WITH CHANGES): MF-1, MF-2, SF-1..SF-9. Every finding is applied; none is rejected. SF-3 is
applied in a different form than proposed (reason in its row).

| finding | change in r2 | where |
|---|---|---|
| MF-1 G8 calls `tr_sessionFetch` off the session thread and misses the curl-thread `run` | G8 rewritten: runs on S, fetches `http://127.0.0.1:<port>/rw19c` from a local listener, so `run` is called on the curl thread (web.rs:561); the done function records its thread id and must see S's id. M8 is killed because the done function then runs on C. Rule 4.0 (T1): every `tr_sessionFetch` in the goldens runs on S; G7 and G9 too | 4.0, G7, G8, G9 |
| MF-1 (general rule) | Every golden now runs each API on a thread its contract allows (table 4.1): the C-API entries with "caller holds the session thread" (`tr_sessionFetch`, `tr_sessionUseAltSpeed`, `tr_sessionLoadTorrents`), the announcer entries (`onAnnounceDone`, `onScrapeDone`, `upkeep`: "no reference to the announcer is live", which the session thread's own timers would break off S), the queue moves, `on_save_timer`, the LPD mediator and `tr_lpd` create run on S; `tr_sessionInit`/`tr_sessionClose` run on the test thread (`tr_sessionClose` asserts `!am_in_session_thread`, session.rs:6870) | 4.1 |
| MF-2 G10 calls `tr_sessionUseAltSpeed` off S; M10a not killable on S | G10 kept and made valid: runs on S, M10b only (the callback then sees `is_limited(TR_UP) == false`). M10a dropped: on S `run_in_session_thread` runs the task inline (session_thread.rs:586-599), so a direct call has the same observable behaviour; no sound form can kill it. G10 is not dropped because it can be made valid (M10b). Sec. 1.1/1.3: "A (hop)" replaced by "S (contract, BUG-55a); the hop is upstream's form" | 1.1, 1.3, G10 |
| SF-1 S4 SAFETY text "as upstream" false for `proxyUrl`/`bind_address_*` | Text cites DEV web.611 (BUG-15a): the port reads them in `fetch` on the caller's thread (session thread by `tr_sessionFetch`'s contract); upstream reads them on the curl thread (web.cc:349-361, 632, 647) | S4 |
| SF-2 S4 widens Send/Sync to the public `tr_session__WebMediator` | The two impls go on a private wrapper `tr_session__WebMediatorSend` (session.rs, new lines after 661), built only in the constructor (8508). Count unchanged (2, booked as a move). The safe `pub fn new` with derefs in safe methods is the pre-existing pattern of all eight mediators: noted, not this unit's job | S4, 3 |
| SF-3 S4 test-line list and Q3 undercounted; web.rs grant missing for the `Arc` impl | Applied in another form: the rw09 tests keep their creation lines byte-identical. `Med` derives `Clone` and its four inspected fields become `Arc`s; the helper `rw09_create(m: &mut Med)` passes `Box::new(m.clone())`. So no `impl tr_web__Mediator for Arc<T>` is needed and no web.rs insertion is requested (the reviewer's grant gap disappears). Every changed line is listed (24 test lines, 2 utils lines). Q3 is restated with the real cost. web_test.rs's "only the two helper functions know the API shape" holds for the rw09 bodies | S4, 3, Q3 |
| SF-4 Inventory misses `tr_udp_core::session_` and `BoundSocket::cb_data_` | Added to 1.1 (table 1.1b) and 1.3, and to the Q1 list as records (tr_udp.rs is mostly C100's: a record is the only form now) | 1.1, 1.3, Q1 |
| SF-5 F1 second path; 0-unsafe fix | Q5 names both paths (`periodic` 996 from `on_periodic_timer`/`handle_message`; `announce_torrent` 892 via `dht_search` for locally stored peers, dht.c:1337-1358). Fix sketch: pass `self as *mut Self as *mut c_void` at 892 and 996 (upstream passes `this`), 0 unsafe; libdht never stores the closure (dht.c:1123, 1261, 1351, 2165). Lines are outside C100's tr_dht.rs grant (1400-1475) | 0, Q5 |
| SF-6 G3 not deterministic with network | G3 runs both announces and both reads in one S task: the ip cache's own fetch completes on S too, so it cannot interleave | G3 |
| SF-7a `on_save_timer` call site (5248) unguarded | G1 calls `tr_session::on_save_timer` on S after the first queue move and checks queue.json before close; M1d added | G1 |
| SF-7b S3's nested-fetch case unpinned | G7's done function calls `tr_sessionFetch` again with a bad URL; the order `outer-start, inner, outer-end` is pinned at return | G7 |
| SF-7c `clamp` via the owned Box on C | Existing coverage named: `tests::rw10_webseed_golden::rw10WebseedFetchesBlocksAndCountsThroughput` (webseed tasks set `speed_limit_tag`, webseed.rs:534, so every received chunk goes through `mediator.get().clamp` at web.rs:338 on C, through the session's WebMediator; the blocks arrive only if `clamp` admits them). No new mutation: both mutation points are A91's lines (web.rs ~337, session.rs ~4404). S4's stage gate runs `tests::rw10_webseed_golden` | 4.6, S4 |
| SF-8 G11 guards no behaviour-bearing change | G11 "stage guarded": none (pins the session side kept as recorded, Q1). G12 is the S5 guard | G11 |
| SF-9 S4 drop text wrong | Replaced: the mediator always drops on the thread that drops `web_` (the curl thread's `thread_shared` is dropped when `Worker::run` returns, before `thread.join()` returns in `Drop for tr_web`, web.rs:802-810); field order (`web_` 3695 before `torrents_` 3699 and `session_mutex_` 3717) joins the curl thread before the fields `clamp` reads go away | S4 |
| review check 1 (S4 extra reason) | Sec. 1.3 names the pre-existing hazard S4 removes: `MediatorRef` derives from `&mut (*this).web_mediator_` (8508), inline in the session; any later whole-session `&mut` retag (the five announcer `torrents()` sites) pops that tag and the curl thread's next `get()` uses an invalid tag | 1.3 |
| own (r2) | M4c added (S1's site 1516 had no mutation). G12 simplified (the "allowsLPD queried by upkeep" part guarded nothing S5 changes) and moved onto S. Tests unsafe recounted: +19 (+17..+23) | 4, 2 |

Totals r2: 12 goldens, 23 mutations (r1: 12, 22; -M10a, +M1d, +M4c). Production unsafe unchanged at -10 (-10..-8);
tests +19 (+17..+23, r1 +14).

## 0. Verdict
- Context per call is possible only where a caller already holds the session: the queue mediator (save, close, load:
  all synchronous from session code) and `fetch`/`set_global_address` (receiver forms). Every other mediator serves
  callbacks that the loop or the curl thread dispatches with no caller context (timers, sockets, libdht, curl). A
  per-call context there needs the driver to own the session and hand it to each callback; RW-31f's `SessionLoops` is
  keyed by the session address and owns no session (RW-31f sec. 2.7), so it does not supply one. For these the stored
  pointer stays as the upstream reference (`tr_session& session_`, session.h:119-330), its readers traced sound
  (sec. 1.3), and only the forms that are unsound or wider than needed change.
- Six code stages after the goldens: S1 announcer back-pointer reads and `set_global_address`, S2 per-call queue
  mediator and the dead alt-speed field, S3 `fetch` data part, S4 web owns its mediator (the one documented
  thread-crossing contract, on a private wrapper), S5 LPD owns its mediator, S6 records.
- Unsafe: production **-10** (range -10..-8: S1 -2, S2 -2, S3 -1 (0..-1), S4 -2, S5 -3), tests **+19** (range
  +17..+23, S0 only). Booked per D-685: no block merges, nothing moved into a helper; S4's two `unsafe impl` lines on
  the private wrapper replace the two on `MediatorRef` and are booked as a move (0), only the deref and the transmute
  count.
- Dependencies: S0-S3 need no RW-31f and no A91 line; S4 needs A91 (R3 form of `clamp`) and RW-31f S4c (registry) on
  `port`; S5 needs RW-31f landed (tr_lpd.rs is C100's whole file). peer_mgr.rs and torrent.rs: no line. A91's web.rs
  ~337 and session.rs ~4404: no line (S4 keeps `mediator.get()` so the reader lines stay).
- Behaviour change: none. Same calls in the same order; every change is a receiver, ownership or place form.
- Finding F1 (pre-existing, out of scope, sec. 6 Q5): the libdht callback reaches `tr_dht_impl` through `self_` while
  a `&mut self` is protected, on two paths: `periodic(&mut self)` (tr_dht.rs:986-996 -> 1050/1060) and
  `announce_torrent(&mut self)` (887-892, `dht_search` calls back synchronously for locally stored peers). Proposed
  as a new BUG unit with a 0-unsafe fix (Q5).

## 1. Inventory (520bd0f3)

### 1.1 Session back-pointers held by mediators (session.rs)
Threads: S = session thread (loop dispatch or code running on it), C = curl thread.
"u" = unsafe keyword sites in the method; "tor" = derefs of a torrent pointer that the lookup returns (not back-pointer
derefs, unchanged by this unit).

| mediator (struct; field) | owner of the mediator | methods and their back-pointer derefs | readers (who calls) | threads |
|---|---|---|---|---|
| AltSpeedMediator (258-261; `session_` 260) | `tr_session_alt_speeds.mediator_` Box (session_alt_speeds.rs:550), set at session.rs:8503; dead copy in session field `alt_speed_mediator_` 3702 (written 8424/8475/8501, never read) | `time` 6231 (none); `is_active_changed` 6240-6277: `SessionPtr::new` 6244, closure block 6248, `run_in_session_thread` 6276 (u 2) | `set_active__2` (session_alt_speeds.rs:737-750), reached from `tr_sessionUseAltSpeed` 6504-6507, `load` (setSettings), `check_scheduler` (on_now_timer) | S (contract, BUG-55a: `tr_sessionUseAltSpeed`'s caller holds S, 6500-6503); the hop through `run_in_session_thread` is upstream's form and runs inline on S |
| AnnouncerUdpMediator (328-330) | `tr_announcer_udp` (`Rc<RefCell<Box>>`, announcer_udp.rs:716, 1340, 1718), created 8512 | `sendto` 297 (field place `udp_core_`), `announce_ip` 309, 317 (whole `&tr_session`) (u 3) | tau_tracker send/announce (announcer_udp.rs), from announcer upkeep and UDP reads | S |
| DhtMediator (410-413) | `tr_dht_impl.mediator_` raw from `Box::into_raw` (tr_dht.rs:530, 1542), created 5705 | `config_dir` 374, `may_write_config_dir` 385, `timer_maker` 396, `torrents_allowing_dht` 4136 (+tor 4145, 4149), `torrent_info_hash` 4167 (+tor 4172), `add_pex` 4189 (+tor 4194) (u 6 + tor 4) | tr_dht ctor 548-574, Drop 612, on_announce_timer 920-948, libdht callback 1050/1060 | S |
| PortForwardingMediator (526-528) | `tr_port_forwarding_impl.mediator_` Box (port_forwarding.rs:556), created 8505 | `incoming_peer_address` 462, `advertised_peer_port` 473, `local_peer_port` 484, `timer_maker` 495, `on_port_forwarded` 507, 510, 513 (raw `onAdvertisedPeerPortChanged`) (u 7) | natPulse (port_forwarding.rs:440-496) from the timer (299), `local_port_changed` (203, from session.rs:5649) and `set_enabled`/`stopForwarding` (271, from session.rs:7490) | S |
| QueueMediator (582-584; session field `torrent_queue_mediator_` 3711) | session field, set 8422/8467 (null placeholder), 8499 | `config_dir` 568, `store_filename` 4209 (+tor 4212) (u 2 + tor 1) | `to_file` (torrent_queue.rs:347) from on_save_timer 5248 and closeImplPart1 6740; `from_file` (379) from session_load_torrents 7046 | S |
| WebMediator (633-635; session field `web_mediator_` 3696) | session field, set 8480 (null placeholder), 8507; borrowed by `tr_web` as `MediatorRef` (web.rs:211-221) via the transmute at 733 | `cookieFile` 4336, `bind_address_V4` 4368, `bind_address_V6` 4388, `clamp` 4408, 4412 (+tor 4415) [A91], `proxyUrl` 4426, `run` 4440 (AssertSend), 4442 (u 8 + tor 1); `userAgent`, `now`: none | `create` reads cookieFile/userAgent (web.rs:729-730, constructor thread = S's creator in `tr_session` construction); `fetch` reads proxyUrl/bind (745-746, the fetch caller: S by `tr_sessionFetch`'s contract, DEV web.611); curl thread: `now` (294, 791), `clamp` (338), `run` (561) | S (create, fetch), C (now, clamp, run) |
| LpdMediator (737-739) | `tr_lpd_impl.mediator_` raw from `Box::into_raw` (tr_lpd.rs:551, 1353), created 5681 | `bind_address` 684, `port` 695, `allowsLPD` 706, `timerMaker` 717, `onPeerFound` 4234 (+tor 4237, 4251, 4255), `torrents` 4270 (+tor 4279-4294), `setNextAnnounceTime` 4314 (+tor 4319) (u 7 + tor 9) | tr_lpd init/timers/onCanRead (tr_lpd.rs:817-1267) | S |
| IPCacheMediator (839-841) | `tr_ip_cache.mediator_` Box (ip_cache.rs:262, 505), created 8506 | `fetch` 785 (raw `tr_session::fetch`), `settings_bind_addr` 801, 807, `timer_maker` 828 (u 4) | ip_cache ctor 494, update_source_addr 614, update_global_addr 681 (timers, setSettings, onAdvertisedPeerPortChanged) | S |

Stale SAFETY texts: 4233 and 4313 say `torrents(&mut self)` forms a temporary `&mut tr_session`; the code reads the
field place `torrents_.get__2` (shared). Fixed in S1 (text only).

### 1.1b Session back-pointers in session-owned subsystems (SF-4; outside RW-19 items 1/12, recorded)
A88 RW-19-design.md:57 lists only the mediators; these two serve loop-dispatched callbacks in the same way and are
added to the Q1 record list.

| holder | pointer | readers | threads |
|---|---|---|---|
| `tr_session__tr_udp_core::session_` (session.rs:914) | the owning session's address, set in `new` | `session()` forms a whole `&tr_session` per call (tr_udp.rs:340-342, DEV tr_udp.200) for readers at tr_udp.rs:363-503 and 603; the field is also the libevent userdata of the UDP read callback (tr_udp.rs:225-228, `vsession`) | S |
| `tr_session__BoundSocket::cb_data_` (session.rs:223) | the session address handed to the incoming-peer callback `cb_` | the accept callback (FdWatch on the bound socket) | S |

tr_udp.rs 205-330 and 410-520 are C100's lines (inflight-C.txt), so no form change is available now; RW-19c records them
(S6) and names them in Q1.

### 1.2 Subsystem-held mediator pointers and the announcer's session pointer
| holder | pointer | unsafe sites | threads |
|---|---|---|---|
| web.rs:211 `MediatorRef(*mut (dyn tr_web__Mediator + 'static))`, field `Shared.mediator` 277 | lifetime-erased borrow of the session field `web_mediator_` | `unsafe impl Send` 214, `unsafe impl Sync` 216, `get` 220, transmute 733 (4 of web.rs's 9) | S + C |
| tr_lpd.rs:1353 `mediator_: *mut dyn tr_lpd__Mediator` | owned, from `Box::into_raw` 551 | Drop 632, `mediator()` 646, `mediator_mut()` 651 (3 of 12) | S |
| tr_dht.rs:1542 `mediator_: *mut dyn tr_dht__Mediator__virtual` | owned, from `Box::into_raw` 530 | ctor block 541-574 (shared with other statements), Drop 612, 621 (`uninit`, unsafe fn), 626; 649, 666, 751, 892 (`search`, unsafe fn), 920, 933, 948, 996 (`periodic`, unsafe fn), 1050, 1060 (callback), 1101 | S |
| port_forwarding.rs:556, ip_cache.rs:262, session_alt_speeds.rs:550, announcer_udp.rs:716 | owned `Box` / `Rc<RefCell<Box>>` | none for the mediator | S |
| torrent_queue.rs:347, 379 | per call `&dyn` | none | S |
| announcer.rs:1018 `tr_announcer_impl.session: *mut tr_session` (upstream `tr_session* const session`, announcer.cc:212) | set in `new` 613-621 | readers with an unsafe: 621 (timerMaker), 782 (deliver, `torrents()`), 2385 (advertisedPeerPort), 2433 (`torrents().get__2`), 2628 (`set_global_address`), 3123 (`torrents().get__2`), 3417, 3561 (`announcer_.is_some()` in the transport closures), 3584 (`torrents().iter()`), 3688 (`session_lock`); without: 855, 944 (http entry args), 1325 (tier copy), 2534, 3135, 3412, 3556 | S |
| announcer.rs:1710 `tr_tier.session` (port-only, RW-20 B65: stands in for upstream `tr_tier::tor`, announcer.cc:364-368) | copied from the announcer 1325 | `torrent_ptr` 1516 (`torrents().get`), via `torrent()` 1521: 1526, 1575, 2655, 3355, 3381, 3461-3462, 3531, 3543 | S |
| announcer.rs `tor.session` reads 1886, 1914, 1919, 1924 | the torrent's own pointer (RW-27/RW-19b territory) | 4 | S |

Whole-session `&mut tr_session` formed through a back-pointer: announcer.rs 782, 1516, 2433, 3123, 3584
(`torrents(&mut self)`, session.rs:1979). Every other back-pointer read forms a shared `&tr_session` (a `&self`
method) or a field place.

### 1.3 Reachability trace (why the kept pointers are sound)
A back-pointer access is UB only if a protected reference to the same session memory is live up the stack (a
`&mut` for any access, a `&` for a write) or another thread writes concurrently (RW-19 C1).
- Loop-dispatched entries (timers, FdWatch callbacks, libdht callback, libutp, the UDP read callback with its
  `vsession` userdata, the bound-socket accept callback with `cb_data_`) start from `session_thread_func`, which holds
  no session reference; the first frame derefs the stored raw pointer. For tr_udp's `session()` the claim is limited
  to that: no protected session reference above the entry; whether a reader writes session memory while a
  `session()` borrow is an argument up the stack is not traced here (tr_udp.rs is C100's file) and is named in the S6
  record as an item to trace after RW-31f.
- Synchronous entries from session code: lpd/dht create (setSettings__2 5681, 5705), port forwarding
  (`local_port_changed` 5649, `set_enabled` 7490), ip_cache update (setSettings__2, onAdvertisedPeerPortChanged),
  alt speeds (`tr_sessionUseAltSpeed` 6507, `load`, `check_scheduler`), queue (5248, 6740, 7046): all run under raw
  receivers with field places (D-115(a1), RW-18, RW-19b S1 item 32; D-19045 R5 closed the item-4 setters), so no
  session `&mut` is protected across them.
- Curl thread: `now` (no session), `clamp` (A91 R3), `run` (`run_in_session_thread` retags `&mut
  (*session).session_thread_` today: R1, RW-31f S4c removes it). `cookieFile`/`userAgent` are read once in
  `tr_web::create` on the constructing thread (session.rs:8508), `proxyUrl`/`bind_address_*` in `tr_web::fetch` on
  the fetching thread (web.rs:745-746, before the queue lock; DEV web.611), which is S: `tr_sessionFetch`'s contract
  (4461-4464) and every internal caller (ip cache, announcer HTTP, webseed) run on S.
- Alt speed mediator: `set_active__2` runs on S (`tr_sessionUseAltSpeed`'s contract, BUG-55a, 6500-6503; `load` and
  `check_scheduler` are session code). The mediator builds a `SessionPtr` and calls `run_in_session_thread`, which on
  S runs the task inline (session_thread.rs:586-599); the hop form is upstream's and changes nothing on S.
- Remaining hazard in scope: the five announcer `torrents()` sites form a whole-session `&mut` from loop-dispatched
  code; it invalidates any shared session reference live up the stack (an RPC handler holding `&tr_session` that
  reaches `tr_announcerManualAnnounce` -> tier log name -> `torrent()` -> 1516). S1 replaces them by the const
  overload `torrents__2(&self)` (session.rs:1989), which upstream has (`torrents() const`).
- Pre-existing hazard S1 + S4 remove (review 1, check 1): today `MediatorRef` derives from `&mut
  (*this).web_mediator_` (8508), a field inline in the session. Any later whole-session `&mut` retag (the five
  announcer `torrents()` sites) pops that tag, and the curl thread's next `get()` then uses an invalid tag (Stacked
  Borrows). S1 removes the whole-session retags; S4 removes the inline borrow (the mediator moves into a Box that
  `tr_web` owns).
- `fetch` (.100): `web_->fetch` can complete synchronously (BUG-40: an unparsable URL runs the done function inline
  via `WebMediator::run` -> `run_in_session_thread` inline on S, web.rs:755-762). Done functions write session memory
  (rpcimpl blocklist update -> `blocklists_`; announcer -> `set_global_address`), so a protected `&tr_session` across
  `web_->fetch` is unsound: the raw receiver stays. Today `(*this).web_.as_mut().unwrap().fetch(..)` also keeps a
  protected `&mut tr_web` across that inline done function, and a done function that fetches again forms a second
  `&mut tr_web` (UB under Stacked Borrows); S3 removes it with `tr_web::fetch(&self)`. G7 pins the nested case.

## 2. Target design and stages
Rule (D-19045, D-19050): soundness first; among sound forms the lowest count that keeps upstream's function structure
and order of effects; no unsafe moved into helpers or macros (D-685). Per mediator:

| mediator / holder | target | stage |
|---|---|---|
| QueueMediator | context per call: built at each call from `&config_dir_` and `&torrents_` (disjoint from `torrent_queue_`); no stored pointer, no session field | S2 |
| AltSpeedMediator | keeps one `*mut tr_session` (hop via `SessionPtr`, as now); dead session field `alt_speed_mediator_` removed | S2 |
| WebMediator | thread-crossing: owned by `tr_web` as `Box<dyn tr_web__Mediator + Send + Sync>`; the one documented thread-crossing contract is `unsafe impl Send/Sync` on a private wrapper `tr_session__WebMediatorSend` built only in the session constructor (SF-2). `SessionPtr` is not reused: its contract is "dereferenced on the session thread only" and `clamp` runs on C | S4 |
| LpdMediator holder (tr_lpd) | owned `Box<dyn tr_lpd__Mediator>` field instead of the leaked raw pointer | S5 |
| DhtMediator holder (tr_dht) | kept raw (Q7) | - |
| PortForwarding, IPCache, AnnouncerUdp, Dht, Lpd (session side); tr_udp_core `session_`, BoundSocket `cb_data_` | keep the upstream reference; recorded (sec. 1.3) | S6 (record) |
| announcer `session` (item 12) | kept (upstream `tr_session* const session`); whole-session `&mut` reads become `torrents__2()` | S1 |
| `tr_tier.session` | kept (port stand-in for `tier->tor`), recorded (Q6) | S6 |
| `set_global_address` (.101) | `fn set_global_address(&self, ..)`: upstream body is const-compatible (`ip_cache_` has interior locking) | S1 |
| `fetch` (.100) | raw receiver kept (sec. 1.3); body reaches `web_` once, shared; `tr_web::fetch(&self)` | S3 |

### S0 goldens (sec. 4)
- Files: new `tests/rw19c_regress.rs`; `tests/mod.rs` one line `pub mod rw19c_regress;` inserted at 430 (sorted
  position after `pub mod rw18_regress;` 429; RW-31f inserts at 450-451, no clash).
- Order: no production line. Unsafe: production 0; tests **+19** (range +17..+23), booked per test in sec. 4.5.
- Gate: every golden passes on 520bd0f3 and on the S0 commit; every mutation of sec. 4.3 is killed (one log per
  mutation: applied, run, reverted, as rw15e/f, inside the container through the worktree's `scripts/dev.sh`).

### S1 announcer back-pointer reads (item 12, data part) and `set_global_address` (item 3, .101)
- Files/lines: announcer.rs 780-782, 1514-1516, 2431-2433, 3121-3123, 3582-3584 (`torrents()` -> `torrents__2()`, SAFETY
  texts), 2627-2628 (call form `(*session).set_global_address(&..)`, SAFETY text); session.rs 3008-3018
  (`pub fn set_global_address(&self, addr: &tr_address) -> bool { self.ip_cache_.as_ref().expect("ip_cache_")
  .set_global_addr(addr) }`, DEV marker kept and reworded), 4233, 4313 (SAFETY text only).
- Order of effects: unchanged. upstream announcer.cc:957, 1329, 1565 call `session->torrents()` and `.get`/range-for;
  the const overload returns the same container, `get`/`get__2`/`iter` are `&self` (torrents.rs:64, 258, 381).
  announcer.cc:1044 `session->set_global_address(*response.external_ip)` at the same point of onAnnounceDone;
  session.h:1118-1121 body unchanged (one `set_global_addr` call).
- Soundness: the five whole-session `&mut` temporaries go (sec. 1.3); `set_global_address(&self)` forms a shared
  `&tr_session` for one call that writes only `ip_cache_`'s interior (its own mutex), with no callback; every frame
  above announcer.rs:2628 holds the session only as a raw pointer (onAnnounceDone is reached from the HTTP done task
  on S or the UDP completion under the B79 gate, both from loop dispatch).
- Unsafe: production -2 (session.rs:3013 `unsafe fn` marker, 3016 block); announcer.rs 0 (the five reads and 2628
  keep one deref each). Tests 0.
- Guards: G3, G4, G5, G6 (M3a, M3b, M4a-c, M5, M6).

### S2 per-call queue mediator; dead alt-speed field
- Files/lines: session.rs 547-592 (QueueMediator: `pub struct tr_session__QueueMediator<'a> { config_dir_: &'a [u8],
  torrents_: &'a tr_torrents }`, `new(config_dir, torrents)`, `config_dir` returns `self.config_dir_.to_vec()`),
  4203-4215 (`store_filename`: `let tor = self.torrents_.get(id);`, the tor deref at 4212 stays), 3711 (field
  removed), 3702 (dead field removed), 5246-5248, 6740, 7045-7046 (calls build the mediator from the field places:
  `to_file(&tr_session__QueueMediator::new(&(*this).config_dir_, &(*this).torrents_))`), 8422, 8424, 8467, 8475
  (placeholders removed; 8423 and 8426 stay), 8499, 8501 (re-creation removed; 8503 stays). The C100 registration
  line goes after 8494 (RW-31f S4c): textual neighbour of 8496-8503; whoever lands second rebases (D-647 pattern).
- Order of effects: upstream session.h:242-259, session.cc:250-254 (`store_filename` = `torrents().get(id)` then
  `tor->store_filename()`), 751 and 1448 (`to_file`), 1592 (`from_file`): same reads in the same order; `to_file` calls
  `store_filename` per id then `config_dir` (torrent_queue.rs:350-353), unchanged. Upstream builds the mediator once
  (`QueueMediator torrent_queue_mediator_{ *this }`, session.h:1415); a per-call value with the same two reads is a
  data-layout deviation (DEV session.457 narrowed, new row for the per-call mediator), no function changes.
- Soundness: `&(*this).config_dir_` and `&(*this).torrents_` are disjoint from `&mut (*this).torrent_queue_`; the
  mediator lives for the one call; nothing in `to_file`/`from_file` writes session memory
  (`tr_torrent::store_filename` passes `&[]` as the directory and does not reach the session, torrent.rs:1215-1237).
- Unsafe: production -2 (568, 4209); the call sites sit in existing blocks (booked 0, named). Tests 0 (the trait and
  torrent_queue_test's MockMediator are unchanged).
- Guards: G1 (M1a-d), G2 (M2); G10 (M10b) pins the alt-speed task whose dead field goes.

### S3 `fetch` data part (item 3, .100)
- Files/lines: web.rs 740 (`pub fn fetch(&self, options)`; its body uses only `&*self.shared`); session.rs 3117-3133:
  `// SAFETY: .. only the web_ field is read, shared` `if let Some(web) = unsafe { (*this).web_.as_deref() } {
  web.fetch(options) }`; the raw receiver and DEV session.100 stay, the row text says why (synchronous BUG-40 done
  re-entry writes session memory).
- Order of effects: session.h:1177-1183 (`if (web_) web_->fetch(...)`), web.cc:246: same test, same call.
- Soundness: no `&mut tr_web` is protected across the inline done function; a nested `tr_sessionFetch` forms a second
  shared `&tr_web` (sec. 1.3).
- Unsafe: production -1: the second raw deref of `this` (3129) no longer exists, the call on `&tr_web` is safe; this
  is a removal, not a merge (the old block was needed only to reach `web_` mutably). Range 0..-1 if the OWNER books it
  as a merge (Q4). Tests 0; test bindings `let mut web` stay used by `startShutdown(&mut self)` or, where only `fetch`
  is called, become a listed `unused_mut` line if clippy flags it (S3 worker lists each).
- Guards: G7 (M7a, M7b; nested fetch), G8, G9.

### S4 web owns its mediator (item 1, web; the one thread-crossing contract)
- Prerequisites on `port`: A91 (R3: `clamp` no longer forms a whole-torrent `&mut` on C) and RW-31f S4c (`run` ->
  `run_in_session_thread` -> `SessionLoops`: C touches no session memory except under `clamp`'s A91 form).
- Files/lines (production):
  - web.rs 209-221: `struct MediatorRef(Box<dyn tr_web__Mediator + Send + Sync>);` (the `#[derive(Clone, Copy)]` at
    210 goes) with a safe `fn get(&self) -> &dyn tr_web__Mediator { &*self.0 }`; the two `unsafe impl` (214, 216) and
    the raw deref (220) go. 277 (`mediator: MediatorRef`) unchanged.
  - web.rs 701-703, 733: `pub fn create(mediator: Box<dyn tr_web__Mediator + Send + Sync>) -> Box<tr_web>` (doc
    comment 701-702 reworded: the web object owns its mediator); 729-730 unchanged text (they read through the Box,
    same order); 733 `let mediator = MediatorRef(mediator);` (transmute gone).
  - session.rs new lines after 661 (insert at 662): the private wrapper
    `struct tr_session__WebMediatorSend(tr_session__WebMediator);` with a `// [gap: Rust-only]` marker, the contract
    SAFETY text (below) once, `unsafe impl Send for tr_session__WebMediatorSend {}`, `unsafe impl Sync for
    tr_session__WebMediatorSend {}` (second SAFETY: "as above"), and `impl tr_web__Mediator for
    tr_session__WebMediatorSend` forwarding the eight methods to `self.0` (safe, no unsafe).
  - session.rs 3695-3696 (field `web_mediator_` removed), 8480 (placeholder removed), 8507 (assignment removed), 8508
    `(*this).web_ = Some(tr_web::create(Box::new(tr_session__WebMediatorSend(tr_session__WebMediator::new(this)))));`.
  - crates/utils/src/show.rs 639 `let mediator = Mediator;`, 641 `let mut web = tr_web::create(Box::new(mediator));`.
- Files/lines (tests; each listed with reason "create takes the owned mediator"; no test removed or weakened, every
  assertion line byte-identical):
  - web_test.rs: insert `#[derive(Clone, Copy)]` above 204 (`tr_web__Mediator__Default`, so the loops can box a copy
    each iteration); 128, 155, 184 `let mut mediator` -> `let mediator`; 135, 162, 187 `tr_web::create(&mut
    mediator)` -> `tr_web::create(Box::new(mediator))` (the `[deviation: web_test.002]` markers stay, DEV row
    reworded); 221-222 `fn rw09_create(m: &mut Med) -> Box<tr_web> { tr_web::create(Box::new(m.clone())) }`; 228
    `#[derive(Default)]` -> `#[derive(Clone, Default)]`; 233-236 `clamp_calls: Arc<AtomicUsize>`, `proxy_threads:
    Arc<Mutex<Vec<ThreadId>>>`, `clamp_threads: Arc<Mutex<Vec<ThreadId>>>`, `run_threads: Arc<Mutex<Vec<ThreadId>>>`
    (the web's clone shares the counters the two inspecting tests read; the 15 rw09 creation lines 340 ... 635 and
    their `let mut med` lines stay byte-identical). 14 lines.
  - bug40_regress.rs 13, 56, 95 `let mut mediator = M;` -> `let mediator = M;`; 14, 57, 96 `tr_web::create(&mut
    mediator)` -> `tr_web::create(Box::new(mediator))`. 6 lines.
  - bug54_regress.rs 27, 28 and uns06b_regress.rs 140, 141: the same two edits. 4 lines.
  - Total 24 test lines + 2 utils lines. No `impl tr_web__Mediator for Arc<T>` (not needed in this form), so no web.rs
    insertion.
  - Reader lines web.rs 294, 338 (A91), 561, 745, 791 unchanged (`.get()` kept).
- Order of effects: web.h:176 `create(Mediator&)` with the session's `WebMediator web_mediator_{ this }`
  (session.h:1459-1460): create reads the same two values in the same order and spawns the curl thread at the same
  point; ownership follows the precedent of tr_dht/tr_lpd/port forwarding/ip_cache/alt speeds/announcer_udp (DEV
  session.581, .590, .600, .606). DEV row: `create` takes the owned mediator (upstream takes a reference).
- Drop (SF-9): the mediator is dropped with `Shared`. The curl thread's `thread_shared` Arc is dropped when
  `Worker::run` returns, before `thread.join()` returns in `Drop for tr_web` (web.rs:802-810), so `tr_web`'s Arc is
  always the last one and the mediator drops on the thread that drops `web_` (session close). `web_` (3695) is
  declared before `torrents_` (3699) and `session_mutex_` (3717), so the curl thread is joined before the fields that
  `clamp` reads go away. The wrapper and the session's WebMediator have no Drop body.
- SAFETY text of the contract (once, above the two impls on the wrapper): "the wrapper holds the session address and
  is built only in the session constructor and moved into the session's `tr_web`; the curl thread calls only `now`
  (no session access), `clamp` (A91 form: <cite>) and `run` (posts through `SessionLoops`, no session memory);
  `cookieFile`/`userAgent` run in `tr_web::create` on the constructing thread, `proxyUrl`/`bind_address_*` in
  `tr_web::fetch` on the fetching thread (DEV web.611, BUG-15a; upstream reads them on the curl thread, web.cc:349-361,
  632, 647), which is the session thread by `tr_sessionFetch`'s contract; the session outlives the web object (`web_`
  is dropped, joining the curl thread, before the session memory is freed, RW-31f sec. 2.7)".
- SF-2 note: `tr_session__WebMediator` keeps its safe `pub fn new` and derefs in safe methods; that is the
  pre-existing pattern of all eight mediators (not this unit's job); the Send/Sync claim is not on it.
- Unsafe: production -2 (web.rs -4: 214, 216, 220, 733; session.rs +2: the two wrapper impls). Per D-685 the two
  impls are a move of the `MediatorRef` impls (booked 0); the deref and the transmute are real removals. Tests 0.
- Guards: G8 (M8), G9 (M9a-c); `clamp` on C: existing `rw10_webseed_golden` (4.6), run in S4's stage gate.

### S5 LPD owns its mediator (item 1, lpd holder)
- Prerequisite: RW-31f landed (tr_lpd.rs is C100's file; S4b rewrites `onCanRead`). Lines at 520bd0f3, re-located on
  the RW-31f head: tr_lpd.rs 1353 (`mediator_: Box<dyn tr_lpd__Mediator>`), 546-552 (`mediator_: mediator`), 628-632
  (the explicit free goes), 643-652 (`mediator()`/`mediator_mut()` become `&*self.mediator_` / `&mut *self.mediator_`).
- Order of effects: tr-lpd.cc:222 `mediator_{ mediator }`, 655 `Mediator& mediator_`. The Box is now freed by field
  drop right after the Drop body (field 3, before `events_` and the timers), as today's free at the end of the body;
  no field drop touches the mediator (the timers own no mediator state, tr_lpd.rs:631).
- Soundness: the object is reached through its root pointer only; the Box is never moved after construction, so no
  retag of the mediator happens after `new_raw`.
- Unsafe: production -3 (632, 646, 651). Tests 0 (lpd_test.rs creates with `Box::new`, unchanged).
- Guards: G12 (M12); lpd_test `HelloWorld` also checks the free (weak count).

### S6 records
DEV rows: session.100 (reason reworded: synchronous done re-entry), session.101 (`&self`), session.457 (narrowed: the
queue and alt placeholders are gone), new rows for the per-call QueueMediator, `tr_web::fetch(&self)` (web), web
mediator ownership and the private Send wrapper (web, session), web_test.002 reworded (owned mediator), tr_lpd.204
reworded. Records: the loop-dispatched session pointers of Q1, including tr_udp_core `session_` and BoundSocket
`cb_data_` (sec. 1.1b, with the open tr_udp reader trace). PLAN: RW-19c status, RW-19 items 1/3/12 pointer "done in
RW-19c", the closes of Q1. F1 entry if the OWNER makes it a unit (Q5). Unsafe 0.

### Cell total
| stage | production | tests | needs |
|---|---|---|---|
| S0 | 0 | +19 (+17..+23) | - |
| S1 | -2 | 0 | - |
| S2 | -2 | 0 | - |
| S3 | -1 (0..-1) | 0 | - |
| S4 | -2 (web.rs -4, session.rs +2 booked as a move) | 0 | A91, RW-31f S4c |
| S5 | -3 | 0 | RW-31f landed |
| S6 | 0 | 0 | - |
| total | **-10 (-10..-8)** | **+19 (+17..+23)** | |
A stage whose measured production delta exceeds its row by more than +1 stops for the COORD.

## 3. Dependencies and overlaps
- RW-31f (C100, in flight): S0-S3 can run before it; S4 needs its S4c on `port` (the Send/Sync contract states that
  `run` touches no session memory); S5 needs it landed (tr_lpd.rs). If the cell must close before RW-31f lands, S4
  and S5 form RW-19c wave 2 (Q2).
- RW-31f granted lines (target/sched/inflight-C.txt) against RW-19c lines: session.rs 1940-1973, 2019-2027, 3800,
  4525-4591, 6867-6871 untouched (M7a temporarily edits 4442 to call `queue_session_thread` at 1944; mutation runs
  are never committed); 8494 (registration insert) is a textual neighbour of S2's 8496-8503 edits (rebase); tr_lpd.rs
  whole file (S5 after landing); tr_dht.rs 1400-1475, announcer_udp.rs 1778-1860, announcer_http.rs 36: untouched;
  tr_udp.rs 205-330, 410-520: untouched (sec. 1.1b is a record); tests/mod.rs 450-451 vs RW-19c 430: no clash.
- A91 (RS-02 + RS-04, R3 first): RW-19c needs **no line** in peer_mgr.rs or torrent.rs. web.rs ~337 and session.rs
  ~4404: no line (S4 keeps `mediator.get()` at 338 and does not touch `clamp`'s body; no golden mutates them); S4
  cites A91's `clamp` form in its SAFETY text, so S4 runs after A91 lands.
- D-647 request (exact lines, at 520bd0f3):
  - announcer.rs 780-782, 1514-1516, 2431-2433, 2627-2628, 3121-3123, 3582-3584 (S1). announcer_udp.rs,
    announcer_http.rs: none.
  - web.rs 209-221, 701-703, 733 (S4), 740 (S3). 277 unchanged.
  - session.rs 547-592, 594-661, insert at 662 (S4 wrapper, about 30 lines), 3008-3018, 3117-3133, 3695-3696, 3702,
    3711, 4203-4215, 4233, 4313, 5246-5248, 6740, 7045-7046, 8422, 8424, 8467, 8475, 8480, 8499-8501, 8507-8508.
  - tr_lpd.rs 546-552, 628-652, 1353 (after RW-31f).
  - crates/utils/src/show.rs 639, 641.
  - Tests: new tests/rw19c_regress.rs, tests/mod.rs 430; S4: web_test.rs 128, 135, 155, 162, 184, 187, insert above
    204, 221-222, 228, 233-236; bug40_regress.rs 13-14, 56-57, 95-96; bug54_regress.rs 27-28; uns06b_regress.rs
    140-141.
- RS-05 (same cell B101): its "user agent from version macro" touches `WebMediator::userAgent` (4354-4360) and
  "non-`Option` subsystems" touches `web_`/`ip_cache_` (S3's 3126-3129, S1's 3016): line-disjoint order inside the cell,
  RW-19c S1-S3 first, RS-05 rebases. M9b (4357) is a temporary mutation only.
- BUG-95 (after RW-31f): independent; the mediators' `timerMaker()` closures are its callers, not RW-19c's lines.

## 4. Golden tests (S0): tests/rw19c_regress.rs
Written once at S0; no golden line changes in any later stage (no golden calls a function whose signature a stage
changes: `tr_web::create` is not called by the goldens; `set_global_address`, `fetch` and the queue mediator are
reached only through `onAnnounceDone`, `tr_sessionFetch`, `on_save_timer`, `tr_sessionClose` and
`tr_sessionLoadTorrents`). Not translated from upstream; no line format, no ledger row.

### 4.0 Rules and shared pieces
- T1 (MF-1): each API runs only on a thread its contract allows (table 4.1). Session-thread work runs inside
  `rw19c_on_s`; one golden step that must not interleave with other session-thread work (G3, G4, G5, G6, G11) runs in
  one `rw19c_on_s` call.
- T2: values crossing threads are `Send`: raw pointers cross as `usize` (`s as usize`, `tor as usize`), `Rc`/`RefCell`
  recorders are built inside the S closure and their contents are returned as plain `Vec`s.
- T3: each `unsafe` block has `// SAFETY:` directly above it with a true text (the session/torrent is live; the code
  runs on the session thread; the entry's contract holds). No `unwrap` inside S closures except on values the test
  built itself; failures on S are returned to the test thread and asserted there.
- File header comment: "RW-19c golden tests (B101; not translated from upstream, no line format, no ledger row). They
  pin the behaviour that the per-call mediator context, the announcer's const reads, `fetch(&self)`, the owned web
  and LPD mediators must keep. Every API runs on a thread its contract allows."
- Imports: as the compiler requires; helpers from other test modules only `super::test_fixtures::*` and
  `super::announcer_test::{bug23_announcer, rw20_impl}` (both `pub(crate)`).
- Helper H1 `rw19c_on_s<T: Send + 'static>(s: *mut tr_session, f: impl FnOnce() -> T + Send + 'static) -> T`: copy of
  rw15a_regress.rs:71-85 (`run_in_session_thread` with a channel; `recv_timeout(Duration::from_secs(30))`,
  `.expect("session thread did not run the closure")`). 1 unsafe.
- Helper H2 (fresh-dir fixture, F-B), copied from rw18_regress.rs:19-58 and 665-675, not imported:
  `rw19c_free_port()`, `rw19c_fresh_dir(label)` (temp dir `rw19c-<label>-<pid>`), `rw19c_settings(dir, port)` (the
  rw18 `base_settings` keys: port_forwarding_enabled false, dht_enabled false, lpd_enabled false, rpc_enabled false,
  message_level TR_LOG_ERROR, peer_port_random_on_start false, peer_port, download_dir, incomplete_dir),
  `rw19c_init(dir, extra: &dyn Fn(&mut tr_variant__Map)) -> *mut tr_session` (settings, `extra` applied to the map,
  `tr_sessionInit(dir, false, &settings)`), and `rw19c_close(s)` (`tr_sessionClose(s, 5)` on the test thread: its
  body asserts `!am_in_session_thread`, 6870; 1 unsafe). Each F-B test holds `crate::shim::gtest::global_state_lock()`
  and restores `tr_logGetLevel()` at its end (as rw19_start/rw19_stop, BUG-78), and removes its dir.
- F-A: the `SessionTest` fixture via `TEST_F!(SessionTest, <name>, |this| {...})`; `this.zeroTorrentInit(
  SessionTest__ZeroTorrentState::NoFiles)` on the test thread (safe fn without a thread contract, the fixture's own
  form); the zero torrent is public (`private` 0) and LPD is enabled in F-A (quiet defaults disable only port
  forwarding and DHT).
- Magnet links (G1, G2): `M1 = "magnet:?xt=urn:btih:1111111111111111111111111111111111111111"`, `M2 = ...2222...2222`
  (40 hex digits each). Created on S with `let mut ctor = tr_ctorNew(&*s); ctor.set_metainfo_from_magnet_link(M,
  None); tr_ctorSetPaused(&mut ctor, TR_FORCE, true); let t = tr_torrentNew(Some(&mut ctor), None);
  tr_ctorFree(ctor);` (zeroTorrentMagnetInit's form, test_fixtures.rs:914-937).
- Queue-file reader (G1): a test-local `struct Rw19cDirMediator(Vec<u8>)` implementing `tr_torrent_queue__Mediator`
  (`config_dir` returns the dir, `store_filename` returns `Vec::new()`; tb17_regress.rs:168-177 shape); the file is read
  with `tr_torrent_queue::new().from_file(&Rw19cDirMediator(dir))` (reads `<dir>/queue.json`, returns its strings;
  empty if absent).
- Announcer pieces (G3-G6): trackers set on S with `tr_torrentSetTrackerList(&mut *tor, Some(c"<url>"))` (assert the
  result true; return a failure flag otherwise); `tier_id = bug23_announcer(tor).tiers[0].id`; responses built as
  rw20_response (announcer_test.rs:633-638): `tr_announce_response::new()`, `info_hash = *(*tor).info_hash()`,
  `did_connect = true`; entries called as `tr_announcer_impl::onAnnounceDone(rw20_impl(tor), tier_id,
  TR_ANNOUNCE_EVENT_NONE, false, &resp)`, `tr_announcer_impl::onScrapeDone(rw20_impl(tor), &resp)`,
  `tr_announcer_impl::upkeep(rw20_impl(tor))`.
- Web pieces (G7-G9): options `tr_web__FetchOptions::with_closure(url.as_bytes(), done, seconds(30))`; done
  functions are `move |r: &tr_web__FetchResponse| {..}` closures holding an `mpsc::Sender` or an
  `Arc<Mutex<Vec<..>>>`.

### 4.1 Threads per API (MF-1, MF-2)
| API | contract | where the goldens call it |
|---|---|---|
| `tr_sessionInit`, `tr_sessionClose` | close asserts `!am_in_session_thread` (6870); init creates the thread | test thread (G1, G2, G9) |
| `SessionTest::zeroTorrentInit` / `tr_torrentNew` | safe, no thread contract | test thread (F-A); S in G1/G2 |
| `tr_torrentSetQueuePosition`, `tr_torrentSetTrackerList`, `on_save_timer`, `tr_sessionLoadTorrents` | write session state; LoadTorrents "caller holds the session thread" (7081-7083) | S |
| `tr_sessionFetch` | "caller holds the session thread" (4461-4464) | S (G7, G8, G9) |
| `tr_sessionUseAltSpeed`, `tr_sessionSetAltSpeedFunc`, `tr_sessionLimitSpeed`, `tr_sessionSetAltSpeed_KBps` | "caller holds the session thread" (6500-6503) / `&mut tr_session` | S (G10) |
| `onAnnounceDone`, `onScrapeDone`, `upkeep` | "no reference to the announcer is live" (announcer.rs:2498-2499, 3083-3084, 3675-3676): the session thread's own timers would break it off S | S (G3-G6) |
| `tr_session__LpdMediator` methods; `<dyn tr_lpd>::create` (registers events on the session's event base) | session thread (the LPD object lives on S) | S (G11, G12) |
| done functions, local listeners | - | done functions where the code under test runs them (asserted); listeners on own threads |

### 4.2 The goldens
Each row: name; fixture and thread; setup; assertion. Mutations are in 4.3 by id.

**G1 `rw19c_queue_file_lists_store_filenames_in_queue_order`** (S2; M1a, M1b, M1c, M1d)
- Fixture F-B, label `g1`. Steps:
  1. On S (one `rw19c_on_s`): create t1 from M1 and t2 from M2 (in that order, so the queue is [t1, t2]);
     `tr_torrentSetQueuePosition(&mut *t2, 0)` (queue [t2, t1]); take `n1 = (*t1).store_filename()`, `n2 =
     (*t2).store_filename()`; call `tr_session::on_save_timer(s)`; return `(t1 as usize, t2 as usize, n1, n2)`.
  2. Test thread: `q1 = tr_torrent_queue::new().from_file(&Rw19cDirMediator(dir))`.
  3. On S: `tr_torrentSetQueuePosition(&mut *t1, 0)` (queue [t1, t2], dirty).
  4. Test thread: `rw19c_close(s)`; `q2 = ...from_file(..)` again.
- Assertions: `n1` and `n2` non-empty and different; `q1 == vec![n2.clone(), n1.clone()]` ("written by the save
  timer"); `q2 == vec![n1, n2]` ("written at close").

**G2 `rw19c_queue_order_restored_on_load`** (S2; M2)
- Fixture F-B, label `g2`. Steps:
  1. `s = rw19c_init(dir, &|_| {})`. On S: create t1 (M1), t2 (M2); `tr_torrentSetQueuePosition(&mut *t2, 0)`.
     `rw19c_close(s)` (writes queue.json [t2, t1] and leaves `<dir>/torrents/<..>.magnet` for both).
  2. `s = rw19c_init(dir, &|_| {})` again (new free port is fine). On S: `let mut ctor = tr_ctorNew(&*s);
     tr_ctorSetPaused(&mut ctor, TR_FORCE, true); let n = tr_sessionLoadTorrents(s, &mut *ctor); tr_ctorFree(ctor);`
     then for `h` in ["1"*40, "2"*40]: `let d = tr_sha1_from_string(h).unwrap(); let t =
     (*s).torrents__2().get__2(&d);` return `(n, !t.is_null(), (*t).queue_position())` per hash (null-checked before
     the deref; return `usize::MAX` if null). `rw19c_close(s)`.
- Assertions: `n == 2`; both found; position of t2 == 0, of t1 == 1 ("queue.json order wins over the directory
  order": `get_remaining_files` sorts by name, session.rs:6937-6938, so the directory order is t1, t2).

**G3 `rw19c_announce_external_ip_sets_global_address`** (S1; M3a, M3b)
- Fixture F-A; `tor = zeroTorrentInit(NoFiles)`. One `rw19c_on_s` (SF-6: the ip cache's own fetch completes on S too,
  so nothing interleaves): set trackers `http://rw19c-c.example/announce`; `resp.external_ip =
  tr_address::from_string(b"8.8.8.8")`; `onAnnounceDone(..)`; `a = (*s).global_address(TR_AF_INET).map(|x|
  x.display_name__2())`; second response with `external_ip = from_string(b"192.168.133.133")` (not global unicast,
  ip_cache_test.rs:325-327); `onAnnounceDone(..)`; `b = ` the same read; return `(a, b)`.
- Assertions: `a == Some(b"8.8.8.8".to_vec())`; `b == Some(b"8.8.8.8".to_vec())` (the private address is refused,
  the cached one stays).

**G4 `rw19c_announce_done_finds_torrent_by_hash`** (S1; M4a, M4b, M4c)
- Fixture F-A; `tor = zeroTorrentInit(NoFiles)`. One `rw19c_on_s`: set trackers `http://rw19c-d.example/announce`
  (a single tracker, so an error is published); recorder `let rec = Rc::new(RefCell::new(Vec::<u8>::new()));`
  `bug23_announcer(tor).callback = Some(Box::new(move |_t: &mut tr_torrent, ev: &tr_tracker_event|
  rec2.borrow_mut().push(ev.r#type.0)))`; three calls of `onAnnounceDone` with `tier_id`:
  (r1) `seeders = Some(3)`; (r2) `errmsg = b"rw19c-err".to_vec()`, `interval = 60`; (r3) `info_hash = [0x5a; 20]`
  (no such torrent). Return `rec.borrow().clone()`.
- Assertion: `== vec![ErrorClear.0, Counts.0, Error.0]` (`tr_tracker_event__Type`; r1 gives ErrorClear and Counts as
  in rw20_announce_done_event_order's second case, r2 gives Error, r3 gives nothing and does not panic).

**G5 `rw19c_scrape_rows_matched_by_hash`** (S1; M5)
- Fixture F-A; `tor = zeroTorrentInit(NoFiles)`. One `rw19c_on_s`: set trackers `http://rw19c-e.example/announce`;
  `scrape_url = bug23_announcer(tor).tiers[0].trackers[0].scrape_info.expect(..)`; `resp = tr_scrape_response::new()`,
  `did_connect = true`, `scrape_url`, `row_count = 2`, `rows[0].info_hash = [0x5a; 20]`, `rows[0].seeders = Some(1)`,
  `rows[1].info_hash = *(*tor).info_hash()`, `rows[1].seeders = Some(9)`, `rows[1].leechers = Some(4)`;
  `onScrapeDone`; `v = tr_announcerTracker(&*tor, 0)`; return `(v.seederCount, v.leecherCount)`.
- Assertion: `== (Some(9), Some(4))` (the unknown first row is skipped, the second updates the tracker).

**G6 `rw19c_upkeep_scrapes_due_tier`** (S1; M6)
- Fixture F-A; `tor = zeroTorrentInit(NoFiles)`. One `rw19c_on_s`: set trackers `http://rw19c-f.example/announce`;
  for each tier of `bug23_announcer(tor)`: `announce_events.clear(); isAnnouncing = false; isScraping = false;
  announceAt = 0; scrapeAt = 1;`; `let a = announce_test_sink::install(); let sc =
  announce_test_sink::install_scrape();` (thread-local: installed on S, where upkeep runs); `upkeep`;
  `announce_test_sink::uninstall(); announce_test_sink::uninstall_scrape();`; collect `scrapes: Vec<(Vec<u8>, usize)>`
  from `sc` (url, hash count) and `announces = a.borrow().len()`; reset each tier `isScraping = false; scrapeAt = 0`;
  return `(announces, scrapes)`.
- Assertion: `announces == 0`; `scrapes == vec![(b"http://rw19c-f.example/scrape".to_vec(), 1)]`.

**G7 `rw19c_fetch_bad_url_completes_inline_on_session_thread`** (S3, S4; M7a, M7b; SF-7b)
- Fixture F-A (no torrent). One `rw19c_on_s`: `log: Arc<Mutex<Vec<(&'static str, i64, bool, bool)>>>` (label,
  status, did_connect, ran on S); `sid = std::thread::current().id()`; outer done (`move |r|`): push
  `("outer-start", r.status, r.did_connect, current().id() == sid)`, then (SAFETY: on S, inside the done function
  that the session runs) `tr_sessionFetch(sp as *mut tr_session, options("not a url", inner))`, then push
  `("outer-end", ..)`; inner done pushes `("inner", r.status, r.did_connect, current().id() == sid)`;
  `tr_sessionFetch(s, options("not a url", outer))`; return `log.lock().unwrap().clone()` (taken right after the
  call returns, still inside the S closure).
- Assertion: labels `== ["outer-start", "inner", "outer-end"]`; every entry has status 0, did_connect false, ran on
  S true.

**G8 `rw19c_fetch_curl_thread_done_runs_on_session_thread`** (S4; M8; MF-1)
- Fixture F-A (no torrent). Listener: `TcpListener::bind("127.0.0.1:0")`, a thread that accepts one connection, reads
  until `\r\n\r\n`, writes `HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nrw19c` and closes.
  `(tx, rx) = mpsc::channel::<(ThreadId, i64, Vec<u8>)>()`. `sid = rw19c_on_s(s, || { let id =
  current().id(); tr_sessionFetch(s, options(format!("http://127.0.0.1:{port}/rw19c"), done)); id })` where done
  sends `(current().id(), r.status, r.body.clone())`. Test thread: `got = rx.recv_timeout(30 s)`.
- Assertion: `got.0 == sid` (the done function runs on the session thread although libcurl completed it on the curl
  thread: `run` at web.rs:561 -> `WebMediator::run` -> `run_in_session_thread`), `got.1 == 200`, `got.2 == b"rw19c"`.

**G9 `rw19c_web_reads_user_agent_cookie_and_proxy`** (S4; M9a, M9b, M9c)
- Precondition asserted with a message: env `no_proxy`/`NO_PROXY` unset (libcurl would bypass the explicit proxy).
- Listener (the proxy): `TcpListener::bind("127.0.0.1:0")`, non-blocking accept loop on its own thread until a stop
  flag; per connection (read timeout 5 s): read the request head up to `\r\n\r\n`, push it as a `String` into
  `heads: Arc<Mutex<Vec<String>>>`, reply `HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\n
  rw19c-body`. It serves every connection (the ip cache's own global-address queries also go through the proxy; they
  get the same answer and are ignored).
- Fixture F-B, label `g9`; before init write `<dir>/cookies.txt` = `rw19c.invalid\tFALSE\t/\tFALSE\t4102444800\t
  rw19c\tcookieval\n` (Netscape format); `s = rw19c_init(dir, &|m| m.insert_or_assign(TR_KEY_proxy_url,
  format!("http://127.0.0.1:{lport}").as_bytes()))`. On S: `tr_sessionFetch(s, options("http://rw19c.invalid/x",
  done))`, done sends `(r.status, r.body.clone())`. Test thread: `got = rx.recv_timeout(30 s)`; stop the listener;
  `rw19c_close(s)`.
- Assertions: `got == (200, b"rw19c-body")`; exactly one head whose first line is `GET http://rw19c.invalid/x
  HTTP/1.1`; in that head (lines compared case-insensitively on the header name) a line `user-agent:
  Transmission/4.1.4` and a `cookie:` line containing `rw19c=cookieval`.

**G10 `rw19c_alt_speed_callback_sees_alt_limit`** (S2 dead field; M10b; MF-2)
- Fixture F-A (no torrent). `rec: &'static Mutex<Vec<(bool, bool, bool)>> = Box::leak(Box::default())`. Callback
  `fn rw19c_alt_cb(s: *mut tr_session, active: bool, by_user: bool, ud: *mut c_void)`: (SAFETY: called by the
  session on its thread with the live session and the `ud` the test registered) push `(active, by_user,
  (*s).top_bandwidth_.is_limited(TR_UP))` into `&*(ud as *const Mutex<..>)`. One `rw19c_on_s`:
  `tr_sessionLimitSpeed(&mut *s, TR_UP, false); tr_sessionSetAltSpeed_KBps(&mut *s, TR_UP, 77);`
  `pre = (*s).top_bandwidth_.is_limited(TR_UP)`; `tr_sessionSetAltSpeedFunc(&mut *s, Some(rw19c_alt_cb), rec as
  *const _ as *mut c_void)`; `tr_sessionUseAltSpeed(s, true)`; `snap = rec.lock().unwrap().clone()`;
  `tr_sessionSetAltSpeedFunc(&mut *s, None, null_mut())`; `tr_sessionUseAltSpeed(s, false)`; return `(pre, snap)`.
- Assertions: `pre == false`; `snap == vec![(true, true, true)]` (the callback runs inline on S, by the user, and the
  top bandwidth is already limited to the alt speed when it runs, session.cc order `update_bandwidth` then callback).
- Note: rw18_regress.rs G32a-c (rw19b) already pin inline emission and `by_user`; G10 adds the order. M10a of r1 is
  dropped (not killable on S, see r1 -> r2).

**G11 `rw19c_lpd_mediator_session_side`** (stage guarded: none; pins the session side kept as recorded, Q1; M11a, M11b,
M11c)
- Fixture F-A; `tor = zeroTorrentInit(NoFiles)`. One `rw19c_on_s`: `allows = (*s).allowsLPD() && (*tor).allows_lpd()`;
  `hs = (*tor).info_hash_string().sv().to_vec()` (40 hex); `let mut m = tr_session__LpdMediator::new(s);`
  `m.setNextAnnounceTime(&hs, 1234)`; `after = (*tor).lpdAnnounceAt`; `listed = m.torrents().iter().find(|i|
  i.info_hash_str[..] == hs[..]).map(|i| i.announce_after)`; `found = m.onPeerFound(&hs,
  tr_address::from_string(b"10.0.0.5").unwrap(), tr_port::from_host(51413))`; `unknown = m.onPeerFound(&[b'0'; 40],
  same address, same port)`; return `(allows, after, listed, found, unknown)`.
- Assertions: `allows`; `after == 1234`; `listed == Some(1234)`; `found == true`; `unknown == false`.

**G12 `rw19c_lpd_drops_its_mediator_once`** (S5; M12)
- Fixture F-A (no torrent). Mock `struct Rw19cLpdMed { s: usize, drops: Rc<Cell<usize>> }` with `Drop` doing
  `drops.set(drops.get() + 1)`; `tr_lpd__Mediator` impl: `bind_address` -> `tr_address` of the asked type (any),
  `port` -> 51413, `allowsLPD` -> false, `torrents` -> empty, `timerMaker` -> (SAFETY: the fixture's session is live
  and the mock is used on its thread) `(*(self.s as *mut tr_session)).timerMaker()`, `onPeerFound` -> false,
  `setNextAnnounceTime` -> nothing. One `rw19c_on_s`: `drops = Rc::new(Cell::new(0))`; `lpd = <dyn
  tr_lpd>::create(Box::new(Rw19cLpdMed { s, drops: drops.clone() }), (*s).event_base())`; `some = lpd.is_some()`;
  `before = drops.get()`; `drop(lpd)`; `after = drops.get()`; return `(some, before, after)`.
- Assertion: `(true, 0, 1)`.

### 4.3 Mutations (lines of 520bd0f3; each applied alone, run with its golden only, reverted)
| id | golden | file:line | exact edit | expected result |
|---|---|---|---|---|
| M1a | G1 | session.rs:4212 | `if !tor.is_null() { unsafe { (*tor).store_filename() } } else { Vec::new() }` -> `if !tor.is_null() { Vec::new() } else { Vec::new() }` | `q1 == ["", ""]`: fails |
| M1b | G1 | session.rs:568 | `(*self.session_).configDir().clone()` -> `(*self.session_).resumeDir().clone()` | queue.json goes to `<dir>/resume/`; `q1` empty: fails |
| M1c | G1 | session.rs:6740 | delete the line (the `if (*this).mayWriteConfigDir() {` block stays, empty) | `q2 == [n2, n1]` (the save-timer file): fails |
| M1d | G1 | session.rs:5248 | delete the line | `q1` empty: fails |
| M2 | G2 | session.rs:7046 | whole line -> `let mut queue_order: Vec<Vec<u8>> = Vec::new();` | loads in directory order: t1 position 0: fails |
| M3a | G3 | announcer.rs:2628 | delete the line (the `if response.external_ip.is_some() {` block stays, empty) | `a` is None or the host's real address, not 8.8.8.8: fails |
| M3b | G3 | session.rs:3016 | whole line -> `return true;` | as M3a: fails |
| M4a | G4 | announcer.rs:2433 | `get__2(info_hash)` -> `get__2(&[0u8; 20])` | getTier finds no tier: `[]`: fails |
| M4b | G4 | announcer.rs:782 | `.get(tor_id)` -> `.get(tor_id + 1)` | deliver finds no torrent, callback not called: `[]`: fails |
| M4c | G4 | announcer.rs:1516 | `.get(self.tor_id)` -> `.get(self.tor_id + 1)` | `tier.torrent()` panics ("torrent of tier", 1521) on S at r2's publishError (or earlier in the session's own upkeep): the test fails (rw19c_on_s times out or the process aborts; container only) |
| M5 | G5 | announcer.rs:3123 | `get__2(&row.info_hash)` -> `get__2(&[0u8; 20])` | no row matches: `(None, None)`: fails |
| M6 | G6 | announcer.rs:3584 | `.torrents().iter() }` -> `.torrents().iter().take(0) }` | `scrapes == []`: fails |
| M7a | G7 | session.rs:4442 | whole line -> `unsafe { tr_session::queue_session_thread(self.session_, move \|\| { let (mut func, response) = payload.into_inner(); func(&response) }) };` | log empty at return: fails |
| M7b | G7 | session.rs:3126 | `web_.is_some()` -> `web_.is_none()` | fetch skipped, log empty: fails |
| M8 | G8 | session.rs:4442 | whole line -> `let (mut func, response) = payload.into_inner(); func(&response);` | done runs on the curl thread: `got.0 != sid`: fails |
| M9a | G9 | session.rs:4426 | whole line -> `None` | no proxy: curl resolves `rw19c.invalid`, fails: status 0: fails |
| M9b | G9 | session.rs:4357 | whole line -> `None` | no User-Agent header (libcurl sends none by default): fails |
| M9c | G9 | session.rs:4339 | `if !tr_sys_path_exists__2(&path, None) {` -> `if true {` | no cookie file, no Cookie header: fails |
| M10b | G10 | session.rs:6251-6252 | move the two `update_bandwidth` lines below the closing `}` of the `if let Some(func)` block (6269), inside the `unsafe` block | `snap == [(true, true, false)]`: fails |
| M11a | G11 | session.rs:4314 | `get__2(&digest)` -> `get__2(&[0u8; 20])` | `after == 0`, `listed == Some(0)`: fails |
| M11b | G11 | session.rs:4294 | whole line -> `info.announce_after = 0;` | `listed == Some(0)`: fails |
| M11c | G11 | session.rs:4257 | `true` -> `false` | `found == false`: fails |
| M12 | G12 | tr_lpd.rs:632 | delete the line | `after == 0` (leak): fails |

12 goldens, 23 mutations. Edits that leave a variable unused compile with a warning only (mutation runs do not run
clippy). M4c may abort the test process (a panic on S): it runs inside the container like every mutation (worker
rules: no host crash).

### 4.4 Procedure
- Base check: all 12 goldens pass on 520bd0f3 + the new file, then on the S0 commit (`scripts/dev.sh` cargo test,
  filter `tests::rw19c_regress`).
- Mutations: for each row of 4.3 in the S0 worktree: apply the edit, run the one golden (`tests::rw19c_regress::
  <name>`), keep the log `ci-logs/rw19c-<id>.log` with the rc, revert (`git diff` empty for production files before
  the next row). Killed = the golden fails (assertion, timeout or abort). A survivor stops the S0 worker and goes to
  the COORD with its log.
- Later stages: every stage re-runs all 12 goldens; S4's gate also runs `tests::rw10_webseed_golden` (4.6) and
  `tests::web_test`, `tests::bug40_regress`, `tests::bug54_regress`, `tests::uns06b_regress` (the changed call lines).

### 4.5 Unsafe booking (tests, S0)
| piece | unsafe |
|---|---|
| H1 `rw19c_on_s` (run_in_session_thread) | 1 |
| H2 `rw19c_close` (tr_sessionClose) | 1 |
| G1 two S closures | 2 |
| G2 two S closures | 2 |
| G3, G4, G5, G6 one S closure each | 4 |
| G7 S closure + nested `tr_sessionFetch` in the done function | 2 |
| G8, G9 one S closure each | 2 |
| G10 S closure + callback | 2 |
| G11 one S closure | 1 |
| G12 S closure + mock `timerMaker` | 2 |
| total | **19** (range +17..+23: a worker may need one block more or less per golden; more than +23 stops for the COORD) |

### 4.6 Existing coverage named (SF-7c)
`clamp` on the curl thread through the session's WebMediator: `tests::rw10_webseed_golden::
rw10WebseedFetchesBlocksAndCountsThroughput` (webseed.rs:534 sets `speed_limit_tag`, so each received chunk calls
`self.shared.mediator.get().clamp(tag, bytes_used)` at web.rs:338 on C; the blocks arrive and the piece speed is
above 0 only if `clamp` admits the bytes). After S4 that call reaches the mediator through the owned Box. No RW-19c
mutation: both points that would kill it (web.rs ~337, session.rs ~4404) are A91's lines.

## 5. Plan entry (docs/audit/PLAN-units-rewrites.md, after "### RW-19b")

### RW-19c per-call session context in the mediators and the announcer (from RW-31f design r4; D-10600 Q1)
- Design: context per call where a caller holds the session (queue mediator built per call from `&config_dir_` and
  `&torrents_`; `set_global_address(&self)`; `fetch` keeps its raw receiver and reaches `web_` once, shared, with
  `tr_web::fetch(&self)`); thread-crossing callbacks carry one documented contract (the web mediator, owned by
  `tr_web`, `Send + Sync` stated once on a private wrapper built only in the session constructor; the curl thread
  calls only `now`, `clamp` in A91's form and `run` through `SessionLoops`); loop-dispatched mediators keep the
  upstream reference (port forwarding, ip cache, announcer UDP, DHT, LPD session side, alt speeds; announcer
  `session`; tier `session`; tr_udp_core `session_` and BoundSocket `cb_data_` recorded) with their readers traced;
  the announcer's whole-session `&mut` reads become the const overload; tr_lpd owns its mediator as a `Box`; tr_dht
  keeps its raw mediator (`&self` members need the `&mut` API). Design docs/audit/batches/B101/RW-19c-design.md (r2).
- Where: `session.rs` (mediators 547-661 and the wrapper at 662, 3008-3018, 3117-3133, fields 3696/3702/3711, queue
  calls 5248/6740/7046, constructor 8422-8508), `announcer.rs` (782, 1516, 2433, 2628, 3123, 3584), `web.rs`
  (209-221, 701-703, 733, 740), `tr_lpd.rs` (546-652, 1353), `crates/utils/src/show.rs` 639/641; tests web_test,
  bug40, bug54, uns06b call lines (24); lines of 520bd0f3.
- Medium (ownership of the web mediator crosses the curl thread; order of effects kept) · G0, full ASan, GS, GRPC,
  GPe, Miri on the session-less parts (queue mediator, lpd ownership), new tests::rw19c_regress (12 goldens, 23
  mutations) · RW-31f (S4c for S4; landed for S5), A91 (R3 for S4), RW-19b · n · opus · M
- Done when: S0-S6 on `port` (or S0-S3 with S4-S5 as wave 2, Q2), production unsafe down by 8 to 10 with each stage's
  measured delta in its note, every golden passing at every stage, the D-685 booking per stage in the record, DEV
  rows written, and RW-19 items 1, 3 (data part) and 12 marked done here or closed as recorded per the OWNER's Q1
  ruling.

## 6. Open questions for the OWNER
- Q1 (closes): close as recorded, sound with the sec. 1.3 trace, the stored session pointers that serve
  loop-dispatched callbacks (port forwarding, ip cache, announcer UDP, DHT and LPD session side, alt speeds, the
  announcer's `session`), plus the two session-owned ones found in review (tr_udp_core `session_`, session.rs:914,
  and BoundSocket `cb_data_`, 223; sec. 1.1b)? A per-call context there needs the driver to own the session;
  `SessionLoops` does not. Recommendation: yes (the D-19045 R5 form); they are upstream's `tr_session& session_`. For
  tr_udp_core the record keeps one open item: the trace of `session()` readers that might write session memory while
  the borrow is an argument (tr_udp.rs is C100's file; trace after RW-31f).
- Q2 (waves): S0-S3 in B101 now (no RW-31f or A91 line), S4-S5 as RW-19c wave 2 after RW-31f lands (S4 also after
  A91)? Recommendation: yes; it keeps B101 off C100's file and off A91's lines.
- Q3 (S4 cost, restated per review SF-3): S4 changes 24 test lines (web_test.rs 14: one derive inserted, 3 bindings and
  3 creation lines in the upstream-ported tests, the rw09 helper (2), `Med`'s derive (1) and its four shared fields
  (4); bug40_regress.rs 6; bug54_regress.rs 2; uns06b_regress.rs 2) and 2 utils lines (show.rs 639, 641), for -2
  production unsafe; no assertion line and no rw09 creation line changes. Take it, or keep the borrowed `MediatorRef`
  and record it? Recommendation: take it; it removes the last lifetime-erased mediator borrow (and the inline-field
  borrow hazard of sec. 1.3) and states the curl-thread contract once, on a private type.
- Q4 (booking): S3's second raw deref of `this` disappears (the call on `&tr_web` is safe). Book -1 as a removal, or 0
  as a merge under D-685? Recommendation: -1; no unsafe operation remains at that point (review 1 agrees).
- Q5 (finding F1, pre-existing; proposed new BUG unit, number by the OWNER): `tr_dht_impl` passes `self.self_` (the
  `Box::into_raw` root) as libdht's closure while a `&mut self` is protected, and the synchronous callback reads
  `(*self__).mediator_` through that root (tr_dht.rs:1050, 1060): UB under Stacked Borrows (the read pops the
  protected Unique; under Tree Borrows the reference is still Reserved there, so not UB). Two paths:
  (a) `periodic(&mut self)` (986-996), called from `on_periodic_timer(&mut self)` (965) and `handle_message(&mut
  self)` (676), every DHT reply carrying values (`dht_periodic` -> callback, dht.c:2165-2169);
  (b) `announce_torrent(&mut self)` (887-892), called from `on_announce_timer(&mut self)` (905-948): `dht_search` calls
  the callback synchronously for peers stored locally (dht.c:1337-1358, `DHT_EVENT_VALUES/VALUES6`).
  Fix: pass `self as *mut Self as *mut c_void` instead of `self.self_ as *mut c_void` at 892 and 996 (upstream passes
  `this`): the callback's read becomes a child access of the protected reference; 0 unsafe change; valid because
  libdht uses the closure only during the call (dht.c:1123, 1261, 1351, 2165; nothing stores it). Lines 891-892 and
  995-996 are outside C100's tr_dht.rs grant (1400-1475), so the unit need not wait for RW-31f. Regression test:
  dht_test.rs's mock API calls the callback inside `periodic` and inside `search`, run under Miri (both paths).
  Recommendation: new unit, not RW-19c.
- Q6 (`tr_tier.session`): keep the port-only field (stands in for upstream's `tier->tor`, RW-20 B65) and record it, or
  pass the session per call from the announcer (about 11 reader lines, 0 unsafe gain)? Recommendation: keep.
- Q7 (DHT holder): keep tr_dht's raw mediator (its const members `swarm_status` 728-751 and `save_state` 1077-1101
  reach the `&mut` libdht API through it; a `Box` would need `&mut` from `&self`)? Recommendation: keep, record the
  reason in DEV tr_dht.028.
- Q8 (`set_global_address` const-ness): upstream's member is non-const (session.h:1118); the Rust form takes `&self`
  (the cache locks inside). Accept as a DEV row? Recommendation: yes.
- Observation (not a finding of this unit): `tr_sessionClose`'s `# Safety` boilerplate says "the caller holds the
  session thread" (6864-6866) while its body asserts `!am_in_session_thread()` (6870); the goldens follow the body.
  The text belongs to whoever owns the SESSION-B2 `# Safety` texts.
