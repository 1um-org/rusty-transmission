# A06 announcer — area review

Modules: announcer, announcer_common, announcer_http, announcer_udp, announce_list, and the tests announce_list_test, announcer_test, announcer_udp_test. All paths are under `crates/libtransmission/src/` unless stated otherwise. Line numbers are those of branch `port` at 5bf4c8f.

## Summary

- **Confirmed bugs: 12** (critical 0, high 1, medium 1, low 10). Five of the low items are soundness holes: B7, B8, B9, B10 and B12.
  - The high item is B1, an upstream bug. After any tracker-list edit (RPC `trackerAdd`/`trackerReplace`/`trackerRemove`/`trackerList`) or a change to the default trackers, the torrent stops receiving tracker events: peers, errors, warnings and counts.
  - The medium item is B2. A tracker can send an unbounded `interval`/`min interval`/`min_request_interval`, and the timestamp arithmetic then overflows. Debug builds panic. Release builds wrap to negative times, so the client announces and scrapes on every 500 ms upkeep.
- **Already filed elsewhere, cited and not repeated** (all in `review/ledger-bugs.md`):
  - UB-announcer-200 (`announcer.rs:2724-2725`, `errmsg.expect`). The haiku item at `announcer.rs:2725` is a duplicate of it.
  - UB-announcer_udp-001 (`announcer_udp.rs:817-830`, `fail_all` fails both address families).
  - MIRI-M-02 (`announcer_udp.rs:1704`, the mediator `&mut` retag).
  - UB-announce_list-001 is already fixed (the AtomicU32). I agree with A16 that UB-announce_list-002/-003 are not bugs.
- **Rejected haiku claims: 35** (see the last section).
- **`unsafe` in the area today:**

  | Where | Blocks | `unsafe fn` |
  |---|---|---|
  | Production total | 298 | 25 |
  | announcer.rs | 175 | 14 |
  | announcer_udp.rs | 107 | 11 |
  | announcer_http.rs | 11 | 0 |
  | announce_list.rs | 5 | 0 |
  | announcer_common.rs | 0 | 0 |
  | Tests total | 60 | 0 |
  | announce_list_test | 26 | 0 |
  | announcer_udp_test | 34 | 0 |
  | announcer_test | 0 | 0 |

  Estimated removable: about 315 of the 323 production sites, and about 43 of the 60 in tests. Production keeps only the OS sockaddr reads at `announcer_udp.rs:1531` and `:1881`; the first can move to the `tr_udp` boundary (A11). The DNS FFI goes once the lookup uses `std::net::ToSocketAddrs`. The tests keep the `sockaddr_storage` zeroing, `memcpy`, `event_base_new` and `from_sockaddr` sites, about 17 in all.
- **Rewrite candidates: 2.** The announcer core in announcer.rs (raw back-pointers tier → torrent → announcer, raw receivers) and the UDP tracker state machine in announcer_udp.rs. announcer_http, announce_list and announcer_common need patches, not rewrites.

## Confirmed bugs

