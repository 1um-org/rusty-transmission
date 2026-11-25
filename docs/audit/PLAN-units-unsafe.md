# PLAN units, category 2: unsafe removal (UNS)

Part of `docs/audit/PLAN.md`. Order: ownership and global-state refactors that unlock the most removals first, then module-local removals, then the C/FFI replacements (table at the end). Every replacement follows the user's rule (std → established, stable crate → port vs. adopt), and the unit records its choice in one line in DECISIONS. The D-608 funnel rule holds: moving raw derefs behind one accessor is "concentrated, not removed" and does not count toward the target.

Every UNS gate includes **GU**: count-unsafe total and per-module do not grow, MISSING 0, and the unit's removed count is stated in its commit message. Not repeated per unit.

Line format: **Risk · Gate · Depends · Parallel (conflicts) · Model · Size**. Counts are reviewer estimates ("~").

---

## Global state and shim funnels (unlock the most)

### UNS-01 Retire `shim::UnsafeGlobal` (shim U1/R2; D-605(1) carry-over; handover §6.3)
- What: rpcimpl `sync_handlers`/`async_handlers`/`MAP_STORAGE` → `LazyLock<BTreeMap<..>>` of `fn`/`Send+Sync` closures; `peer_mgr` `Msec` → `const BANDWIDTH_MSEC`; delete `shim/global.rs` and its `Rc` test.
- Where: `shim/global.rs`; `rpcimpl.rs:3670-3678, 4790, 4821, 4867, 4969, 5018, 5175, 5198`; `peer_mgr.rs:6278-6281`.
- Removes ~5 + ~9. Low · G0, GRPC · BUG-02 (n_known_connectable atomic) · y · sonnet · S
- Status (B50): partial (D-5610, commit ab1d75c6). Done: rpcimpl `MAP_STORAGE`/`sync_handlers`/`async_handlers` are `LazyLock<BTreeMap>`, `session_accessors` returns `&'static`, accessors `Fn`; peer_mgr `Msec` is `const BANDWIDTH_MSEC`. Rest (after A47/C49 land, shim/mod.rs held): delete `shim/global.rs`, its `shim/mod.rs` lines and the `Rc` test.
- Status (A56, D-6240): done. `shim/global.rs` removed with its `Rc` test and `compile_fail` doctest (tests of the removed type), `shim/mod.rs` lines removed; unsafe 4 -> 0 (crate total 3281 -> 3277). Gates: build --all-targets, clippy -D warnings, fmt clean (ci-logs/gate-A56-FIX-uns01.log).

### UNS-02 `RecursiveRawGuard` holds an `Arc` (shim U3)
- What: `session_mutex_: Arc<RecursiveMutex>`; the guard clones the `Arc`; `tr_session::unique_lock(&self) -> RecursiveGuard`. Keep `lock_raw` family unsafe (until RW-31f).
- Where: `shim/conc.rs:296-334`; `session.rs:1984-1990`; `torrent.rs:468`; `peer_mgr.rs:2175, 2260, 2306, 2780, 2848, 2882, 3036, 3720, 4563, 4675, 4707, 5120, 5377`.
- Removes ~4 + ~12 (peer_mgr receivers). Low · G0, GS · BUG-15a · n (session.rs) · sonnet · S
- Status (B54, D-6010): done for the safe receivers. `RecursiveRawGuard` holds `Arc<RecursiveMutex>` and `new` is safe; `tr_session`/`tr_torrent`/`tr_swarm::session_lock(&self)` are safe (named session_lock: the raw `unsafe unique_lock(*const)` stays for callers in files outside B54). 16 receivers converted (session 1, torrent 9, peer_mgr 6). Unsafe 3332 -> 3321 (-11): peer_mgr 253 -> 248, session 466 -> 465, torrent 234 -> 226; test bug15a_regress 13 -> 16 (D-6012). Removed: 16 call-site blocks/unsafe fn; concentrated: one deref in each session_lock. Leftovers: raw unique_lock callers in announcer.rs (UNS-10), peer_io.rs (UNS-09 rest/track A), rpc_server.rs and webseed.rs (later units); raw-receiver sites in session.rs, torrent.rs and peer_mgr.rs move with UNS-07/RW-14; SESSION-B13 lock_raw/unlock_raw callbacks -> RW-17.

### UNS-03 Retire `OutputIt` and raw `format_to_n` (shim U4/U5, R3)
- What: delete `OutputIt`/`BackInserter`/`copy_n`/`copy`/`transform`; 73 call sites use `extend_from_slice`/`collect` or a `&mut [u8]` cursor; `format_to_n(&mut [u8], ..)`; `tr_urlPercentEncode(&mut Vec<u8>, ..)`.
- Where: `shim/iter.rs`; `shim/fmt.rs:8-65`; call sites in `net.rs`, `web_utils.rs:135-188`, `webseed.rs:1173-1180`, `announcer_http.rs:1407-1419`, `rpcimpl.rs`, `peer_mgr.rs:1790-1793, 6148, 6234`, `crates/utils/src/show.rs`, `remote.rs:1791`, `utils.rs:1267`.
- Removes ~13 + most of the ~73 call-site blocks. Low-medium · G0, GP, GL, GRPC · BUG-41 · n (many files) · sonnet · M
- Adds (D-19027): `tr_url_parsed_t<'a>` (the UNS-14 rest) -> UNS-03 (D-19027).
- Status (B86, D-9625): done; S0..S4 (D-9620..D-9625). `format_to_n` over `&mut [E]`, `tr_urlPercentEncode*` safe over `UrlSink`, `tr_url_parsed_t<'a>` borrowed views, shim/iter.rs safe (`OutputIt::put` safe, `SliceCursor` replaces the `*mut T` iterator, Q2 iii), peer_mgr `extend`, tr_dht/dht_test `copy_from_slice`, rpcimpl `parsed_view_in` gone. Unsafe (`scripts/count-unsafe.sh`, shim/ not counted) bec3d33d -> S4 head: 1834 -> 1809 (production 1218 -> 1194, tests 616 -> 615); S4 part 0 counted (A12 inside the outer `tr_peerMgrPeerStats` block that stays, A13/A14 FFI pointer reads stay), shim/iter.rs 21 -> 0. Rests: none owned by UNS-03; the 2 kept FFI reads (tr_dht.rs:1035, tests/dht_test.rs:402) are raw-pointer callbacks of the DHT C library.

