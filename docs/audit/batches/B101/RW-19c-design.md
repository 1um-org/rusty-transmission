# RW-19c design r1: per-call session context in the 8 mediators and the announcer (B101, worker 101-D1 opus; no code)

Base: 520bd0f3 (branch A98-RW, track A's gated RW-19b wave 3). Rust lines are of that base, `crates/libtransmission/src/`
unless named. Upstream lines are of `upstream/libtransmission/`.
Scope (D-10600 Q1, D-19056 (b)): RW-19 item 1 (mediators keep `*mut tr_session`; context per call), item 12 (announcer
`*mut tr_session`, UNS-06 rest, D-19027) and the data part of item 3 (DEV session.100 `fetch`, session.101
`set_global_address`). Not in scope: the run/queue/lock part of item 3 and R1 (RW-31f S4c, `SessionLoops`), R3
`WebMediator::clamp` (A91, RS-04 first step, D-19055 (e)), BUG-95 (timer closures, after RW-31f).
Read: A88 RW-19-design.md sec. 2 (items 1, 3, 12), 5, 8 (R3); PLAN RW-19, RW-19b; review session.md "Ownership model"
and rewrite candidate 3; RW-31f design r4 (C100-D) sec. 2.6, 2.7, 2.9, 7; D-685, D-19045, D-19050, D-10600, D-19056.
Unsafe base (scripts/count-unsafe.sh on 520bd0f3): total 1948, production 1160, tests 788; session.rs 261,
announcer.rs 65, announcer_udp.rs 13, tr_dht.rs 44, tr_lpd.rs 12, web.rs 9, port_forwarding.rs 9,
session_alt_speeds.rs 8, ip_cache.rs 1, torrent_queue.rs 0.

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
  thread-crossing contract), S5 LPD owns its mediator, S6 records.
- Unsafe: production **-10** (range -10..-8: S1 -2, S2 -2, S3 -1 (0..-1), S4 -2, S5 -3), tests **+14** (range +12..+20,
  S0 only). Booked per D-685: no block merges, nothing moved into a helper; S4's two `unsafe impl` lines on the
  mediator replace the two on `MediatorRef` and are booked as a move (0), only the deref and the transmute count.