| id | sev | where | what | fix sketch | regression test | upstream-inherited |
|---|---|---|---|---|---|---|
| ANNOUNCER-B1 | high | `announcer.rs:3667-3670` (`resetTorrent` builds a new `tr_torrent_announcer`), `:1508` (`tr_torrent_announcer::new` sets `callback: None`), `:3768` (drops `older` together with its callback); the only place the callback is set is `addTorrent` `:1829`, called once from `torrent.rs:4855`; upstream `announcer.cc:1785`, `:742-748` | `resetTorrent` replaces the torrent's announcer but does not move `older.callback` into `newer`. Afterwards every `publish*` helper (`:1680`, `:1749`, `:1787`) sees `callback.is_none()`, so the torrent gets no tracker events again until it is re-added or the session restarts. It loses tracker peers (`tr_peerMgrAddPex`), tracker errors and warnings, error-clear, and the upload-only swarm signal. Two paths reach `resetTorrent`. Every tracker edit goes through `on_announce_list_changed` (`torrent.rs:6775`). A default-trackers change reaches it for every public torrent (`session.rs:7086`). | In `resetTorrent`, when `older` is non-null, set `newer.callback = older.callback.take()` before `older` is dropped. Record this as a deliberate deviation from upstream (UPSTREAM_BUGS entry plus a DEV row). | Session fixture: add a torrent, call `tr_torrentSetTrackerList` with a new list, then assert `(*tor.torrent_announcer).callback.is_some()`. End to end: a swarm test edits the tracker list and expects tracker peers in the next announce (`tools/swarm` tracker-smoke variant). | y |
| ANNOUNCER-B2 | medium | Values are stored unchecked from the tracker at `announcer.rs:2299`, `:2307` (`interval`/`min interval`) and `:2930` (`min_request_interval`). They are then used in `:2320` (`now + announceMinIntervalSec`), `:2551` (`now + i`), `:2113` (`tr_time() + interval`), `:1446-1448` (`getNextScrapeTime` with the `ret += 1` loop) and `:2515` (`lastScrapeTime + scrapeIntervalSec`). Parsers: `announcer_http.rs:707-716` and `:1260-1262` take any i64. The UDP path is bounded (u32, `announcer_udp.rs:557`). | A tracker that sends `interval: 9223372036854775807` (or a negative value) makes the i64 additions overflow. Debug and test builds panic. Release builds (no `overflow-checks`) wrap to a negative `announceAt`/`scrapeAt`/`manualAnnounceAllowedAt`. Then `needsToAnnounce`/`needsToScrape` are true on every 500 ms upkeep, so the client floods the tracker and spins. A negative interval gives the same result without any overflow. In C++ this is signed-overflow UB. | Clamp the interval fields when they are stored in `onAnnounceDone`/`onScrapeDone`, to a sane range such as `0..=i32::MAX`, or a smaller cap recorded as a DEV row. Use `saturating_add` in the five time sums. Record this as a deliberate deviation. | A unit test feeds `tr_announcerParseHttpAnnounceResponse` a body with `interval` = i64::MAX and `min interval` = -5, then runs `onAnnounceDone` on a test tier. It must not panic, and `announceAt` must be greater than now. The existing announcer_test cases stay green. | y |
| ANNOUNCER-B3 | low | `announcer.rs:1855-1866` (`tr_announcerNextManualAnnounce`), upstream `announcer.cc:763` | `ret` starts at `!0i64`, which is -1, not the maximum, so `min(ret, manualAnnounceAllowedAt)` always returns -1. RPC `manualAnnounceTime` (`rpcimpl.rs:1525`) is therefore always -1. The intent is the earliest allowed time over the running tiers. | `tiers.iter().filter(|t| t.isRunning).map(|t| t.manualAnnounceAllowedAt).min().unwrap_or(-1)`. Add a DEV row, and an rpc-diff allowlist entry for `manualAnnounceTime`. | Start a torrent with one running tier whose `manualAnnounceAllowedAt` is T, and assert the function returns T. With no running tier it returns -1. | y |
| ANNOUNCER-B4 | low | `announcer.rs:3712-3726` (`resetTorrent` inner loop) | Tier-level state (`announce_events`, `announce_event_priority`, `current_tracker_index_`) is overwritten for every matched tracker, so the last old tier wins. When a new tier merges trackers from two old tiers, a pending COMPLETED or STOPPED event queued only on the earlier tier is dropped, and the tracker never receives it. | Copy the tier state from the old tier that owns the matched tracker which becomes the new current tracker. Merge the `announce_events` of the other matched old tiers through `tier_announce_event_push`, which already dedups and orders. Hoist the `old_current` lookup out of the per-tracker loop. | Two old tiers A (with COMPLETED queued) and B. Edit the trackers so that one tier holds the trackers of both A and B. Assert that COMPLETED is still queued. | y |
| ANNOUNCER-B5 | low | `announcer.rs:3446-3452` (`seederCount`, `leecherCount`, `downloadCount`, `downloader_count` as `as i32`) | The tracker-supplied counts are i64 (HTTP benc int64, UDP u32), but the view narrows them with a wrapping `as i32`. Values above i32::MAX turn negative, and clients read negative as "unknown". C++ narrows implicitly in the same way. | Saturate: `i32::try_from(v).unwrap_or(i32::MAX)` in one helper (this also removes the four duplicated lines). | A unit test: `set_seeder_count(Some(3_000_000_000))`, then `trackerView(..).seederCount == i32::MAX`. | y |
| ANNOUNCER-B6 | low | `announcer_http.rs:744` (`port_.set_host(value as u16)`) | A dictionary-model peer `port` outside 0..=65535 wraps, so 65536 becomes 0 and -1 becomes 65535. The client then dials a wrong port or stores an invalid peer. | Use `u16::try_from(value)`. On failure, leave the port unset so the entry is dropped as invalid. | An announcer_test case with a dictionary peer list holding port 70000: no pex entry with port 4464 (70000 mod 65536) is produced. | y |
| ANNOUNCER-B7 | low (soundness) | `announcer.rs:2389` (`tracker = tier.currentTracker()` from the `&mut tier` reborrow), `:2448`, `:2468`, `:2479`, `:2487` (`tier = &mut *tier_raw` re-derivations), `:2497` (`(*tracker).scrape_info` read) | `tracker` is derived from a `&mut tr_tier` reborrow. Every later `tier = &mut *tier_raw`, and the `currentTracker()` call inside `publishMessage`, creates a fresh unique reborrow of the tier, which invalidates the tag that `tracker` carries under Stacked Borrows. The read at `:2497` then uses an invalidated pointer. This is not a dangling pointer: `trackers` is not resized. The haiku claim "dangling" is wrong, but the access is still UB. | Read `let tracker_has_scrape_info = !(*tracker).scrape_info.is_null()` right after `:2389`, before any publish call, and use that bool at `:2497`. The core rewrite removes the pattern altogether. | A Miri unit test of `onAnnounceDone` with a mock torrent callback and a response that has warning, pex and counts. | n |
| ANNOUNCER-B8 | low (soundness) | Safe functions that dereference caller-supplied raw pointers or erase lifetimes:<br>- `announcer.rs:567-576` (`tr_announcer_impl::new`: transmute of the `announcer_udp` borrow to `'static`, and a deref of `session_in`)<br>- `:1076-1129` (`tr_tier::new`), `:1506-1519` (`tr_torrent_announcer::new`)<br>- `:2558-2605` (`startTorrent`, `stopTorrent`, `tr_announcerManualAnnounce`, `tr_announcerTorrentCompleted`, `tr_announcerChangeMyPort`)<br>- `:2610-2623` (`tr_announcerAddBytes`), `:1840-1866`, `:3595-3657` (`tr_announcerCanManualAnnounce`, `tr_announcerNextManualAnnounce`, `tr_announcerTrackerCount`, `tr_announcerTracker`)<br>- `:2635-2670` (`removeTorrent`), `:3664-3769` (`resetTorrent`), `:3270` (`scrapeAndAnnounceMore`), `:3135` (`compareAnnounceTiers`)<br>- `announcer_udp.rs:697-715` (`tau_tracker::new` keeps `*const [u8]` views and `mediator_` without a lifetime), `:1804-1808` (`create`: transmute of the mediator lifetime, DEV announcer_udp.501)<br>- `announcer_http.rs:1373-1395` (private funnels `announce_data_mut`, `scrape_data_mut`, `session_ref`: safe fns that turn a raw pointer into `&mut`/`&` with an unbounded lifetime)<br>- `announce_list.rs:338-352` (`set` reads `n` entries through raw pointers) | Safe code can trigger UB by passing a dangling or null `*mut tr_torrent`/`*mut tr_session`, by dropping the UDP announcer or mediator first, or by calling `set` with a wrong `n`. Today only internal callers exist and they respect the contract, but nothing in the type system enforces it. This is the same class as SESSION-B2, SESSION-B11 and DISKIO-B13. | Step 1: mark these `unsafe fn` with a `# Safety` section, and make the http funnels `unsafe fn` too, so their callers state the contract. Step 2: the API shapes in Rewrite candidates: `&mut tr_torrent`/`&tr_torrent` at the boundary, the announcer owning the per-torrent state, the UDP announcer generic over `'a` or owning its mediator, and `set` taking `&[(&[u8], tr_tracker_tier_t)]` (or deleted in the final dead-code unit, see TEST-ONLY). | A `compile_fail` doctest: a dangling `*mut tr_torrent` cannot reach `tr_announcerAddBytes` from safe code. The existing suites (announcer_test, announcer_udp_test, announce_list_test, swarm and rpc-diff) stay green. | n |
| ANNOUNCER-B9 | low (soundness) | `announcer.rs:569-597` (`this_ptr` from `Box::into_raw` is captured by the upkeep timer closure, then the allocation is returned as `Box::from_raw(this_ptr)` and moved into `session.announcer_`) | The timer callback later calls `Self::upkeep(this_ptr)` with a pointer derived before the `Box` was rebuilt. Stacked Borrows retags a `Box` as unique each time it is passed or moved, so every later use of `this_ptr` is through an invalidated tag. A `&mut` to the announcer taken through `session.announcer_` (for example `resetTorrent`) while upkeep runs would be a second, overlapping unique path. Miri cannot reach this: the session tests stop at FFI (see SESSION-B5). | Do not keep an alias to a `Box`. Store the announcer behind a raw `NonNull` owned by the session handle and dropped explicitly, or (with the rewrite) have the timer post an "upkeep" tick that the session dispatches through its own `&mut` to the announcer. | A Miri test that builds `tr_announcer_impl` with a mock timer maker and fires the callback twice. | n |
| ANNOUNCER-B10 | low (soundness) | `announcer_udp.rs:908-918` (`shim::AssertSend(this)`; the DNS thread runs `(*(*p).mediator_).dns_lookup(..)`), `announcer.rs:284-290` (`tr_announcer_udp__Mediator` has no `Sync` bound, and `sendto` takes `&mut self`) | The lookup thread forms `&*mediator_` while the session thread can form `&mut *mediator_` in `tau_tracker::sendto` (`:741-750`) at the same moment. A shared and a unique reference to the same object on two threads is UB, and the trait does not require `Sync`. Today it is harmless only because the production mediator's `dns_lookup` is the default free function and touches no mediator state. The test mock overrides it (`tests/announcer_udp_test.rs:209-246`). | Give the lookup closure owned inputs only (`host_lookup.to_vec()`, port, `authority.to_vec()`) plus a resolver that is `Send + Sync` by type: `Arc<dyn Fn(..) -> Option<tr_socket_address> + Send + Sync>`, obtained from the mediator once at `create`. Drop `AssertSend`. | A `compile_fail` doctest that a non-`Sync` resolver is rejected. announcer_udp_test (19 tests) stays green under TSan. | n |
| ANNOUNCER-B11 | low (test) | `tests/announcer_udp_test.rs:526-538` (`sendError` copies `response_size` bytes into `[u8; 256]` through `to_buf`) | `to_buf` takes a raw target and does not check its size (the root cause is DISKIO-B13). An `errmsg` longer than 248 bytes overflows the stack array. Current callers pass short literals, so the bug is latent. The C++ test has the same layout. | Pass `buf.to_string_view()` straight to `handle_message`, as the dual-stack tests already do (`:1802`, `:1992`), and drop `arr`. | `sendError` with a 1 KiB `errmsg` runs clean under ASan/Miri. | y |
| ANNOUNCER-B12 | low (test, soundness) | `tests/announcer_udp_test.rs:756-763` (the timer callback dereferences `*mut Option<Box<dyn tr_announcer_udp>>`), `:818-821` (and the same preamble at `:912-914`, `:943-945`, `:1069-1071`, `:1151-1153`: the test keeps `announcer = announcer_opt.as_deref_mut()` live while the event loop fires that timer) | The upkeep timer reaches the announcer through a raw pointer while the test body holds a live `&mut dyn tr_announcer_udp` to the same object, which is aliasing UB under SB/TB. This is a sibling of MIRI-M-02, which covers the mediator retag. Both must be fixed for `announcer_udp_test` to be Miri-clean. | Keep the announcer in `Rc<RefCell<Option<Box<dyn tr_announcer_udp>>>>` shared by the timer and the test body, borrowing it only for each call. Fix it together with MIRI-M-02. | `scripts/miri.sh announcer_udp_test` is clean under SB and TB (the same gate as MIRI-M-02). | n |