### UNS-04 `SharedPtr` funnel → owner-specific types (shim note; peer-wire item 5; U13)
- What: session-thread-only objects (`tr_peer_info`, `tr_peerIo`, `tau_announce_data`, ip_cache, mediators) move from `SharedPtr` (`Arc<UnsafeCell>`) to `Rc<RefCell<T>>`; genuinely shared ones to `Arc<Mutex<T>>`; `make_shared_cyclic` via `Rc/Arc::new_cyclic` replaces `make_shared_esft` and the hand-copied pattern at `ip_cache.rs:507`; delete `SharedPtr` test-only extras in DC.
- Where: 126 `.get()` uses (peer_mgr ×20, peer_io ×14, dyn mediators ×14, ip_cache, announcer_udp `:511, 537, 589`); `shim/ptr.rs:20-372`.
- Removes ~60-90 (incl. call sites). Medium (RefCell borrow panics on re-entry: every borrow scoped to not span a callback; if a site re-enters, it stays raw and is listed) · G0, GS, GPe, GM(peer tests where runnable) · BUG-15b, BUG-03 · n · sonnet · L
- Status (A47, D-5304, D-5307): done bar the raw sites listed here, which move to later units. Round 1 (D-5304): shim/ptr.rs make_shared_cyclic and from_box_cyclic, ip_cache weak_this, peer_io create, tau_announce_data to Rc (DEV announcer_udp.603). Round 2 (D-5307): tr_peer_info to Rc<RefCell> (PeerInfoPtr) in peer_mgr.rs and peer_msgs.rs. Unsafe with UNS-05, G0 ci-logs/ci-A47.log: 3220 -> 3206 (announcer_udp 135 -> 132, ip_cache 25 -> 24, peer_io 59 -> 52, peer_msgs_test 15 -> 12). Raw, moved: SharedPtr<dyn tr_peerMsgs__virtual> -> RW-14/15 peer rewrites; tr_peerIo SharedPtr and its re-entrant flush callback -> UNS-09a (peer_io.rs); session.rs ip_cache_.get() mediators (tr_ip_cache) -> later RW/UNS units of session.rs and ip_cache.rs.

### UNS-05 Session-thread work items: one `SessionPtr`, `run_for_torrent`, safe queue
- What: migrate the remaining `AssertSend` sites (43 after BUG-15b) to `run_for_torrent(session, id, f)` (BUG-12) or `SessionPtr`; `session_thread` queue `Mutex<VecDeque<Box<dyn FnOnce()+Send>>>` with `mem::take`.
- Where: `torrent.rs:4158-4164, 4408-4440, 5134-5141, 5827-5832, 6108-6164, 7588-7600`; `session_thread.rs:552, 683`; `torrent_magnet.rs:721-733`; `makemeta`/`verify` leftovers; other AssertSend users.
- Removes ~25 + 2 + the 43 BUG-15b blocks. Low-medium · G0, GS · BUG-12, BUG-15b · n · sonnet · M
- Status (A35, D-4120): leftover sites done in port_forwarding_upnp.rs, tests/cache_test.rs, tests/p6_ue_regress.rs; left: session_modes.rs (track B), peer_io.rs, tests/peer_msgs_test.rs, and the non-pointer payloads COORD 32 listed (handover/coord-32.md).
- Status (A47, D-5305, D-5308): done for the AssertSend leftovers of A35 (peer_io.rs, tests/peer_msgs_test.rs, session_modes.rs in D-5308). Round 1 (D-5305): unsafe with UNS-04 3220 -> 3206 (G0; peer_io 59 -> 52, peer_msgs_test 15 -> 12). Still open: the non-pointer payloads of schedule-3 §3 (-> RS units, unchanged).

### UNS-06 web `FetchOptions` takes a closure (net-web rustification; enabler)
- What: `done_func: Box<dyn FnOnce(&FetchResponse)>` owning its state; drop `done_func_user_data: void*`; `create` returns `Box` not `Option`.
- Where: `web.rs:63, 185, 2185-2187`; users `announcer_http.rs:351, 1037, 1373-1395` (funnels `announce_data_mut`, `scrape_data_mut`, `session_ref` deleted), `rpcimpl.rs` idle data `:450, 2518-3363, 5134-5213`, `webseed.rs:445, 876-877`, `ip_cache.rs`.
- Removes ~11 (announcer_http) + ~27 (rpcimpl idle record, now an owned `Box<IdleData>`). Medium · G0, GRPC (torrent-add by URL, blocklist-update, port-test), GS (tracker-smoke, u7-ws-*) · BUG-40 · n (rpcimpl, web) · sonnet · M
- Status (B54, D-6000): partial. Done: `FetchOptions` owned closure (`with_closure`, `done_func_user_data` removed), announcer_http `Arc<Mutex>` (SharedAnnounce)/`Box` state in `web::LeakUnrun` (unrun state leaked, as base), `with_closure` requires a `Send` closure (funnels deleted), rpcimpl owned idle `Box`, webseed task captured, ip_cache unchanged; unsafe 3332 -> 3286 (announcer_http 31 -> 9, rpcimpl 152 -> 128, ip_cache 24 -> 24); drop-once tests in bug40_regress.rs. Rest: `tr_web::create` Option and `FetchResponse::user_data`/4-arg `new` (held callers, RW-09 and UNS-19 rest), announcer.rs `*mut tr_session` (UNS-10), torrent.rs rename callback void* (UNS-07 rest), webseed task raw pointer.
- Status (A82, D-8810): done, rests owed: `tr_web::create` Option and `FetchResponse` user_data/4-arg `new` -> no home yet (RW-09 is not open in schedule-4 §2; UNS-19 rest is daemon.rs only); announcer.rs `*mut tr_session` -> no home yet (UNS-10 has no open row in schedule-4); torrent.rs rename callback void* -> RW-15e, RW-19 (UNS-07 rest, schedule-4 §2); webseed task raw pointer -> no home yet. Evidence: `test tests::bug40_regress::uns06_done_closure_owns_its_state_and_drops_it_once_after_completion ... ok` (ci-logs/ci-A78f.log:507), `...uns06_unrun_announce_state_is_leaked_and_run_state_dropped_once ... ok` (:510), `...uns06_with_closure_requires_send ... ok` (:511).

### UNS-06b web.rs and webseed.rs rests of UNS-06 (D-19027)
- What: `tr_web::create` returns `Box`, not `Option`; `FetchResponse` drops `user_data` and `new` takes 4 args; `tr_webGetResponseStr` takes no `*const c_char` (web_utils.rs:263); the webseed task owns its state instead of a raw pointer (D-19027).
- Where: `web.rs`, `webseed.rs`. Cell B89 (COORD 83 paperwork, D-19027).
- Gates: G0, GRPC, GS (as UNS-06). Depends on UNS-06 (done). Size S (count set by the fixer).
- Status (B89, D-9710): done; (a),(b) by UNS-06; (c) `tr_webGetResponseStr` returns `&'static CStr`, production unsafe -7, tests uns06b_regress 4; commits 99af26ce, b32f817f; (d) webseed raw pointer -> RW-19b (D-9702).

## Module-local removals