- Dependencies: S0-S3 need no RW-31f and no A91 line; S4 needs A91 (R3 form of `clamp`) and RW-31f S4c (registry) on
  `port`; S5 needs RW-31f landed (tr_lpd.rs is C100's whole file). peer_mgr.rs and torrent.rs: no line. A91's web.rs
  ~337 and session.rs ~4404: no line (S4 keeps `mediator.get()` so the reader lines stay).
- Behaviour change: none. Same calls in the same order; every change is a receiver, ownership or place form.
- Finding F1 (pre-existing, out of scope, sec. 6 Q5): the libdht callback reaches `tr_dht_impl` through `self_` while
  `periodic(&mut self)` is protected (tr_dht.rs:986-996 -> 1030-1060).

## 1. Inventory (520bd0f3)

### 1.1 Session back-pointers held by mediators (session.rs)
Threads: S = session thread (loop dispatch or code running on it), C = curl thread, A = any caller thread of the C API.
"u" = unsafe keyword sites in the method; "tor" = derefs of a torrent pointer that the lookup returns (not back-pointer
derefs, unchanged by this unit).

| mediator (struct; field) | owner of the mediator | methods and their back-pointer derefs | readers (who calls) | threads |
|---|---|---|---|---|
| AltSpeedMediator (258-261; `session_` 260) | `tr_session_alt_speeds.mediator_` Box (session_alt_speeds.rs:550), set at session.rs:8503; dead copy in session field `alt_speed_mediator_` 3702 (written 8424/8475/8501, never read) | `time` 6231 (none); `is_active_changed` 6240-6277: `SessionPtr::new` 6244, closure block 6248, `run_in_session_thread` 6276 (u 2) | `set_active__2` (session_alt_speeds.rs:737-750), reached from `tr_sessionUseAltSpeed` 6504-6507 (A), `load` (setSettings, S), `check_scheduler` (on_now_timer, S) | A (hop), S (closure) |
| AnnouncerUdpMediator (328-330) | `tr_announcer_udp` (`Rc<RefCell<Box>>`, announcer_udp.rs:716, 1340, 1718), created 8512 | `sendto` 297 (field place `udp_core_`), `announce_ip` 309, 317 (whole `&tr_session`) (u 3) | tau_tracker send/announce (announcer_udp.rs), from announcer upkeep and UDP reads | S |
| DhtMediator (410-413) | `tr_dht_impl.mediator_` raw from `Box::into_raw` (tr_dht.rs:530, 1542), created 5705 | `config_dir` 374, `may_write_config_dir` 385, `timer_maker` 396, `torrents_allowing_dht` 4136 (+tor 4145, 4149), `torrent_info_hash` 4167 (+tor 4172), `add_pex` 4189 (+tor 4194) (u 6 + tor 4) | tr_dht ctor 548-574, Drop 612, on_announce_timer 920-948, libdht callback 1050/1060 | S |
| PortForwardingMediator (526-528) | `tr_port_forwarding_impl.mediator_` Box (port_forwarding.rs:556), created 8505 | `incoming_peer_address` 462, `advertised_peer_port` 473, `local_peer_port` 484, `timer_maker` 495, `on_port_forwarded` 507, 510, 513 (raw `onAdvertisedPeerPortChanged`) (u 7) | natPulse (port_forwarding.rs:440-496) from the timer (299), `local_port_changed` (203, from session.rs:5649) and `set_enabled`/`stopForwarding` (271, from session.rs:7490) | S |
| QueueMediator (582-584; session field `torrent_queue_mediator_` 3711) | session field, set 8422/8467 (null placeholder), 8499 | `config_dir` 568, `store_filename` 4209 (+tor 4212) (u 2 + tor 1) | `to_file` (torrent_queue.rs:347) from saveImpl 5248 and closeImplPart1 6740; `from_file` (379) from session_load_torrents 7046 | S |
| WebMediator (633-635; session field `web_mediator_` 3696) | session field, set 8480 (null placeholder), 8507; borrowed by `tr_web` as `MediatorRef` (web.rs:211-221) via the transmute at 733 | `cookieFile` 4336, `bind_address_V4` 4368, `bind_address_V6` 4388, `clamp` 4408, 4412 (+tor 4415) [A91], `proxyUrl` 4426, `run` 4440 (AssertSend), 4442 (u 8 + tor 1); `userAgent`, `now`: none | `create` reads cookieFile/userAgent (web.rs:729-730, constructor thread); `fetch` reads proxyUrl/bind (745-746, fetch caller); curl thread: `now` (294, 791), `clamp` (338), `run` (561) | S/A (create, fetch), C (now, clamp, run) |
| LpdMediator (737-739) | `tr_lpd_impl.mediator_` raw from `Box::into_raw` (tr_lpd.rs:551, 1353), created 5681 | `bind_address` 684, `port` 695, `allowsLPD` 706, `timerMaker` 717, `onPeerFound` 4234 (+tor 4237, 4251, 4255), `torrents` 4270 (+tor 4279-4294), `setNextAnnounceTime` 4314 (+tor 4319) (u 7 + tor 9) | tr_lpd init/timers/onCanRead (tr_lpd.rs:817-1267) | S |
| IPCacheMediator (839-841) | `tr_ip_cache.mediator_` Box (ip_cache.rs:262, 505), created 8506 | `fetch` 785 (raw `tr_session::fetch`), `settings_bind_addr` 801, 807, `timer_maker` 828 (u 4) | ip_cache ctor 494, update_source_addr 614, update_global_addr 681 (timers, setSettings, onAdvertisedPeerPortChanged) | S |

Stale SAFETY texts: 4233 and 4313 say `torrents(&mut self)` forms a temporary `&mut tr_session`; the code reads the
field place `torrents_.get__2` (shared). Fixed in S1 (text only).

### 1.2 Subsystem-held mediator pointers and the announcer's session pointer
| holder | pointer | unsafe sites | threads |
|---|---|---|---|
| web.rs:211 `MediatorRef(*mut (dyn tr_web__Mediator + 'static))`, field `Shared.mediator` 277 | lifetime-erased borrow of the session field `web_mediator_` | `unsafe impl Send` 214, `unsafe impl Sync` 216, `get` 220, transmute 733 (4 of web.rs's 9) | S/A + C |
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
- Loop-dispatched entries (timers, FdWatch callbacks, libdht callback, libutp) start from `session_thread_func`, which
  holds no session reference; the first frame derefs the stored raw pointer.
- Synchronous entries from session code: lpd/dht create (setSettings__2 5681, 5705), port forwarding
  (`local_port_changed` 5649, `set_enabled` 7490), ip_cache update (setSettings__2, onAdvertisedPeerPortChanged),
  alt speeds (`tr_sessionUseAltSpeed` 6507, `load`, `check_scheduler`), queue (5248, 6740, 7046): all run under raw
  receivers with field places (D-115(a1), RW-18, RW-19b S1 item 32; D-19045 R5 closed the item-4 setters), so no
  session `&mut` is protected across them.
- Curl thread: `now` (no session), `clamp` (A91 R3), `run` (`run_in_session_thread` retags `&mut
  (*session).session_thread_` today: R1, RW-31f S4c removes it). `cookieFile`/`userAgent` are read once in
  `tr_web::create` on the constructing thread (session.rs:8508), `proxyUrl`/`bind_address_*` in `tr_web::fetch` on the
  fetching thread (web.611, before the queue lock).
- Thread hop of the alt speed mediator: `set_active__2` may run on any thread (`tr_sessionUseAltSpeed`, upstream
  too); the mediator only builds a `SessionPtr` and queues; the session is dereferenced in the closure on S.
- Remaining hazard in scope: the five announcer `torrents()` sites form a whole-session `&mut` from loop-dispatched
  code; it invalidates any shared session reference live up the stack (an RPC handler holding `&tr_session` that
  reaches `tr_announcerManualAnnounce` -> tier log name -> `torrent()` -> 1516). S1 replaces them by the const
  overload `torrents__2(&self)` (session.rs:1989), which upstream has (`torrents() const`).
- `fetch` (.100): `web_->fetch` can complete synchronously (BUG-40: an unparsable URL runs the done function inline
  via `WebMediator::run` -> `run_in_session_thread` inline on S, web.rs:755-762). Done functions write session memory
  (rpcimpl blocklist update -> `blocklists_`; announcer -> `set_global_address`), so a protected `&tr_session` across
  `web_->fetch` is unsound: the raw receiver stays. Today `(*this).web_.as_mut().unwrap().fetch(..)` also keeps a
  protected `&mut tr_web` across that inline done function, and a done function that fetches again forms a second
  `&mut tr_web` (UB under Stacked Borrows); S3 removes it with `tr_web::fetch(&self)`.

## 2. Target design and stages
Rule (D-19045, D-19050): soundness first; among sound forms the lowest count that keeps upstream's function structure
and order of effects; no unsafe moved into helpers or macros (D-685). Per mediator:

| mediator / holder | target | stage |
|---|---|---|
| QueueMediator | context per call: built at each call from `&config_dir_` and `&torrents_` (disjoint from `torrent_queue_`); no stored pointer, no session field | S2 |
| AltSpeedMediator | keeps one `*mut tr_session` (thread hop via `SessionPtr`, as now); dead session field `alt_speed_mediator_` removed | S2 |
| WebMediator | thread-crossing: owned by `tr_web` as `Box<dyn tr_web__Mediator + Send + Sync>`; the one documented thread-crossing contract is the mediator's `unsafe impl Send/Sync` (SessionPtr is not reused: its contract is "dereferenced on the session thread only" and `clamp` runs on C) | S4 |
| LpdMediator holder (tr_lpd) | owned `Box<dyn tr_lpd__Mediator>` field instead of the leaked raw pointer | S5 |
| DhtMediator holder (tr_dht) | kept raw (sec. 5) | - |
| PortForwarding, IPCache, AnnouncerUdp, Dht, Lpd (session side) | keep the upstream reference; recorded sound (sec. 1.3) | S6 (record) |
| announcer `session` (item 12) | kept (upstream `tr_session* const session`); whole-session `&mut` reads become `torrents__2()` | S1 |
| `tr_tier.session` | kept (port stand-in for `tier->tor`), recorded (Q6) | S6 |
| `set_global_address` (.101) | `fn set_global_address(&self, ..)`: upstream body is const-compatible (`ip_cache_` has interior locking) | S1 |
| `fetch` (.100) | raw receiver kept (sec. 1.3); body reaches `web_` once, shared; `tr_web::fetch(&self)` | S3 |

### S0 goldens (sec. 4)
- Files: new `tests/rw19c_regress.rs`; `tests/mod.rs` one line `pub mod rw19c_regress;` inserted at 430 (sorted
  position after `pub mod rw18_regress;` 429; RW-31f inserts at 450-451, no clash).
- Order: no production line. Unsafe: production 0; tests +14 (range +12..+20; the session raw-pointer calls of the
  fixture, `tr_sessionFetch`, `onAnnounceDone`/`onScrapeDone`/`upkeep` calls, the run_in_session_thread hops).
- Gate: every golden passes on 520bd0f3 and on the S0 commit; every mutation killed (one log per mutation, applied,
  run, reverted, as rw15e/f, inside the container).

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

### S2 per-call queue mediator; dead alt-speed field
- Files/lines: session.rs 547-592 (QueueMediator: `pub struct tr_session__QueueMediator<'a> { config_dir_: &'a [u8],
  torrents_: &'a tr_torrents }`, `new(config_dir, torrents)`, `config_dir` returns `self.config_dir_.to_vec()`),
  4203-4215 (`store_filename`: `let tor = self.torrents_.get(id);`, the tor deref at 4212 stays), 3711 (field
  removed), 3702 (dead field removed), 5246-5248, 6740, 7045-7046 (calls build the mediator from the field places:
  `to_file(&tr_session__QueueMediator::new(&(*this).config_dir_, &(*this).torrents_))`), 8422, 8424, 8467, 8475
  (placeholders removed; 8423 and 8426 stay), 8499, 8501 (re-creation removed; 8503 stays). The C100 registration line goes after 8494
  (RW-31f S4c): textual neighbour of 8496-8503; whoever lands second rebases (D-647 pattern).
- Order of effects: upstream session.h:242-259, session.cc:250-254 (`store_filename` = `torrents().get(id)` then
  `tor->store_filename()`), 751 and 1448 (`to_file`), 1592 (`from_file`): same reads in the same order; `to_file` calls
  `store_filename` per id then `config_dir` (torrent_queue.rs:350-353), unchanged. Upstream builds the mediator once
  (`QueueMediator torrent_queue_mediator_{ *this }`, session.h:1415); a per-call value with the same two reads is a
  data-layout deviation (DEV session.457 narrowed, new row for the per-call mediator), no function changes.
- Soundness: `&(*this).config_dir_` and `&(*this).torrents_` are disjoint from `&mut (*this).torrent_queue_`; the
  mediator lives for the one call; nothing in `to_file`/`from_file` writes session memory.
- Unsafe: production -2 (568, 4209); the call sites sit in existing blocks (booked 0, named). Tests 0 (the trait and
  torrent_queue_test's MockMediator are unchanged).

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

### S4 web owns its mediator (item 1, web; the one thread-crossing contract)
- Prerequisites on `port`: A91 (R3: `clamp` no longer forms a whole-torrent `&mut` on C) and RW-31f S4c (`run` ->
  `run_in_session_thread` -> `SessionLoops`: C touches no session memory except under `clamp`'s A91 form).
- Files/lines: web.rs 209-221 (`struct MediatorRef(Box<dyn tr_web__Mediator + Send + Sync>)` with a safe `get(&self)
  -> &dyn tr_web__Mediator { &*self.0 }`; the two `unsafe impl` and the raw deref go), 701-734 (`pub fn create(mediator:
  Box<dyn tr_web__Mediator + Send + Sync>) -> Box<tr_web>`; reads cookieFile/userAgent from the Box before moving it
  into Shared, same order; transmute gone), plus a forwarding `impl<T: tr_web__Mediator + ?Sized> tr_web__Mediator for
  std::sync::Arc<T>` (safe) so tests that inspect their mediator keep a clone; session.rs 594-661 (WebMediator struct:
  `// SAFETY:` contract and `unsafe impl Send` + `unsafe impl Sync for tr_session__WebMediator`), 3695-3696 (field
  `web_mediator_` removed), 8480, 8507-8508 (`(*this).web_ = Some(tr_web::create(Box::new(tr_session__WebMediator::
  new(this))))`); crates/utils/src/show.rs 641 (`tr_web::create(Box::new(mediator))`); test call lines (listed with
  reason "create takes the owned mediator"): bug54_regress.rs:28, bug40_regress.rs:14, 57, 96, web_test.rs:135, 162,
  187, 222 (rw09_create takes an `Arc<Med>`; each rw09 test's creation line passes a clone, the inspection lines stay
  byte-identical), uns06b_regress.rs:141. Reader lines web.rs 294, 338 (A91), 561, 745, 791 unchanged (`.get()` kept).
- Order of effects: web.h:176 `create(Mediator&)` with the session's `WebMediator web_mediator_{ this }`
  (session.h:1459-1460): create reads the same two values in the same order and spawns the curl thread at the same
  point; ownership is the precedent of tr_dht/tr_lpd/port forwarding/ip_cache/alt speeds/announcer_udp (DEV
  session.581, .590, .600, .606). The mediator is dropped with Shared (after the curl thread's join in
  `Drop for tr_web`, or on the curl thread if its Arc is the last); the session's WebMediator has no Drop body.
- SAFETY text of the contract (once, above the two impls): "the mediator holds the session address; the curl thread
  calls only `now` (no session access), `clamp` (A91 form: <cite>) and `run` (posts through `SessionLoops`, no session
  memory); `cookieFile`/`userAgent`/`proxyUrl`/`bind_address_*` run on the thread that creates the web object or calls
  fetch, as upstream; the session outlives the web object (`web_` is dropped, joining the curl thread, before the
  session memory is freed, RW-31f sec. 2.7)".
- Unsafe: production -2 (web.rs -4: 214, 216, 220, 733; session.rs +2: the two impls). Per D-685 the two impls are a
  move of the `MediatorRef` impls (booked 0); the deref and the transmute are real removals. Tests 0.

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

### S6 records
DEV rows: session.100 (reason reworded: synchronous done re-entry), session.101 (`&self`), session.457 (narrowed: the
queue and alt placeholders are gone), new rows for the per-call QueueMediator, `tr_web::fetch(&self)` (web), web
mediator ownership (web, session), tr_lpd.204 reworded. PLAN: RW-19c status, RW-19 items 1/3/12 pointer "done in
RW-19c", the closes of Q1. F1 entry if the OWNER makes it a unit (Q5). Unsafe 0.

### Cell total
| stage | production | tests | needs |
|---|---|---|---|
| S0 | 0 | +14 (+12..+20) | - |
| S1 | -2 | 0 | - |
| S2 | -2 | 0 | - |
| S3 | -1 (0..-1) | 0 | - |
| S4 | -2 | 0 | A91, RW-31f S4c |
| S5 | -3 | 0 | RW-31f landed |
| S6 | 0 | 0 | - |
| total | **-10 (-10..-8)** | **+14 (+12..+20)** | |
A stage whose measured production delta exceeds its row by more than +1 stops for the COORD.

## 3. Dependencies and overlaps
- RW-31f (C100, in flight): S0-S3 can run before it; S4 needs its S4c on `port` (the Send/Sync contract states that
  `run` touches no session memory); S5 needs it landed (tr_lpd.rs). If the cell must close before RW-31f lands, S4
  and S5 form RW-19c wave 2 (Q2).
- RW-31f granted lines (target/sched/inflight-C.txt) against RW-19c lines: session.rs 1940-1973, 2019-2027, 3800,
  4525-4591, 6867-6871 untouched; 8494 (registration insert) is a textual neighbour of S2's 8496-8503 edits (rebase);
  tr_lpd.rs whole file (S5 after landing); tr_dht.rs 1400-1475, announcer_udp.rs 1778-1860, announcer_http.rs 36:
  untouched; tests/mod.rs 450-451 vs RW-19c 430: no clash.
- A91 (RS-02 + RS-04, R3 first): RW-19c needs **no line** in peer_mgr.rs or torrent.rs. web.rs ~337 and session.rs
  ~4404: no line (S4 keeps `mediator.get()` at 338 and does not touch `clamp`'s body); S4 cites A91's `clamp` form in
  its SAFETY text, so S4 runs after A91 lands.
- D-647 request (exact lines, at 520bd0f3): announcer.rs 780-782, 1514-1516, 2431-2433, 2627-2628, 3121-3123,
  3582-3584 (S1). announcer_udp.rs, announcer_http.rs: none. web.rs 209-221, 277 (only if the field type line must
  change), 701-734, 740. session.rs 547-592, 594-661, 3008-3018, 3117-3133, 3695-3696, 3702, 3711, 4203-4215, 4233,
  4313, 5246-5248, 6740, 7045-7046, 8422, 8424, 8467, 8475, 8480, 8499-8501, 8507-8508. tr_lpd.rs 546-552, 628-652,
  1353 (after RW-31f). crates/utils/src/show.rs 641. Tests: new tests/rw19c_regress.rs, tests/mod.rs 430, and the S4
  call lines listed above.
- RS-05 (same cell B101): its "user agent from version macro" touches `WebMediator::userAgent` (4354-4360) and
  "non-`Option` subsystems" touches `web_`/`ip_cache_` (S3's 3126-3129, S1's 3016): line-disjoint order inside the cell,
  RW-19c S1-S3 first, RS-05 rebases.
- BUG-95 (after RW-31f): independent; the mediators' `timerMaker()` closures are its callers, not RW-19c's lines.

## 4. Golden tests (S0): tests/rw19c_regress.rs
Fixture: the SessionTest fixture (`zeroTorrentInit`, sandbox) where a torrent is needed; a plain `tr_sessionInit` in
a fresh dir (rw18_regress.rs:19-58 shape, copied, not imported) where a restart or a settings key is needed. Helpers
from announcer_test.rs that are `pub(crate)` (`rw20_impl`, `bug23_announcer`) are used; trackers are set with
`tr_torrentSetTrackerList`. No golden calls a function whose signature a stage changes, so no golden line changes
after S0. Every golden passes on 520bd0f3; each mutation is applied to 520bd0f3, run, reverted.

| test | pins | stage guarded | mutation (base code) | kill |
|---|---|---|---|---|
| G1 `rw19c_queue_file_lists_store_filenames_in_queue_order` | two magnet torrents, the second moved to queue position 0; after `tr_sessionClose` `<config>/queue.json` is `[store_filename(t2), store_filename(t1)]` (names taken before close) | S2 | M1a `store_filename` returns `Vec::new()` (4212); M1b `config_dir` returns `resume_dir_` (568); M1c closeImplPart1 skips `to_file` (6740) | M1a entries empty; M1b/M1c no file at the path |
| G2 `rw19c_queue_order_restored_on_load` | restart in the same dir, `tr_sessionLoadTorrents`: queue positions follow queue.json (hashes chosen so the directory order is the opposite) | S2 | M2 `from_file` result replaced by empty at 7046 | positions in directory order |
| G3 `rw19c_announce_external_ip_sets_global_address` | onAnnounceDone with `external_ip` 8.8.8.8 -> `global_address(TR_AF_INET) == Some(8.8.8.8)`; then 192.168.133.133 -> unchanged (ip_cache_test.rs:325-327 table) | S1 | M3a the call at announcer.rs:2628 removed; M3b `set_global_address` returns `true` without the cache call (3016) | global address None |
| G4 `rw19c_announce_done_finds_torrent_by_hash` | onAnnounceDone for the torrent's hash delivers the events to the torrent callback (recorded via `bug23_announcer(tor).callback`); a response for an unknown hash delivers nothing and does not panic | S1 | M4a `get__2(info_hash)` -> `get__2(&[0; 20])` at 2433; M4b `get(tor_id)` -> `get(tor_id + 1)` at 782 | no event recorded |
| G5 `rw19c_scrape_rows_matched_by_hash` | onScrapeDone with two rows (unknown hash first, then the torrent's, seeders 9): the tracker view shows seeders 9 | S1 | M5 3123 lookup returns null for every row | seeders not set |
| G6 `rw19c_upkeep_scrapes_due_tier` | `announce_test_sink` installed, tier `scrapeAt` in the past, `tr_announcer_impl::upkeep` on S: one scrape request for the tracker's scrape URL | S1 | M6 the loop at 3584 iterates nothing (`.take(0)`) | no request |
| G7 `rw19c_fetch_bad_url_completes_inline_on_session_thread` | on S, `tr_sessionFetch` of an unparsable URL: the done function has run when the call returns, on S, status 0, did_connect false | S3, S4 | M7a `WebMediator::run` uses `queue_session_thread` (4442); M7b `fetch` inverts the `web_.is_some()` test (3126) | not run at return |
| G8 `rw19c_fetch_off_thread_done_runs_on_session_thread` | from the test thread, same fetch: the done function runs on the session thread id (recorded by a run_in_session_thread probe), never on the caller | S4 | M8 `WebMediator::run` calls `func(&response)` directly | caller thread id |
| G9 `rw19c_web_reads_user_agent_cookie_and_proxy` | `cookies.txt` written in the config dir before init, `proxy_url` set to a test listener on 127.0.0.1; fetch `http://rw19c.invalid/x`: the listener receives the absolute-URI request line, `User-Agent: Transmission/4.1.4` and the cookie; done sees 200 and the body | S4 | M9a `proxyUrl` returns None (4426); M9b `userAgent` returns None (4357); M9c `cookieFile` returns None (4336-4347) | M9a status 0 (name not resolvable); M9b/M9c header missing |
| G10 `rw19c_alt_speed_toggle_off_thread_callback_on_session_thread` | `tr_sessionSetAltSpeedFunc` callback; `tr_sessionUseAltSpeed(true)` from the test thread: the callback runs on S with (true, user=true) and sees the top bandwidth already at the alt limit | S2 | M10a closure run directly in `is_active_changed` (6276); M10b `update_bandwidth` calls moved after the callback (6251-6252) | M10a wrong thread; M10b old limit |
| G11 `rw19c_lpd_mediator_session_side` | on S with a torrent: `tr_session__LpdMediator::new(session)`: `torrents()` lists its hash string and `announce_after`; `setNextAnnounceTime(hash, 1234)` sets `lpdAnnounceAt`; `onPeerFound(hash, 10.0.0.5, 51413)` true, unknown hash false | S1 (texts), S5 | M11a `setNextAnnounceTime` looks up a zero digest (4314); M11b `torrents()` stores `announce_after: 0` (4294); M11c `onPeerFound` returns false after adding (4257) | value unchanged / 0 / false |
| G12 `rw19c_lpd_drops_its_mediator_once` | `<dyn tr_lpd>::create(Box::new(mock), base)` (lpd_test.rs shape) with a mock whose Drop bumps an `Rc<Cell<usize>>`; after the lpd object drops the count is 1, and `allowsLPD` was queried by announce upkeep before | S5 | M12 the free at tr_lpd.rs:632 removed | count 0 (leak) |

12 goldens, 22 mutations. Tests unsafe +14 (G1-G2 raw session calls 3, G3-G6 4, G7-G8 3, G9 1, G10 1, G11 1, G12 1).

## 5. Plan entry (docs/audit/PLAN-units-rewrites.md, after "### RW-19b")

### RW-19c per-call session context in the mediators and the announcer (from RW-31f design r4; D-10600 Q1)
- Design: context per call where a caller holds the session (queue mediator built per call from `&config_dir_` and
  `&torrents_`; `set_global_address(&self)`; `fetch` keeps its raw receiver and reaches `web_` once, shared, with
  `tr_web::fetch(&self)`); thread-crossing callbacks carry one documented contract (the web mediator, owned by
  `tr_web`, `Send + Sync` stated once; the curl thread calls only `now`, `clamp` in A91's form and `run` through
  `SessionLoops`); loop-dispatched mediators keep the upstream reference (port forwarding, ip cache, announcer UDP,
  DHT, LPD session side, alt speeds; announcer `session`; tier `session`) with their readers traced sound; the
  announcer's whole-session `&mut` reads become the const overload; tr_lpd owns its mediator as a `Box`; tr_dht keeps
  its raw mediator (`&self` members need the `&mut` API). Design docs/audit/batches/B101/RW-19c-design.md.
- Where: `session.rs` (mediators 547-661, 3008-3018, 3117-3133, fields 3696/3702/3711, queue calls 5248/6740/7046,
  constructor 8422-8508), `announcer.rs` (782, 1516, 2433, 2628, 3123, 3584), `web.rs` (209-221, 701-740),
  `tr_lpd.rs` (546-652, 1353), `crates/utils/src/show.rs` 641; lines of 520bd0f3.
- Medium (ownership of the web mediator crosses the curl thread; order of effects kept) · G0, full ASan, GS, GRPC,
  GPe, Miri on the session-less parts (queue mediator, lpd ownership), new tests::rw19c_regress (12 goldens, 22
  mutations) · RW-31f (S4c for S4; landed for S5), A91 (R3 for S4), RW-19b · n · opus · M
- Done when: S0-S6 on `port` (or S0-S3 with S4-S5 as wave 2, Q2), production unsafe down by 8 to 10 with each stage's
  measured delta in its note, every golden passing at every stage, the D-685 booking per stage in the record, DEV
  rows written, and RW-19 items 1, 3 (data part) and 12 marked done here or closed as recorded per the OWNER's Q1
  ruling.

## 6. Open questions for the OWNER
- Q1 (closes): close as recorded, sound with the sec. 1.3 trace, the stored session pointers that serve
  loop-dispatched callbacks (port forwarding, ip cache, announcer UDP, DHT and LPD session side, alt speeds, the
  announcer's `session`)? A per-call context there needs the driver to own the session; `SessionLoops` does not.
  Recommendation: yes (the D-19045 R5 form); they are upstream's `tr_session& session_`.
- Q2 (waves): S0-S3 in B101 now (no RW-31f or A91 line), S4-S5 as RW-19c wave 2 after RW-31f lands (S4 also after
  A91)? Recommendation: yes; it keeps B101 off C100's file and off A91's lines.
- Q3 (S4 cost): S4 changes about 10 test call lines (create takes the owned mediator; rw09 tests pass an `Arc` clone)
  and one utils line for -2 production. Take it, or keep the borrowed `MediatorRef` and record it? Recommendation: take
  it; it removes the last lifetime-erased mediator borrow and states the curl-thread contract once.
- Q4 (booking): S3's second raw deref of `this` disappears (the call on `&tr_web` is safe). Book -1 as a removal, or 0
  as a merge under D-685? Recommendation: -1; no unsafe operation remains at that point.
- Q5 (finding F1, pre-existing): `tr_dht_impl::periodic(&mut self)` (tr_dht.rs:986-996) passes `self.self_` to
  libdht, whose synchronous callback reads `(*self__).mediator_` (1050, 1060) while that `&mut self` is protected:
  UB under Stacked Borrows (protector), reachable on every DHT reply carrying values. Home: a new BUG unit on track C
  after RW-31f (tr_dht.rs 1400-1475 is C100's); fix sketch: the callback closure points at a separate context
  allocation holding the mediator pointer (callback touches no `tr_dht_impl` memory; 0..+1 unsafe), regression test
  with dht_test.rs's mock API calling the callback inside `periodic` under Miri. Recommendation: new unit, not RW-19c.
- Q6 (`tr_tier.session`): keep the port-only field (stands in for upstream's `tier->tor`, RW-20 B65) and record it, or
  pass the session per call from the announcer (about 11 reader lines, 0 unsafe gain)? Recommendation: keep.
- Q7 (DHT holder): keep tr_dht's raw mediator (its const members `swarm_status` 728-751 and `save_state` 1077-1101
  reach the `&mut` libdht API through it; a `Box` would need `&mut` from `&self`)? Recommendation: keep, record the
  reason in DEV tr_dht.028.
- Q8 (`set_global_address` const-ness): upstream's member is non-const (session.h:1118); the Rust form takes `&self`
  (the cache locks inside). Accept as a DEV row? Recommendation: yes.