## Unsafe removal

Every replacement below uses std (choice 1). No crate is needed, and no C dependency is added or removed.

1. **announcer.rs: raw receivers and back-pointers (about 150 blocks, 14 `unsafe fn`).**
   - Where: `:605-840` (`flushCloseMessages`, `scrape`, `announce`, `upkeep`), `:1288-1339`, `:1514-1862`, `:2229-2512` (`onAnnounceDone`), `:2817-2971` (`onScrapeDone`), `:2995-3129` (`multiscrape`), `:3209-3391`, the `publish_helpers` (`:1675-1806`) and `resetTorrent` (`:3674-3768`).
   - Enabling refactor: the core rewrite below. The announcer owns the per-torrent state, tiers carry no `tor` pointer, trackers are reached by index, and torrent events are collected while `&mut` is held and dispatched after the borrow ends.
   - Choice: (1) std `HashMap`/`Vec`/indices. The only unsafe this pattern needs is a raw back-pointer, and an owner-indexed design needs none.
   - Depends on: A03 torrent (the `torrent_announcer` field and the `tr_torrent` callback), A04 session (`announcer_`, the timer maker, the `fetch` signature).
2. **announcer.rs: ownership by hand (about 10 blocks).**
   - Where: `:1829` (`Box::into_raw` in `addTorrent`), `:2651-2669` (`Box::from_raw` in `removeTorrent`), `:3674-3768`.
   - Enabling refactor: `tr_torrent.torrent_announcer: Option<Box<tr_torrent_announcer>>` with `take()`/`mem::replace`, or the announcer keyed by torrent id.
   - Choice: (1) std `Box`/`Option`.
   - Depends on: A03.