### UNS-07 torrent ownership and back-pointer accessors (torrent items 2, 6, 7, 8, 9)
- What: `tr_torrents` owns `Vec<Option<Box<tr_torrent>>>`, `remove` returns the Box (dropped after doomed); `ResumeHelper<'a> { tor: &'a mut tr_torrent }`; `setme_state: Option<Arc<AtomicI32>>` (not `write_volatile`); `&[u8]` locations; VerifyMediator leftovers after BUG-10; session derefs on hot paths (`start`, `stop`, `init`, `set_location`) take the session as a parameter (option (a)); the rest stays behind one accessor (funnel, not counted).
- Where: `torrent.rs:189, 295, 4057, 4980, 5006, 5067, 5128, 5154-5159, 5907-6099, 7625-7628, 7734-7959`; `resume.rs` callers `torrent.rs:4728, 6193-6195`; `rpcimpl.rs` set-location.
- Removes ~70-90. Medium · G0, GS (u8-move, u8-verify), GRPC, GK · BUG-10, BUG-13, UNS-05 · n · sonnet · L
- Status (B51): partial (D-5710). Done: ResumeHelper<'a> holds &mut tr_torrent, resume load/save take it, VerifyMediator derefs behind private accessors, rpcimpl set-location via torrent_from_ptr_mut; ~95 real removals. Rest (session.rs/peer_mgr.rs held by A47): tr_torrents owning Box, session parameter on start/stop/init/set_location, VerifyMediator ctor type, buildSearchPathArray 'static casts (needs interned_string.rs accessor).
- Status (A59, D-6511): partial. Done: `tr_torrent::session_ref(&self)` funnels 20 read-only session derefs; `tr_torrent::add_pex` safe wrapper over `tr_peerMgrAddPex` (resume.rs and tracker pex); `sv_static()` in interned_string.rs for buildSearchPathArray; unsafe torrent.rs 197 -> 176, resume.rs 2 -> 0, interned_string.rs 1 -> 1 (operator_ne__3 kept, DC-03 candidate per PD-3). Rest: `tr_torrents` owning Box and session parameter on start/stop/init/set_location, closeTorrentFiles, verify_remove, queue set_pos/get_pos, flush_torrent_files, tr_peerMgrAddPex callers in session.rs and peer_msgs.rs: RW-14 / RW-15 / RW-19 / RW-20 (re-entrant raw-receiver fns; session `&mut self`).
- Status (A88, D-9471): partial. Done: torrent.rs 18 session derefs through the existing `session_ref()` (init helpers x9, `callScriptIfEnabled` x2, `torrentShouldQueue`, `IsStalled` x2, `set_bandwidth_group`, `stop_now`, the two table lookups via `torrents__2()`); rpcimpl.rs rename reply captured in a `ManuallyDrop` (`Box::from_raw` gone). count-unsafe production 1229 -> 1210 (torrent.rs -18, rpcimpl.rs -1), tests 607 -> 616 (new tests/uns07r_regress.rs, 4 goldens); booked: 1 real removal (rpcimpl) + 18 moved into the funnel (0 counted, D-685). LEFT: `tr_torrents` owning Box (RW-19b add, D-19043); session `&mut self` callers close_torrent_files/verify_remove/flush_torrent_files/set_location (RW-19b item 24); queue get_pos/set_pos (RW-19b add, D-19043); rename callback `void*` alias, `AssertSend` torrent.rs:7892 (unit UNS-07b, D-19043, runs in the RW-19b cell); pex callers (RW-19b item 16 / RW-20); VerifyMediator ctor (verify.rs, stays without a unit; D-19043 does not rule it). See docs/audit/batches/A88/UNS-07-plan.md. Gated with RW-19 (A88 stacked gate D-9490, docs/audit/batches/A88/gate-A88g.md; GRPC identical, rename tests and uns07r goldens pass, ASan rc 0).

### UNS-07b typed rename callback for `tr_torrentRenamePath` (A88, D-19043)
- What: the rename callback's `void*` user data becomes a typed callback/closure (no `*mut c_void` argument, `+ Send`), which also removes the `AssertSend` wrapper at torrent.rs:7892. The C-API type `tr_torrent_rename_done_func` in transmission.rs changes with it; callers rpcimpl.rs, tests; crates/daemon only if forced. Typing `*mut c_void` alone does not remove the `AssertSend`.
- Where: `torrent.rs` `tr_torrentRenamePath` (:7786, :7878, :7909, without `callback_user_data`) and its callback type (:7791, :7883, :7914, :7864); `transmission.rs:1227` (type alias); `rpcimpl.rs:1266` rename caller; tests `rename_test.rs:233`, `c30_tor_regress.rs:76`, `rw27_regress.rs:616`, `torrents_test.rs:305`.
- Low-medium · G0, GRPC (torrent-rename-path), rename tests · UNS-07 · n · sonnet · S
- Status: done (A92, D-9801): typed `+ Send` closure, no `void*`; production unsafe net 0 (AssertSend moved from torrent.rs into the rpcimpl.rs caller); DEV torrent.595; follow-on added to RW-31d.

### UNS-08 peer_mgr local removals (peer-mgr Unsafe removal rows 2-11)
- What: pex `to_compact`/`to_variant` on `Vec`, `flagStr` built in `[u8; 32]`, stats in one `RefCell` scope, delete dead functors and nested `unsafe`, `collect`/`extend` for transforms, crc over a `[u8;4]`, `HandshakeMediator` fields `NonNull` behind one context accessor.
- Where: `peer_mgr.rs:1093-1150, 1463-1536, 1790-1793, 1962-1975, 3967, 4004-4016, 4385-4395, 4989-5089, 6148, 6234`; callers `peer_msgs.rs:2589, 2631`, `resume.rs:273, 283`; `tests/tr_peer_info_test.rs:255`.
- Removes ~40 (plus 12 via UNS-02). Low · G0, GPe, GS · BUG-41, UNS-02 · y (RW-14/15 later) · sonnet · M
- Status (A59, D-6510): done. `get_peer_stats` flagStr by index; BEP-40 same-address `buf.map(to_be)`; stats in one `borrow_mut()` scope; `tr_peerMgrAddPex` iterates the slice; HandshakeMediator `NonNull` behind `session()` / `torrents()`; two `shim::transform` removed; tr_peer_info_test copied port. Unsafe peer_mgr.rs 248 -> 229, tr_peer_info_test.rs 1 -> 0; test PexRoundTrip added (rw27_regress.rs). Left: `(*swarm)` / `(*tor)` / `(*this)` derefs, unique_lock provenance, tr_peerMgrGetNextRequests, wishlist mediator, timer-maker pointer: RW-14 / RW-15 (re-entrancy).

### UNS-09a peer_socket handle + peer_io local (peer-wire items 1, 5; R2)
- What: `enum Handle { None, Tcp(fd), Utp(NonNull<UTPSocket>) }` with `Drop`, plain moves, `try_read/try_write -> Result`; peer_io: `&tr_session` once per fn, fully built object before sharing (`new_cyclic`), `utp_error_code_names.get(..)`, no `Box::into_raw` round trip.
- Where: `peer_socket.rs` (14 sites); `peer_io.rs:914-1254, 1446, 927-993, 1942, 2068, 2112`.
- Removes ~11 + ~28. Low-medium · G0, GPe, GS (tcp+utp), handshake_test, peer_msgs_test · BUG-08, UNS-04 · n (peer_io) · sonnet · M
- Status (A52, D-5800): done as far as the re-entrant peer_io sites allow (review fix-up 72bb8426 restores Box::into_raw in new() for provenance). Unsafe: peer_socket.rs 14 -> 2 (utp_write FFI, utp half of Drop); peer_io.rs 52 -> 45 (43 before fix-up, +2 from it); crate total 3437 -> 3387 with UNS-09b. Deferred: tr_peerIo re-entrant try_read/try_write, callbacks, create flush callback and from_box_cyclic (RW-14/15, D-075(e), D-088); unique_lock provenance sites (D-080/D-081); other event_*/utp_* calls are FFI.

### UNS-09b peer_msgs local + peer tests (peer-wire items 6, 7)
- What: spans as slices, compact codecs on slices, `tr_variantDict*` returning references, `CStr::from_bytes_until_nul`, `&buf[..len]`, pex timer with `weak_this`, `new_cyclic` constructors, remove nested `unsafe`; tests on `UnixStream::pair`, `Arc<Mutex<..>>`, safe `torrent_hash()`.
- Where: `peer_msgs.rs:1043-1396, 2347-2349, 2589-3097, 3912, 4149-4152, 4423, 4671, 4718`; `tests/handshake_test.rs`; `tests/peer_msgs_test.rs:41-118`.
- Removes ~30 + ~45 tests. Low · G0, GPe, GS · BUG-04, BUG-31, UNS-09a · n · sonnet · M
- Status (A52, D-5801): done for peer_msgs.rs and the peer tests. Unsafe: peer_msgs.rs 84 -> 72; tests/handshake_test.rs 26 -> 11; tests/peer_msgs_test.rs 12 -> 8. Deferred: tor_/io_/session back-pointer derefs and the constructor Box::into_raw (D-075(e), D-084, D-089, RW-14/15); unsafe fn raw-receiver methods (re-entrancy by design); SharedPtr<dyn tr_peerMsgs__virtual> and pex timer this_ptr (RW-14/15); new_cyclic constructors (D-088); tr_peerMgrGetNextRequests, tr_peerMgrAddPex, set_metadata_piece (peer_mgr.rs/torrent.rs signatures).
- Status (A86, D-9220): done. Round 1 (22ab705c) and round 2 (04e487f1): peer_msgs.rs unsafe 37 -> 33; total 1781 -> 1777; tests 130/130 before and after, ASan rc 0. Stays raw, with homes: torrent.rs `ensure_piece_is_checked`/`error()` (RW-27); tor_/io_/session derefs in raw-receiver unsafe fns and myLogMacro (D-075(e), D-084, D-089); session `&mut` uses (RW-19); PeerSink dispatch (RW-14/15). Constructor, weak_this and pex timer done in round 2.

### UNS-10 announcer local (announcer items 3, 4, 7, 9, 11, 12)
- What: `scrape_info` as URL key + `currentTracker -> Option<&..>`; `trackerView` copies via `copy_from_slice`; `Rc<RefCell<tau_announce_data>>`; DNS via `std::net::ToSocketAddrs` with family filter (same first address); `announce_list` slice `set`, `tr_url_parsed_t` offsets; tests: safe byte accessors, `ss_family`.
- Where: `announcer.rs:1150-1210, 2710-2794, 3427-3542`; `announcer_udp.rs:511, 537, 589, 1814-1872`; `announce_list.rs:347, 644-697`; `tests/announce_list_test.rs`, `tests/announcer_udp_test.rs`.
- Removes ~45 + ~43 tests. Low-medium · G0, GS (tracker-smoke, -utp, u7-trk-*), GRPC (`trackerStats`) · BUG-24, BUG-25, UNS-06 · y · sonnet · M
- Status (B54, D-6030): partial; announcer.rs `scrape_info` is the URL key and `currentTracker` returns `Option<&..>` (unsafe 225 -> 194), announce_list.rs 4 -> 1 (`url_view`), announce_list_test 26 -> 0, announcer_udp_test 36 -> 24. Deferred: DNS via std (log text would change), announcer_udp.rs (136, unchanged), trackerView `format_to_n` (track C), `tr_url_parsed_t` offsets (web_utils.rs). Notes: docs/audit/batches/B54/UNS10-fixer-note.md
- Status (B57, D-6321): DNS rest closed by ruling D-682: getaddrinfo kept (text not byte-equal under std); announcer_udp.rs items done in RW-21; tr_url_parsed_t offsets stay with web_utils.rs (track C).

### UNS-11 metainfo/resume/magnet local (metainfo U2, U4, U5, U8, U9)
- What: `resume.rs` `&mut tr_torrent` everywhere, `Option<&'static str>` errors, owned `Vec<&[u8]>`; `u8::to_ascii_uppercase`; slice base32/`Vec<u8>` magnet; `copy_from_slice` metadata pieces; tests with fixture borrows and RAII ctor.
- Where: `resume.rs:266-2030`; `torrent_files.rs:471, 615, 811`; `magnet_metainfo.rs:257-661`; `torrent_magnet.rs:565, 681-733, 846`; tests `resume_test`, `torrent_magnet_test`, `torrent_metainfo_test`, `torrent_files_test`, `magnet_metainfo_test`.
- Removes ~95 + ~40 tests. Low-medium · G0, GK, GP · BUG-28, BUG-55c, UNS-07 · y (RW-16 later) · sonnet · M
- Status (A56, D-6200): done in A56 (9f9a6ba0; abd47244 restores 5 dropped non-null assertions); unsafe 62 -> 18 in the listed files. Deferred: resume.rs peer_mgr and resumeDir sites (UNS-14, RW-27); magnet_metainfo.rs url-encode and scheme sites (UNS-14); torrent_magnet.rs and its callers (UNS-12, session.rs, torrents.rs, peer_msgs.rs); test session-thread helpers and torrentInit fixture (session).

### UNS-12 variant local (variant Unsafe removal table)
- What: `tr_variantDictFind -> Option<&mut tr_variant>`, helpers via `and_then`; drop the `*const c_char` Val impls (callers pass `&[u8]`); owned-stack builder shared by variant_benc and variant_json (removes the `node_mut`/`top_mut`/`leaf_mut` funnels); recursive writer (removes `with_writer`); `Preallocation(v as u8)`; quark `Box::leak`; interned_string `&CStr`/`&[u8]` overloads; tests with offsets and safe rand fill.
- Where: `variant.rs:589, 596, 2028-2127`; `variant_benc.rs:262-492`; `variant_json.rs:93-470, 770-775`; `serializer.rs:1442`; `quark.rs:3061-3067`; `interned_string.rs:69, 105, 309, 319`; `tests/variant_test.rs`, `tests/json_test.rs`.
- Removes ~25 + 21 tests. Low-medium · G0, GP, GRPC · BUG-31, BUG-32, BUG-34 · n (variant files) · sonnet · M
- Status (B41, D-4710): done in B41 (e662369d); unsafe 39 -> 2. Deferred: variant.rs `*const/*mut c_char` Val impls (rpcimpl.rs, tests/rpc_test.rs callers); interned_string.rs `operator_ne__3` (torrent.rs:5235); quark.rs:3061-3067 Box::leak (track A, A39).