3. **announcer.rs: raw pointers to scrape_info and the current tracker (about 25 blocks).**
   - Where: `:1150-1210`, `:2710-2794`, `:3436`.
   - Enabling refactor: `tr_tracker.scrape_info` becomes the scrape URL key (`Option<tr_interned_string>`) into `scrape_info_`. `currentTracker` returns `Option<&tr_tracker>`/`Option<&mut tr_tracker>`.
   - Choice: (1) std.
4. **announcer.rs: `trackerView` C buffers (4 blocks).**
   - Where: `:3427`, `:3431`, `:3486`, `:3542`.
   - Enabling refactor: one safe helper that copies the truncated bytes into `[c_char; N]` and writes the NUL by index (`copy_from_slice`). The C-layout `tr_tracker_view` itself stays.
   - Choice: (1) std slices.
5. **announcer.rs: timer and closure captures (about 12 blocks).**
   - Where: `:583-597`, `:3115-3123`, `:3254-3263`.
   - Enabling refactor: the timer posts a tick that the session dispatches. The transport callbacks capture `(info_hash, tier_id)` and the session reaches the announcer through `session.announcer_` (no raw announcer pointer). This also fixes B9.
   - Choice: (1) std closures.
   - Depends on: A11 (timer).
6. **announcer_udp.rs: raw receivers and list walks (about 95 blocks, 11 `unsafe fn`).**
   - Where: `:775-995`, `:1036-1242`, `:1409-1485`, `:1497-1637`, `:1778-1790`.
   - Enabling refactor: `&mut self` methods. Requests live in `Vec`/`VecDeque`. Walks either drain with `mem::take` and push the survivors back, or use `retain_mut`. Callbacks are collected as `(callback, response)` and run after the mutation. This keeps the DEV announcer_udp.050 semantics: requests that callbacks append are processed on the next pass, which is equivalent because no callback removes requests (see Rejected).
   - Choice: (1) std `VecDeque::retain_mut`.
7. **announcer_udp.rs: `shim::SharedPtr<tau_announce_data>` (3 blocks).**
   - Where: `:511`, `:537`, `:589`.
   - Choice: (1) `Rc<RefCell<tau_announce_data>>`. There is a single thread and shared ownership by two requests.