### UNS-13a file layer on std (disk-io file_posix rows; deps "libc file I/O")
- What: `tr_sys_*` keep their names but use `std::fs` (`metadata`, `symlink_metadata`, `rename`, `canonicalize`, `remove_*`, `DirBuilder::mode`, `current_dir`, `read_dir`), `FileExt::read_at/write_at` on `BorrowedFd`, `OwnedFd`, `File::set_len`, struct literals for C structs; `mkstemp/mkdtemp` → `create_new` loop; errno preserved via `raw_os_error()` so messages are identical. Keep libc: OFD `fcntl` lock (one `lock_ofd` wrapper), `copy_file_range`/`fallocate`/`posix_fadvise` (via `rustix`, PD-2), `quotactl`, `statvfs` (rustix). First step of the `Result` error layer (file_posix only).
- Where: `file_posix.rs:213-1894`; `file.rs:773, 777`; `inout.rs:272, 421, 441, 537, 555`.
- Removes ~26 + ~4. Medium (errno texts) · G0, GK, GRPC (free-space), GS (u8-move/rename/verify), file/copy/rename/move/remove tests · BUG-36, BUG-38, UNS-00 (rustix) · n (file_posix) · sonnet · M
- Status: done (D-3003, D-647).

### UNS-13b lru_cache + open_files (core-utils R2; open_files rows)
- What: `entries: [Entry; N]`, `get(&mut self) -> Option<&mut Val>`, `add` via `min_by_key(seq)`, `erase_if` in place; open_files copies `writable_`/`fd_` before erase; `&'static str` preallocation label.
- Where: `lru_cache.rs` (293 lines); `open_files.rs:385-552`.
- Removes ~9 + ~5. Low · G0, GK, open_files_test, new eviction-order tests · UNS-13a · y · sonnet · S
- Status: done (D-3005, D-647).

### UNS-13c cache, watchdir, disk tests
- What: cache takes `&tr_torrents` per call (no stored `*mut`), `extend_from_slice` joins, `read_block(&mut self, tor, loc, &mut [u8])`; `watchdir.rs:263` local copy; watchdir_inotify `io::Error`, struct literal; tests: safe fixture accessors, `std::os::unix::fs::{symlink, PermissionsExt}`, `hard_link`, `Watchdir::set_retry_duration` instead of the layout cast.
- Where: `cache.rs:352-523`; `watchdir.rs:263`; `watchdir_inotify.rs:96-360`; tests `open_files_test` (30), `rename_test` (~40), `move_test` (22), `file_test` (16), `watchdir_test` (5), `copy_test`, `remove_test`.
- Removes ~20 + ~110 tests. Low · G0, GK, GS · BUG-35, BUG-38, UNS-13a · n (cache.rs with RW-11) · sonnet · M
- Status: done (D-3721, D-3790).

### UNS-14 net/web_utils/ip_cache/blocklist local (net-web rows except the rewrites)
- What: `in6_addr` literal and byte compares; `tr_url_parsed_t<'a>`; `tr_webGetResponseStr -> &'static CStr`; ip_cache owned `Box<dyn Mediator>` + `new_cyclic` + `WeakPtr` timers; blocklist `io::Error`, `save(&[..])`, explicit 40-byte record decoder; tests: safe `SessionTest::session()`, `thread::scope`, owned cache.
- Where: `net.rs:848, 2485`; `web_utils.rs:78-99, 259`; `ip_cache.rs:410, 496-735`; `blocklist.rs:390-1072`; `tests/web_utils_test.rs` (54), `blocklist_test.rs`, `web_test.rs:83`, `ip_cache_test.rs:44`.
- Removes ~25 + ~60 tests. Low · G0, GK (blocklist .bin both ways), GRPC (`sitename`) · BUG-42, UNS-04 · y · sonnet · M
- Status (C55, D-6120): partial; done: net.rs `tr_address` helpers and union-free `new`/compare/hash, blocklist.rs (0 unsafe, explicit `decode_address`), web_utils.rs `tr_addressIsIP`, web_utils_test and web_test (0 unsafe); TOTAL 3331 -> 3238; open: ip_cache.rs/ip_cache_test.rs and session.rs ip_cache_ sites (wait for B54), `tr_url_parsed_t<'a>` lifetime, `tr_urlPercentEncode*` unsafe fns, `tr_webGetResponseStr` (web.rs), blocklist_test.rs (needs UNS-16 `SessionTest::session()`).
- Status (C58, D-6420): ip_cache part done (ip_cache.rs 24 -> 6, ip_cache_test.rs 2 -> 0, session.rs 464 -> 460; TOTAL 3023 -> 2999); left in ip_cache.rs: libc socket FFI and `from_sockaddr` (RW-08).
- Status (A82, D-8810): done, rests owed: `tr_urlPercentEncode*` unsafe fns -> UNS-03 (schedule-4 §2); `tr_url_parsed_t<'a>`, `tr_webGetResponseStr` (web_utils.rs:263, still `*const c_char`), blocklist_test raw `session_`, ip_cache libc socket FFI and `from_sockaddr` (the C58 line names RW-08, not an open row in schedule-4) -> no home yet. Evidence: `test ip_cache::uns14_unrun_leak_tests::unrun_done_closure_dropped_off_thread_leaves_counts ... ok` (ci-logs/ci-A78f.log:129) and `test tests::ip_cache_test::uns14_done_handle::run_done_closure_releases_weak_handle ... ok` (:684).
- Adds (D-10017): `from_sockaddr` stays `unsafe fn` because of the 1:1 tests dht_test.rs:382 and net_test.rs:74 (paired with `//|` gtest lines) and the callers announcer_udp.rs:1842 and tr_dht.rs:1454 (getaddrinfo `ai_addr`); the rest is a safe sys_net getaddrinfo -> `SocketAddr` wrapper for those two callers, with the test lines kept paired -> UNS-14 (D-10017).

### UNS-15 core-utils local (core-utils U1, U3, U5, U6, U10, U11, U12, U16-U21)
- What: std ctype methods (keep `\v` in isspace); `env::var_os`/`home_dir`; `to_be/from_be`; slice helpers; `tr_rand_obj` via `RandBytes`; `tr_clientForId` via `io::Write for &mut [u8]`; bitfield `fill`/`count_ones`; `tr_logGetQueue -> Vec`; `libc::tzset`; `set__3(Option<&CStr>)`; tests per `EnvGuard`.
- Where: `utils.rs:153-1898`; `platform.rs:166-179, 349, 517`; `crypto_utils.rs:304, 828-1016`; `clients.rs:98, 1191, 1288`; `bitfield.rs:338-1027`; `log.rs:570, 658, 834-860`; `error.rs:118`; tests listed in core-utils U21.
- Removes ~45 + ~38 tests. Low · G0, GL, GPe · BUG-44, BUG-45, BUG-49 · y · sonnet · M
- Status (C55, D-6110): rest done; raw wrappers deleted where no caller was left; `tzset` FFI in log.rs tests stays (no safe std form); kept wrappers listed in D-6110.
- Status (B79, D-8501): tzset part done; shim stdout part open, needs a ruling on D-045.
- Status: partial (D-660: UNS-15 on `port` at f562e10f; D-6190: rest on `port`; D-19020: tzset part landed); the shim stdout part is open (D-8501).

### UNS-16 shim local (shim U7, U8, U9, U11, U12, U14)
- What: `system_clock`/`steady_clock` on `SystemTime`/`Instant` (after a grep that no caller compares with libevent monotonic values); errno read via `io::Error::last_os_error`; test_fixtures std `fs`/`env`/`write_all`; `TestInfo::name() -> &CStr`; route all stdout/stderr through `std::io` (removes `extern "C" static stdout/stderr` in 5 files, keeps D-045 ordering with one buffer); test sites.
- Where: `shim/time.rs:111, 219`; `shim/sys.rs:23`; `tests/test_fixtures.rs` (~26); `shim/gtest.rs:413, 967`; `shim/strings.rs:264-294`; `log.rs:834`; `crates/utils/src/create.rs:14, 613`, `show.rs:19, 668, 903`; `crates/daemon/src/daemon.rs:16, 688, 773, 2043, 2079`; `tr_getopt.rs:104`.
- Removes ~45. Low-medium (output ordering) · G0, GL (remote/show output), docker smoke logs via GDC · BUG-50a, BUG-50b · y · sonnet · M
- Status (C55, D-6130): partial; done: shim clocks/errno/TestInfo/stderr, daemon and create statics, test_fixtures helpers (unsafe 3324 -> 3307); left: show.rs stdout (track B), daemon log_stream_ FILE*, test_fixtures depthFirstWalk/rimraf/blockingFileWrite, sync(), SHIM-B16, tr_getopt.rs:104.
- Status (C58, D-6430): show.rs output and daemon log sink done (daemon.rs 80 -> 76, show.rs 7 -> 4); DEFERRED: shim stdout stays on C stdio per D-045 (needs a ruling to move to std::io).
- Status (A82, D-8810): done, rests owed: shim stdout on C stdio (D-045) -> DC-04 (D-19020 ruling); SHIM-B16 unsafe -> DC (schedule-3 §3); test_fixtures depthFirstWalk/rimraf/blockingFileWrite, `tr_getopt.rs:104`, `sync()` -> no home yet. No test is named for UNS-16 in ci-A78f.log; evidence: `test shim::time::tests::clocks ... ok` (ci-logs/ci-A78f.log:306), `test shim::sys::tests::errno_roundtrip_and_thread_local ... ok` (:303), `test shim::gtest::tests::current_info_and_tempdir ... ok` (:226, TestInfo names), `test transmission_show_ubuntu ... ok` (:2176, show.rs output).

### UNS-17a DHT/LPD/UDP local (dht-udp Unsafe removal)
- What: compact node save/load over slices + `chunks_exact`; one `CPlain::zeroed()` in a shared `sys_net` module (moves the duplicated `sys_*` wrappers of tr_udp/tr_lpd there, DRY); RAII `AddrInfo` or `ToSocketAddrs`; one checked `&mut tr_session` per UDP/uTP callback; `info_hash_str: [u8; 40]`; tests with `Rc<Cell<_>>` and counts structs.
- Where: `tr_dht.rs:574-1244, 1402-1417`; `tr_udp.rs:55-117, 232, 269-357`; `tr_lpd.rs:71, 196-262, 249`; `tr_utp.rs:150, 176, 323`; `timer_ev.rs:194`; tests `dht_test`, `lpd_test`, `timer_test`.
- Removes ~45 + ~29 tests. Low · G0, GL (`dht`), GS (u7-dht-*, u7-lpd-*, utp) · BUG-43a, BUG-43b, BUG-31 · n (tr_udp/tr_lpd) · sonnet · M
- Status (A38, D-4420): timer hunk done (tests/timer_test.rs unsafe 16 -> 2, TOTAL 3428); left: lpd info_hash_str (session.rs), announcer_udp Mediator sendto (BUG-43b rest), per handover/coord-36.md.

- Status (C49, D-5520): lpd info_hash_str still open (session.rs held by A47).
- Status (C55, D-6140): lpd info_hash_str done (owned `[u8; 40]`; tr_lpd.rs 14 -> 13, lpd_test.rs 5 -> 2, TOTAL 3331 -> 3327); left: announcer_udp Mediator sendto (BUG-43b rest).
- Status (B79, D-8502): announcer_udp mediator done (owned by the impl, D-19011); UNS-17a complete; leftover session field announcer_udp_mediator_ -> RW-19.
### UNS-17b port forwarding + utils_ev (dht-udp R5, upnp/natpmp rows)
- What: `EvOwned<T: EvFree>(NonNull<T>)`, delete `release()`; upnp `cstr()` helper, handle `Option<Box<tr_upnp>>`; `getNatStateStr -> &'static str`; natpmp `log_val(&'static str)` and decode once (natpmp port itself is UNS-21).
- Where: `utils_ev.rs` (242 lines); `port_forwarding_upnp.rs:432-783`; `port_forwarding.rs:152, 491, 513-515`; `port_forwarding_natpmp.rs:245, 261, 345-500`.
- Removes ~25. Low · G0, upnp/natpmp seam tests from BUG-43d, docker smoke · BUG-43d · y · sonnet · S
- Status: done (D-2404, D-640).

### UNS-18 rpcimpl and api_compat local (rpc items 1, 2, 5, 6, 7, 12, 13)
- What: handlers get `&mut tr_session` derived once in `tr_rpc_request_exec`; `getTorrents` returns ids, handlers re-resolve; batch state `Rc<RefCell>`/`Rc<Cell>`; `&[u8]` from fixed C arrays; `tr_torrentPeers -> Vec`; api_compat borrows; rpc_test via `Rc<RefCell<..>>` and `mpsc::recv_timeout`.
- Where: `rpcimpl.rs:530, 597-847, 1059-1193, 1177, 1671-1695, 2221-2577, 2757-3083, 3574, 3688-4956, 5256-5275`; `api_compat.rs:1312-1381, 1953-1968`; `tests/rpc_test.rs`.
- Removes ~65 + 17 tests. Medium · G0, GRPC (byte-equal), GW · BUG-13, BUG-19, UNS-01, UNS-06 · n (rpcimpl) · sonnet · M
- Status (B57, D-6300): partial. rpcimpl.rs 128 -> 35, api_compat.rs 7 -> 0, tests/rpc_test.rs 31 -> 10 (sum 166 -> 45); about 49 removed, about 44 concentrated behind `sess_set!`/`sess_get!` and `session_ref`/`session_mut` (BUG-13 pattern). Rest with homes: rpcNotify re-entry, getTorrents raw pointers, idle-data Box, fetch, unique_lock, tr_webGetResponseStr, `*const [u8]` fields (RW-22 for rpcimpl; session.rs setters taking references RW-17); rpc_test listener tests (track A). Notes: docs/audit/batches/B57/UNS18-fixer-note.md
- Status (A78, D-8430): partial, rest is not removable without session.rs. Done in A78: torrent-get stat by value (2 unsafe removed), torrent-add `TorrentAddArgs` parse; rpcimpl.rs 33 -> 31, total 1861 -> 1859. Rest with homes: `sess_set!`/`sess_get!`/`session_ref`/`session_mut` and `setDefaultTrackers__raw` need session.rs setters on references (RW-17); getTorrents raw pointers and the rpcNotify sites need notifications queued (RW-19); `*const [u8]` sitename/scheme (url owner, RW-21); idle-data Box, fetch, web response strings, blocklist, AssertSend, unique_lock (RW-17/RW-19/web owner). Note: docs/audit/batches/A78/UNS-18-rest-fixer-note.md Rest homed (D-19013): sess_set!/sess_get!/session_ref/session_mut session setters, rpcNotify sites and getTorrents raw pointers -> RW-19; `*const [u8]` url fields (rpcimpl.rs:591, 1443) -> RW-21.