8. **announcer_udp.rs: mediator, authority, host and host_lookup raw views (about 10 blocks).**
   - Where: `:719-729`, `:768`, `:916`, `:1291`, `:1687`, `:1704-1712`, `:1807`.
   - Enabling refactor: store `tr_interned_string` (the `'static` interned bytes) or owned `Box<[u8]>`. The announcer owns `Box<dyn Mediator>` or is generic over `'a`.
   - Choice: (1) std.
   - Depends on: A04 (the session's mediator object) and the MIRI-M-02 fix.
9. **announcer_udp.rs: DNS lookup (4 blocks).**
   - Where: `:1814-1872` (`getaddrinfo`, `gai_strerror`, `freeaddrinfo`, zeroed `addrinfo`).
   - Choice: (1) `std::net::ToSocketAddrs` on `(host, port)`, keeping the first address whose family matches `ip_protocol` and rejecting v4-mapped addresses as today. std calls getaddrinfo with `AF_UNSPEC` itself, so filtering afterwards gives the same first address of that family. Only the log text of a failure changes (an `io::Error` instead of `gai_strerror`). Wire behaviour is identical.
10. **announcer_http.rs (11 blocks).**
    - Where: `:351`, `:1037`, `:1373-1395` (user data through `Box::into_raw` and `c_void`, and the funnels).
    - Enabling refactor: `tr_web__FetchOptions` takes a boxed `FnOnce(&FetchResponse)` that owns its state (`Rc<RefCell<http_announce_data>>` for the two-family announce). Then `announce_data_mut`, `scrape_data_mut` and `session_ref` go.
    - Choice: (1) std.
    - Depends on: A10 (web `FetchOptions` and `done_func_user_data`) and A04 (`fetch(&self)`).
    - Also: `:1401` (`tr_webGetResponseStr` returning `&'static [u8]`, A10) and `:1407-1419` (append into `tr_strbuf` with a safe percent-encoder; A10 web_utils).
11. **announce_list.rs (5 blocks).**
    - Where: `:347` (`set`), `:644-697` (`tr_url_parsed_t` raw views).
    - Enabling refactor: `set` takes a slice (or is deleted at the end, see TEST-ONLY). `tr_url_parsed_t` stores offsets or `&'static [u8]` into the interned URL.
    - Choice: (1) std.
    - Depends on: A10 (web_utils `tr_url_parsed_t`).
12. **Tests (about 43 of 60).**
    - announce_list_test: `:73-151` and `:277-436` are the `tr_url_parsed_t` views and `cstr_to_sv` on `set` arrays; they go with item 11. `:718-726`, `:750` and `:781` (`std::fs::remove_file`) are trivial.
    - announcer_udp_test: `:142` (`sendto(&[u8])`), `:501` (return the length), `:761` (B12), `:1406-1792` (a safe byte accessor on `tr_address`), and `:1730-2342` (`from.ss_family` instead of `(*from_ptr)`).
    - What stays is FFI: the `sockaddr_storage` zeroing, `memcpy`, `event_base_new` and `from_sockaddr`.

## Rewrite candidates

1. **Announcer core, announcer.rs (`tr_announcer_impl`, `tr_torrent_announcer`, `tr_tier`, `tr_tracker`).**
   - Why rewrite instead of patching: almost every unsafe site and both soundness bugs (B7, B9) come from one design, a raw graph tier → torrent → torrent_announcer → callback with re-entrant raw receivers. The "re-derive `tier` after each call" discipline is easy to get wrong (B7 is an instance), and B1 also comes from the hand-managed ownership.
   - Target design:
     - The announcer owns `HashMap<tr_torrent_id_t, TorrentAnnouncer>`, which holds the tiers and the callback. `tr_torrent` keeps only its id.
     - `Tier` holds `Vec<Tracker>` and `current: Option<usize>`. A `Tracker` refers to its scrape info by URL key.
     - `onAnnounceDone`/`onScrapeDone(&mut self, ..)` mutate state and return `Vec<(tr_torrent_id_t, tr_tracker_event)>`. The caller dispatches these to the torrent after the borrow ends, in the same order and on the same call stack as today.
     - Transport callbacks capture `(info_hash, tier_id)` and reach the announcer through the session.
     - Typed enums replace the `u8` newtypes (`tr_announce_event`, `TR_ANN_*`, `tr_tracker_event__Type`). `Ord` is derived or uses `Ordering` chains.
   - Risk: medium. Event ordering on re-entry, the stop-message flush at shutdown, and the timing of `resetTorrent`.
   - What keeps behaviour identical: announcer_test, `tools/swarm` (tracker-smoke, tracker-smoke-utp, u8-*), rpc-diff (`trackerStats`, `manualAnnounceTime` after B3), difftest-peer, and a new Miri unit suite over the state machine with mock transports.
2. **UDP tracker, announcer_udp.rs (`tau_tracker`, `tr_announcer_udp_impl`).**
   - Why rewrite: raw receivers on every method, index cursors over `LinkedList` with `nth` (O(n²)), erase by node address, `SharedPtr`, borrowed strings and mediator stored without lifetimes, and a cross-thread `AssertSend`. These cause B8 and B10 and repeat four near-identical list walks.
   - Target design:
     - `tau_tracker` with `&mut self` methods and requests in `VecDeque<T>`.
     - One generic `fn process<T: Request>(&mut VecDeque<T>, f) -> Vec<Completion>` replaces the four walks. Completions (callback plus response) run after the mutation.
     - `Rc<RefCell<AnnounceData>>` holds the per-announce state shared by the two families.
     - A DNS future with owned inputs and a `Send + Sync` resolver.
     - The `tau_action_t` enum with `TryFrom<u32>`.
   - Risk: medium. The order of fail callbacks against appends, and the dual-stack retry (UB-announcer_udp-001 lands at the same time).
   - What keeps behaviour identical: announcer_udp_test (19 tests, made Miri-clean), the UDP swarm runs (`swarm-tracker-smoke-utp`, `ut_udp.sh slow-announce`), and a wire-capture differential against the C++ reference.

## Rustification

- `announcer.rs:76-94`, `:207-211`, `:234-243`, `announcer_udp.rs:144-154`, `:617-627`: replace the integer newtypes plus consts with `#[repr(u8)] enum`. `tau_action_t` gets a `TryFrom<u32>`.
- `announcer.rs:456-519`: `StopsCompare` returns `i32` and drives a global `Ord`/`PartialEq` on `tr_announce_request`. Use a private newtype key (`StopKey`) for `stops_` instead, so that `==` on requests is not redefined crate-wide (see Rejected `:506`).
- `announcer.rs:1138-1160`, `:1211`, `:1538`, `:1560`, `:659`: replace null-sentinel raw returns with `Option<&T>`/`Option<&mut T>`. `findTracker` (`:1598`) returns `Option<(&tr_tier, &tr_tracker)>`.
- `announcer.rs:1857`: the `-1` sentinel becomes `Option<i64>` at the API, mapped to -1 only at the RPC boundary (with B3).
- `announcer.rs:126`: `tr_tracker_event.text: *const [u8]` becomes `&'a [u8]`.
- `announcer.rs:1098`, `:1461`: the global `tr_tier__next_key` becomes a counter owned by the announcer. `announce_list.rs:586` keeps its global atomic, because ids must be unique across lists.
- `announcer.rs:2828-3126`, `announcer_udp.rs:179-276`, `:1088`, `:1427`: replace `while i < n { ..; i = i.wrapping_add(1) }` and labelled blocks with `for`/`continue`/iterators.
- `announcer.rs:3316-3338`: one `sort_unstable_by(|a, b| cmp(a, b))` with `Ordering` from a single comparator call. Not `select_nth_unstable_by` alone, which leaves the announce order unsorted (haiku suggestion corrected).
- `announcer.rs:3143-3201`: `compareAnnounceTiers` as an `Ordering` chain with `then_with`.
- `announcer_http.rs:793-827`, `announcer_udp.rs:569-576`: `tr_pex::from_compact_*` takes `&[u8]` (A05).
- `announcer.rs:285`, `:320`, `announcer_udp.rs:741`: `Mediator::sendto(&[u8], &SocketAddr)` and `handle_message(&[u8], SocketAddr)`; convert to C types only at the `tr_udp` boundary (A11).
- `announce_list.rs:60-98`, `:187-197`: derive or implement `Ord`/`PartialEq` instead of `compare`/`operator_lt`/`operator_eq`/`operator_ne`.
- `announce_list.rs:596-613`, `:365-417`: `find` returns `Option<usize>` and takes `&self`.
- `announce_list.rs:852`: `line.strip_suffix(b"\r")`.
- `announce_list.rs:889`: `*self = scratch`, without the clone.
- `announcer_common.rs:266-291`: `compare_failed` returns `Ordering`.
- `announcer_common.rs:352`: `const MULTISCRAPE_MAX: usize`.
- `announcer_udp.rs:1819-1856`: the DNS lookup returns `Result`. With std this is natural (Unsafe removal item 9).
- Tests: `tests/announce_list_test.rs:255-436` use `&[&str]` instead of `[*const c_char; N]`, and `tests/announcer_udp_test.rs:490-505` returns the sockaddr instead of out-params. `.unwrap()` replaces `unwrap_or_default()` on literal addresses (`:1284-2038`), so a typo fails loudly.

## Simplification (DRY/YAGNI/KISS, complexity)

**Dead code and YAGNI**
- `announcer.rs:494-499` (`StopsCompare::operator_call`): no caller anywhere, including tests. Delete it.
- `announcer.rs:1464`: `#[derive(Clone)]` on `tr_tier` is unused, and cloning a tier would duplicate `id` and `tor`. Remove it.
- `announcer.rs:847`, `announcer_udp.rs:1807-1808`: `create` returns an `Option` that is always `Some`. Return the `Box` directly.
- `announcer.rs:782-784`: `stops_.clear()` after `mem::take` is redundant, because no path re-inserts into `stops_` during `announce`.
- `announcer.rs:2704`, `:2901-2921`: the unused `session` parameter of `on_scrape_error`.
- `announcer.rs:2171-2176`: `getTier` takes `Option<&mut ..>`, and its only caller passes `Some`.
- `announcer.rs:1963`: `TR_ASSERT!(true)`.
- `announcer_http.rs:214`, `:286`, `:991`: `primary_ip` is unused.
- `announcer_http.rs:827`: an unused `out`.
- `announcer_http.rs:652`, `:853`: the dead field `row_`.
- `announcer_http.rs:1175-1177`: an empty `else if` arm.
- `announcer_http.rs:569-577`: a double `useAnnounceIP()` check.
- `tests/announcer_udp_test.rs:276-279`: `MockMediator__Sent::new` is unused test code. It is not a TEST-ONLY production item.
- `#[repr(C)]` on Rust-only types (`announcer.rs:122`, `:550`, `:809`, `:1059`, `:1463`; `announcer_http.rs:197`, `:847`, `:978`, `:1308`; `announcer_udp.rs:326`, `:434`, `:685`, `:1346`; `announce_list.rs:103`, `:276`): no FFI uses these layouts (only `tr_tracker_view` is C-facing). Remove it.

**Duplication (DRY)**
- `announcer.rs:935-1030`: the four `set_*_count` copies become one helper. `:1138`/`:1157`: `currentTracker`/`__2` become one accessor.
- `announcer.rs:1680-1806`: one `publish(tier, event)` helper for the three publish bodies.
- `announcer.rs:2402-2420`: `scrape_fields += 1`.
- `announcer.rs:3049-3090`: the duplicated request-append block in `multiscrape`.
- `announcer.rs:3117-3123`, `:3257-3263`: one "if the announcer is alive, dispatch" helper.
- `announcer.rs:3476-3486`, `:3530-3542`: one result-block helper. `:3446-3452` uses the B5 helper.
- `announcer.rs:406-428`: one tier log macro with a level argument.
- `announcer.rs:1100-1102`, `:1234-1239`: the tier defaults are set once.
- `announcer.rs:1449`: `(ret + 9) / 10 * 10`, which is valid once B2 guarantees `ret >= 0`.
- `announcer_udp.rs`:
  - `:1038-1242`, `:1563-1637`: the four list walks become one helper (rewrite).
  - `:233-255`, `:525-551`: shared `fail`/`on_response` scaffolding.
  - `:284-285`, `:594-595`: the error-message expression.
  - `:190-193`, `:472-475`: the payload header.
  - `:371-786`: a `TR_ASSERT!(x)` immediately followed by `if !x { return }`.
  - `:866`, `:874`: a redundant `= None`.
- `announcer_http.rs`:
  - `:533-538`, `:594-606`, `:1104-1109`: three `FetchOptions` literals become one constructor. Implementing `Clone` for the data part of `FetchOptions` removes the field-by-field copy, which would silently drop new fields (A10).
  - `:856-878`: implement `benc::Handler` directly instead of forwarding.
- `announce_list.rs`:
  - `:357-397`: `remove`/`remove__2` share `remove_at`.
  - `:405-444`: the URL validation prelude.
  - `:634-697`: the `is_sibling`/`is_same` prelude. Comparing against `tracker.announce_parsed` instead of re-parsing (A16 suggestion) removes the `unwrap`s.
- `announcer_common.rs:176-195`, `:315-334`, `:435-445`: `#[derive(Default)]` instead of the hand-written `new()` plus `Default`.
- One `impl` block per type everywhere: `announcer.rs:866-1252`, `announcer_http.rs:662-764`, `announcer_udp.rs` and `tests/announcer_udp_test.rs` (19 impl blocks).
- Tests: shared helpers for the repeated fixtures (`announcer_test.rs:63-443`, `announcer_udp_test.rs:819-2342`, `announce_list_test.rs:817-1229`) and module-level constants. No assertion is removed or weakened.

**Complexity hot spots**
- These shrink with the rewrites: `onAnnounceDone` (`announcer.rs:2229`, about 20 branches), `multiscrape` (`:2980`, about 12), `trackerView` (`:3406`, about 13), `onScrapeDone` (`:2817`, about 10), `resetTorrent` (`:3664`, depth 5), `handle_message` (`announcer_udp.rs:1499`, about 14), `upkeep` (`:849`, about 11).
- These stay as they are, being within limits once deduplicated: `announcer_http.rs:359` (`announce_url_new`) and the `AnnounceHandler`/`ScrapeHandler` path chains (`:701`, `:764`, `:1160`, `:1223`).

## TEST-ONLY candidates

These are for the FINAL dead-code unit only.

- **`tr_announce_list::set`** (`announce_list.rs:337-354`).
  - Evidence: `grep -rn '\.set(' crates` finds no production caller with the (urls, tiers, n) form. Upstream 4.1.4 also calls it only from `announce-list-test.cc` (`grep -rn 'set(' upstream/libtransmission upstream/utils` finds only the definition in announce-list.cc:25).
  - Tests that exercise only it: `AnnounceListTest.canSet`, `canSetUnsortedWithBackupsInTiers`, `canSetExceptDuplicate`, `canSetExceptInvalid` (`tests/announce_list_test.rs:255-436`).
  - Until removal, the B8 soundness fix applies.
- **`tr_announce_list::remove(&[u8])`**, remove by URL (`announce_list.rs:356-378`).
  - Evidence: production uses only `remove__2(id)` (`rpcimpl.rs:2159`), and upstream rpcimpl.cc:1238 likewise uses only the id overload.
  - Tests: `canRemoveByAnnounce`, `canNotRemoveByInvalidAnnounce` (`tests/announce_list_test.rs:505-548`).
- No other public function in the five modules lacks a production caller. I grepped every `pub fn` name. The false hits on names that start a line, such as `tier_update_announce_priority`, `tr_announcerChangeMyPort` and `tr_announcerManualAnnounce`, all have callers (`torrent.rs:5250`, `:5276`). `tr_announcerParseHttpAnnounceResponse` and `tr_announcerParseHttpScrapeResponse` are used by `announcer_http.rs:247` and `:1029`.

## Rejected haiku claims

- `announce_list.rs.md` `:347`: `set` returns `size()`, so the caller sees how many entries were dropped. This is the API's contract, not a lost error.
- `announce_list.rs.md` `:575`/`:519`: tiers are metainfo list indices or `nextTier()` increments from small values, so reaching u32::MAX would need 2³² tiers.
- `announce_list.rs.md` `:586`: a duplicate id needs 2³² tracker additions in one process while the old id is still in use. The u32 type is the public `tr_tracker_id_t`.
- `announce_list.rs.md` `:655`: not a bug, per A16 (UB-announce_list-002/-003). The stored URL already parsed.
- `announce_list.rs.md` `:817`: the parse-back of a serialization of a just-parsed benc variant cannot fail (the benc round-trip holds by construction). The check is a guard, so there is no reachable silent failure.
- `announcer.rs.part1.md` `:1150`: `trackers` is filled only in `tr_tier::new` and never pushed to afterwards. `resetTorrent` builds new tiers, so the pointer cannot dangle from a push.
- `announcer.rs.part1.md` `:506`: `Eq`/`Ord` exist only to key `stops_`. That matches upstream `std::set<.., StopsCompare>`, which also treats such requests as equivalent, and no other `==` on `tr_announce_request` exists (grep). Kept as a Rustification item.
- `announcer.rs.part2.md` `:1464`: nothing calls `clone()` on a tier (grep). Moved to Simplification.
- `announcer.rs.part2.md` `:1749` and `:1787`: these are `unsafe fn` with that precondition. Every tier's `tor` is set at creation, and `torrent_announcer` is set before any announce can complete.
- `announcer.rs.part2.md` `:2026`: the only caller is `tierAnnounce` (`:3228`), reached only via `needsToAnnounce` (`:1176`), which requires a non-empty queue.
- `announcer.rs.part2.md` `:2099`: a tier is created only from a non-empty group of tracker infos (`:1514-1517`), so `useNextTracker` never returns null here.
- `announcer.rs.part2.md` `:2497`: the claimed dangling via mutated `trackers` is wrong, because callbacks do not touch `trackers`. The real defect is the SB tag invalidation, filed as B7.
- `announcer.rs.part3.md` `:2725`: a duplicate of UB-announcer-200 (ledger).
- `announcer.rs.part3.md` `:2621`: every caller passes the `TR_ANN_*` consts (0..2), and Rust indexing panics instead of reading out of bounds. The enum belongs in Rustification.
- `announcer.rs.part3.md` `:2856`: a reference that stays in scope without being used is not UB. `tier` is not used after `:2961`.
- `announcer.rs.part3.md` `:3312`/`:3344`: no callback can free tiers during `multiscrape`/`tierAnnounce`. The transports complete asynchronously: HTTP via `fetch`, and UDP `upkeep(false)` only sends. The torrent's tracker callback (`torrent.cc:2069-2104`) never calls `removeTorrent` or `resetTorrent`.
- `announcer.rs.part3.md` `:3536`: the peer count is bounded by the response size, so it can never exceed i32.
- `announcer_http.rs.md` `:1049`/`:1084`: `info_hash_count` is at most `multiscrape_max`, which is at most `TrMultiscrapeMax` (`announcer.rs:3034`, `:654`), and indexing is checked anyway.
- `announcer_http.rs.md` `:594`: the field-by-field copy is complete today, so this is fragility, not a bug. Moved to Simplification.
- `announcer_udp.rs.part1.md` `:511`, `:537` and `:589`: `data_` is always a fresh `make_shared` in the only constructor caller (`:1414-1416`). `has_callback` mirrors upstream and is never false for announces.
- `announcer_udp.rs.part2.md` `:1044`/`:1049`, `:1059`/`:1064` and `:1199`/`:1202`: no callback reached from these walks removes list elements. The `onAnnounceDone`/`onScrapeDone` paths only append (`announce` → `upkeep(false)` sends without failing or timing out), and `maybe_send_request` runs no callback.
- `announcer_udp.rs.part2.md` `:1208`: the `LinkedList` nodes are separate heap allocations, so `&mut tau_tracker` does not cover the payload bytes. No aliasing.
- `announcer_udp.rs.part2.md` `:1143`/`:1146`, `:1585`-`:1592` and `:1628`/`:1630`: the address-reuse erase would need a callback that removes and re-adds a node, and none does (see the previous items).
- `announcer_udp.rs.part2.md` `:1514`: matching the response also needs the random 32-bit transaction id, which only the tracker (or an on-path party, who can forge valid actions anyway) knows. The upstream `uint8_t` cast has no exploitable effect. The enum with `TryFrom` belongs in Rustification.
- `tests/announce_list_test.rs.md` `:781`: the file lives in the sandbox directory (`:701`), and the sandbox removes it on drop.
- `tests/announcer_udp_test.rs.part1.md` `:284`: `salen` always comes from the tracker's `to_sockaddr`, so it is at most `size_of::<sockaddr_storage>()`.
- `tests/announcer_udp_test.rs.part1.md` `:893`: faithful to the upstream test. Adding the assertion is a test improvement (allowed, since it strengthens the test), not a bug.
- `tests/announcer_udp_test.rs.part1.md` TEST-ONLY tags (`:136-791`): these are test fixtures, not production functions used only by tests. Dropped.
- `tests/announcer_udp_test.rs.part2.md` `:1730`, …: a panic fails the test, which is the intended outcome for an unexpected family.
- `tests/announcer_udp_test.rs.part2.md` `:1284`, …: the same literal feeds both expected and actual values, so this is not a correctness bug. `.unwrap()` belongs in Rustification.
- `tests/announcer_udp_test.rs.part2.md` `:1393`, …: the value is the constant 3600, so it cannot truncate.
- `announcer.rs.part3.md` RUSTIFY `:3316-3338` (`select_nth_unstable_by`): that alone would change the order of announces. Corrected in Rustification.

## Coverage

Finding files read, all under `docs/audit/files/crates/libtransmission/src/`:
- `announce_list.rs.md`
- `announcer.rs.part1.md`, `announcer.rs.part2.md`, `announcer.rs.part3.md`
- `announcer_common.rs.md`
- `announcer_http.rs.md`
- `announcer_udp.rs.part1.md`, `announcer_udp.rs.part2.md`
- `tests/announce_list_test.rs.md`
- `tests/announcer_test.rs.md`
- `tests/announcer_udp_test.rs.part1.md`, `tests/announcer_udp_test.rs.part2.md`

Ledgers swept by grep:
- `UPSTREAM_BUGS.md`: UB-announce_list-001/-002/-003, UB-announcer-200, UB-announcer_udp-001.
- `DEVIATIONS.md`: announce_list.*, announcer.*, announcer_udp.*, announcer_http.* rows.
- `DECISIONS.md`: D-100..D-103, D-107, D-117..D-119.
- `review/ledger-bugs.md`: cited, not duplicated.