### UNS-19 daemon and utils local (utils-daemon Unsafe removal)
- What: delete the 4 needless `unsafe { tr_getopt }`; shared safe getopt wrapper over `&[CString]` for all 5 binaries; `std::process::id()`; `bprint!`; `CtorGuard`; remote `enum Target` and `pick_args`; frame-local header state; argv `Vec<Vec<u8>>`; show `Option<&[u8]>` filename and variant accessors.
- Where: `crates/daemon/src/daemon.rs:77, 441-565, 1244-1544, 1834, 1928-1948, 2043, 2079`; `crates/utils/src/{create.rs:181-206, edit.rs:90-105, show.rs:337-897, remote.rs:1037-6860}`.
- Removes ~60. Low-medium · G0, GL (lib-remote), utils binary tests, GDC smoke · BUG-50a, BUG-51a, BUG-51b, BUG-52, UNS-12 · y (RW-24/25 later) · sonnet · M
- Status (B50): partial (D-5600, commit ed53021e). Done: daemon.rs and create.rs use safe `tr_getopt`, `std::process::id()`, safe `strtoul_dec` (daemon.rs 90 -> 79, create.rs 4 -> 2). Rest: edit.rs, show.rs, remote.rs (held by track C); daemon.rs raw `tr_daemon` receivers, libevent, FILE*, `CtorGuard`, frame-local state (need the `&mut self` redesign, RW-24/25).
- Status (B54, D-6040): edit.rs, show.rs, remote.rs on safe `tr_getopt` (unsafe 3202 -> 3194: edit 2 -> 1, show 12 -> 7, remote 66 -> 64). Left: show scrape fetch on `FetchOptions::new` (response not `Send`), remote curl FFI/`process_args` plumbing/targs-sargs raw pointers (RW-24), daemon.rs items above.
- Status (C87, D-6040 rest): daemon.rs has nothing left that UNS-19 alone can remove; no removal in C87, unsafe 18 -> 18 (tests 3 -> 3; scripts/count-unsafe.sh daemon.rs 21 -> 21). A `SessionRef::close` helper was tried and reverted per review 1 (change 1): it moved no obligation and added an `unsafe fn` keyword; the two `tr_sessionClose` call sites (SessionGuard drop, contended config dir in start()) are as at faa8eb84. RS-15 changes elsewhere in daemon.rs stay. The raw `tr_daemon` receivers, FILE*, `CtorGuard` and frame-local state are already gone (RW-25, RW-31e, BUG-52). What stays (rests and homes unchanged): libevent sites in daemon.rs (118, 126, 133, 143-145, 633, 885, 894) and daemon_posix.rs (135-136, 184, 189) -> RW-31f; `tr_session*` calls that are `unsafe fn` in libtransmission, the `SessionRef::as_ref` deref, `tr_sessionClose` and `run_in_session_thread` -> RW-17 (owning handle that `tr_sessionClose` consumes); the `on_rpc_callback` StopHandle deref (daemon.rs:637-639; `tr_sessionSetRPCCallback` takes `tr_rpc_func` + `*mut c_void`, session C API) -> RW-17 (callback as an owned closure). Note: docs/audit/batches/C87/UNS-19-fixer-note.md
- Status (C100, RW-31f S4a, D-11002): the libevent sites of daemon.rs and daemon_posix.rs listed above are gone: the base, the status timer (a repeating `EvTimerMaker` timer) and the signal watch (`FdWatch`, AssertSend form, D-10601 Q-D) run on the Rust loop; scripts/count-unsafe.sh daemon.rs 23 -> 19 and daemon_posix.rs 14 -> 10 (-8; the 4 `unsafe` blocks listed by the S2 record are removed, the dispatch and loopexit blocks stay as `unsafe fn` loop entries, D-10603). The other rests are unchanged (RW-17: `tr_session*` unsafe fns, `SessionRef::as_ref`, `tr_sessionClose`, `run_in_session_thread`, the `on_rpc_callback` StopHandle deref). Record: docs/audit/batches/C100/S4a-record.md.

### UNS-20 difftest harness plumbing (tools R2, A15 Unsafe removal)
- What: session_modes on `UnixStream`/`TcpStream`, `Arc` instead of usize-smuggled pointers, owned handshake slot, `on_session -> Result`; fd split via the library log API or one `dup2`; compact APIs on slices.
- Where: `tools/difftest/src/bin/difftest_peer/session_modes.rs:47-749`; `difftest-peer.rs:90-175, 464`; `difftest-lib.rs:414`; `src/main.rs:255`; `lib_dht.rs:39-62`.
- Removes ~6-16. Medium (record stream must stay byte-identical to the C++ driver) · `scripts/difftest-peer.sh --modes msgs,handshake` 100 % agreement before/after, GL · BUG-53, BUG-41 · y · sonnet · M
- Status (B67, D-7320): UNS-20 rest done in B67 (D-7320): get_nodes/ping_node made safe, init/uninit/periodic/search stay `unsafe fn` with an exclusivity contract (reason in RS-16-skipped.md), dup2 3 -> 1 (moved into common::split_stdout, not removed), dht_test.rs unsafe 11 -> 8.

## C/FFI dependency replacements (deps.md steps 1-6; step 7 = RW-31)

Prerequisite for all: UNS-00 (vendoring + cargo-deny). Pattern P3: each replaced `-sys` crate stays as a `[dev-dependencies]` oracle for a differential test until DC-04.

### UNS-21 libb64 → `base64` (step 1)
- What: `tr_base64_encode/decode` on `base64` 0.22 with the libb64 parity shim (drop non-alphabet bytes, drop a lone trailing char, `Indifferent` padding, `decode_allow_trailing_bits`); differential fuzz vs `tr-libb64-sys`.
- Where: `crypto_utils.rs:736-799`.
- Removes 7. Low · G0, GRPC (torrent-add `metainfo`), oracle fuzz · UNS-00 · y · sonnet · S
- Status: done (D-636).

### UNS-22 wildmat → safe Rust port (step 1)
- What: port `wildmat.c` (~120 lines) to safe Rust; differential fuzz over `*?[]^\` patterns vs `tr-wildmat-sys`.
- Where: `utils.rs:860-866`; callers `rpc_server.rs` whitelists.
- Removes 5. Low · G0, GRPC (whitelist cases), oracle fuzz · UNS-00 · y · sonnet · S
- Status: done (D-638).

### UNS-23 libdeflate → `flate2`/`miniz_oxide` (step 2)
- What: `GzEncoder` for RPC responses, single-member `GzDecoder` + `take(CAP+1)` for blocklists; parity test on trailing bytes, multi-member, bad CRC vs `tr-libdeflate-sys`.
- Where: `rpcimpl.rs:2775-2803`; `rpc_server.rs:663-664, 1115, 1131, 2424`.
- Removes 7. Low · G0, GRPC (`post-gzip-*`, `post-deflate-accepted`), GW, GS (u8-blocklist) · UNS-00, BUG-20 · y · sonnet · S
- Status: done (D-638).

### UNS-24 libpsl → `publicsuffix` with the vendored list (step 2)
- What: `include_bytes!` of `upstream/third-party/libpsl/list/public_suffix_list.dat`, ASCII lowercasing, reject non-ASCII; exhaustive oracle test over every rule/wildcard/exception/punycode form vs `tr-libpsl-sys`; if the crate misses punycode forms, add them at build time, else fall back to a ~40-line port.
- Where: `web_utils.rs:612-705`.
- Removes 5. Low-medium · G0, GRPC (`sitename`), oracle test · UNS-00 · y · sonnet · M
- Status: done (D-636).

### UNS-25 OpenSSL FFI → `openssl` crate (step 3, PD-5)
- What: `openssl::sha::{Sha1, Sha256}`, `openssl::rand::rand_bytes`; one generic digester; delete dead x509 fns in DC-02 (or here if no test uses them: they have no caller at all).
- Where: `crypto_utils_openssl.rs` (430 lines); `crypto_utils.rs:1036-1045`.
- Removes ~20. Low · G0, GPe (MSE SHA-1), GL (`dh`), GS (u7-enc-*, u8-verify), GRPC, crypto_test · UNS-00, BUG-45 · y · sonnet · S
- Status: done (D-638).

### UNS-26 libnatpmp → safe Rust port + natpmp state machine (step 6; dht-udp R3)
- What: first write a mock-gateway (UDP responder) test against the current FFI build recording log lines and `PulseResult`; then RFC 6886 requests/replies over std `UdpSocket`, gateway from `/proc/net/route`; `pulse` as `match` on `enum State` with one send and one recv helper; log strings byte-identical.
- Where: `port_forwarding_natpmp.rs` (whole), `crates/tr-libnatpmp-sys` (becomes oracle until DC-04).
- Removes 22. Medium (no real gateway in CI) · G0, mock-gateway test identical before/after, GDC · UNS-00, BUG-43d, UNS-17b · y · sonnet · M
- Status: done (D-2405, D-640).

### C/FFI dependency table (from `docs/audit/review/deps.md`, decisions PD-2, PD-5, PD-6, PD-7)

| Dependency | Recommended path (rule step, one-line justification) | Expected unsafe removed | Risk | Gate | Unit |
|---|---|---|---|---|---|
| libb64 | (2) `base64`: dominant, `#![forbid(unsafe_code)]`, no advisories; parity shim | 7 | low | GRPC metainfo, oracle fuzz | UNS-21 |
| wildmat | (3) port: no crate keeps `[^…]`/`\` semantics; 120 frozen lines | 5 | low | GRPC whitelist, oracle fuzz | UNS-22 |
| crc32c / crcany | (3) port: done in P6 U16; slice signature left | 0 (+1) | none | existing oracle test | UNS-15; oracle drop DC-04 |
| libdeflate | (2) `flate2` + `miniz_oxide` (rust-lang, forbid-unsafe) | 7 | low | GRPC gzip corpus, u8-blocklist | UNS-23 |
| libpsl | (2) `publicsuffix` fed the vendored list (data parity); fallback port | 5 | low-medium | GRPC sitename, exhaustive oracle | UNS-24 |
| OpenSSL | (2) `openssl` crate (same system lib, keeps D-002; RustCrypto only if D-002 lifted) | ~20 | low | GPe, GL dh, GS, crypto_test | UNS-25 |
| libnatpmp | (3) port: two tiny formats; `natpmp`/`crab_nat` crates too quiet/young | 22 | medium | new mock-gateway test | UNS-26 |
| libc sockets | (1) std + `rustix` for gaps (non-blocking connect, TOS/TCLASS, congestion); keep `getifaddrs`/`if_nametoindex` | ~110 | medium | GL addr/c4/c6, GPe, GS | RW-08 |
| libc file I/O | (1) std + `rustix` (fallocate, fadvise, statvfs); keep OFD `fcntl`, `quotactl` | ~42 | medium | GK, GS u8-*, file tests | UNS-13a, BUG-37 |
| libc process/daemon | (1) `std::process::Command` + waiter thread; rustix `setsid/umask/dup2`; keep `fork`/`_exit` | ~32 | medium | subprocess tests, GDC smoke | BUG-47, RW-25 |
| libc misc / C stdio | (1) std (slices, `std::io`, `env`, `SystemTime`); keep `localtime_r/gmtime_r/strftime/localeconv`, `set_errno` | ~30 | low | GL, GRPC, utils tests | UNS-15, UNS-16 |
| libcurl | (2) `curl` crate (links the same system libcurl, D-007); ~7 raw calls stay (share, SOCKOPTFUNCTION, NETRC_FILE) | ~105 | medium | GS u7-ws/trk, tracker-smoke, GRPC by-URL, lib-remote | RW-09, RW-24 |
| libevent (+evhttp) | (2) `mio` reactor + std timers/mpsc; evhttp → own responder on `httparse`; signals `signal-hook-mio` | ~160 | high | GS all + u7, GRPC incl. HTTP corpus, GW, GPe, GA, GDC | RW-31a-f |
| libutp | keep FFI (no maintained wire-proven crate); safe `Utp` wrapper | ~5 | n/a | GS utp | UNS-09a, BUG-43b |
| jech dht | keep FFI (`mainline` IPv4-only, owns its socket); A11 refactors | ~0 (A11 ~38 elsewhere) | n/a | u7-dht-*, GL dht | BUG-43a, UNS-17a |
| miniupnpc | keep FFI (`igd-next` router parity unprovable in CI); R4 rewrite | ~8 | n/a | docker smoke, seam test | RW-28 |
| shim helpers | (1) std (`LazyLock`, atomics, `Mutex<HashMap>`, slices, `new_cyclic`, `SystemTime`); conc.rs raw lock API after mio | ~40 + ~6 | low | per unit | UNS-01..04, UNS-16, RW-31f |

Not planned (YAGNI, recorded in PD-6): ports of libutp and dht (deps step 8), `igd-next`.
