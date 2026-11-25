# PLAN units, category 3: rewrites (RW)

Part of `docs/audit/PLAN.md`. Each rewrite follows the rewritten-module policy (PLAN.md §4): it may drop the `//|` mapping, records `last-1to1:<sha>` in LEDGER notes, gets a DECISIONS entry with the target design, and keeps every test (tests adapted only where the internal API they call changed, same assertions). Prefer the smallest rewrite that removes the cause; no new abstraction without a second user (KISS/YAGNI). Target designs below are short; the full sketches are in the cited review sections ("Rewrite candidates").

Every RW gate includes G0, GU (count-unsafe does not grow; stated removal) and **GT** (test count ≥ before, same test names, assertion lines unchanged except the adapted call shapes; diff of `EXPECT_*`/`ASSERT_*` lines reviewed). Not repeated per unit.

Line format: **Risk · Gate · Depends · Parallel (conflicts) · Model · Size**.

---

## Data and parsers

### RW-01 `tr_strbuf` (shim R1)
- Design: `tr_strbuf<const N: usize> { buf: Vec<u8> }`, NUL always in spare capacity; `Deref<[u8]>`, `AsRef`, `From`, `Extend`, `fmt::Write`, `c_str() -> &CStr`; one `append<A: AsRef<[u8]>>` + `append_all!`; move = `mem::replace`. Keep `grow_to`, `popdir`.
- Where: `tr_strbuf.rs` (746 lines); ~40 `.c_str()` users.
- Medium · strbuf_test (all incl. `phase6_moved_from_nul_slot_no_panic`), GL · BUG-50a · y · sonnet · M
- Status (B99, D-10520, D-10530): done, landed on port a8ba3a3c (gate docs/audit/batches/B99/GATE.md: PASSED). Code squashed into one commit on B99, last-1to1 d88ae31f; `//|` lines kept. NUL inside the Vec (not spare capacity), tr_strbuf.rs unsafe 0 -> 0. Not built (no user, N-9): `From`, `Extend`, `fmt::Write`, `append_all!` (a fn over `&[&[u8]]` instead). Notes: docs/audit/batches/B99/RW-01-*.

### RW-02 `values.rs` (variant R5)
- Design: `#[repr(u8)]` `MemoryUnits`/`StorageUnits`/`SpeedUnits` as distinct types, `Value<U> { base: u64, PhantomData<U> }` with `std::ops` and derived `Ord`, `to_string() -> String` from one precision table; public names kept as thin aliases.
- Where: `values.rs`.
- Low · values_test, utils_test formatter cases, GRPC `units` · none · y · sonnet · S
- Status: done in part (D-2002, D-636; the rest is RW-02b).

### RW-03 benc parser + variant_benc parse half (variant R1)
- Design: `parse<'a, H: Handler<'a>>(input: &'a [u8], stack, h) -> Result<usize, BencError>`, `BencError` Display = today's messages + errno map, `Context<'a>` with offsets, handler callbacks return `Result<(), Cancel>`; variant_benc uses the owned-stack builder from UNS-12.
- Where: `benc.rs:181-955`; `variant_benc.rs:81-492`; handler impls `torrent_metainfo.rs:1857-1879`, `announcer_http.rs:856-878`.
- Medium · GP (same corpus, same results), benc_test, variant_test, torrent_metainfo_test, GM(benc suites) · BUG-32, UNS-12 · n (variant files) · sonnet · M
- Status: done (D-5110, D-673).

### RW-04 variant_json (variant R2)
- Design: owned-stack builder behind the existing shim reader (MaxDepth kept; move the cap into `Reader`), one recursive `write_value<W: JsonOut>`, `JsonOut` implemented by one macro for Writer and PrettyWriter; NaN/inf → `null` kept; dead `copy` flag removed.
- Where: `variant_json.rs`; `shim/rapidjson.rs:1568-1874` writer duplication.
- Low-medium · GP, GRPC, json_test · RW-03 · n · sonnet · M
- Status: done (D-5120, D-673).

### RW-05 variant API layer (variant R3)
- Design: `enum Val { Empty, Null, Bool, Int, Real, Str(Vec<u8>), StaticStr(&'static [u8]), List, Map }`, `From<T>` replaces `tr_variant__Val`, lifetime-tied accessors, `value_if::<T>` kept as thin generic (no churn at ~395 sites); `tr_variantDict*` become one-line `Option` wrappers; one `begin/end`, `find`, `visit`.
- Where: `variant.rs` (API, not the enum storage semantics).
- Medium · variant_test, serializer_tests, GP, GRPC, GS smoke · BUG-31, UNS-12, RW-04 · n · sonnet · L
- Status: done (D-5400, D-675).

### RW-06 serializer (variant R4)
- Design: `trait Convert { load(&tr_variant) -> Option<Self>; save(&self) -> tr_variant }` with blanket impls; `table_lookup<E>(&[(&[u8], E)], v)` for the six enum converters; `Converters::add` registry kept (`RwLock`); `Field` typed on `Owner`; one recursive tuple macro.
- Where: `serializer.rs` (64 tuple impls, `:725-1813`).
- Medium · serializer_tests, session settings round-trip, GRPC `session-get`/`session-set` byte-identical · BUG-33, BUG-19, RW-05 · n · sonnet · M
- Status: done (D-5410, D-675).

### RW-07 `MetainfoHandler` (metainfo R1)
- Design: `MetainfoHandler<'a> { tm: &'a mut tr_torrent_metainfo, info_span: Option<(usize, usize)> }`, callbacks `Result<(), tr_error>`, key paths in one `const` table of `(&[&[u8]], Action)`, `finish` keeps BUG-26 checks. Removes ~54 unsafe and 64 single-constant impl blocks.
- Where: `torrent_metainfo.rs:590-1880`.
- Medium (.torrent parser; info-hash must not change) · GP (same results incl. BUG-26 deltas), info-hash equality on all assets, torrent_metainfo_test, torrent_magnet_test · RW-03, BUG-26 · y · sonnet · M
- Status: done (D-5130, D-5140, D-673).

### RW-16 `resume.rs` load/save (metainfo R3)
- Design: `load(&mut tr_torrent)`, `save(&tr_torrent)`; one `load_field(map, fields, flag, key, |tor, v| ..)` with range checks (subsumes BUG-28 helper); one per-file list builder/loader with a shared alignment prelude; `FileListAlignment` enum.
- Where: `resume.rs:266-2030`.
- Medium (on-disk format byte-compatible) · GK, resume_test (all upstream + p6), round-trip of reference-written .resume files · UNS-11, BUG-28 · y · sonnet · M
- Status (A56, D-6210): done in A56 (89b3fd27), last-1to1 9f9a6ba0; resume.rs 1998 -> 737 lines, unsafe 2 -> 2. Public API kept; the `load(&mut tr_torrent)` shape is deferred to assembly after RW-27.

### RW-11 `cache.rs` (disk-io R1)
- Design: `Cache { blocks: BTreeMap<(TorId, Block), Vec<u8>>, max_blocks, stats }`, spans via `range`, `read(&mut self, reg, loc, &mut [u8]) -> Result`, write/flush/trim return `Result`, orphan blocks discarded (BUG-35 semantics kept).
- Where: `cache.rs` (648 lines).
- Medium (write ordering, `disk_writes` stats) · differential test writing the same block sequence through old and new cache (files and `disk_writes` equal), GK, GS · BUG-35, UNS-13c · y · sonnet · M
- Status (B41, D-4720): done in B41 (673d0dca), last-1to1 0629ecfd; cache.rs unsafe 4 -> 1. Deferred: callers on the i32 adapters (session.rs, inout.rs, peer_msgs.rs, webseed.rs, move_test.rs); session.rs Cache::new param (cache.004); safe tr_torrents::get (track C).

## Network and web

### RW-08 `net.rs` address core + libc sockets → std/rustix (net-web R3; deps "libc sockets"; RW-31a evutil part)
- Design: `enum tr_address { V4([u8;4]), V6([u8;16]) }` keeping method names; predicates via `Ipv4Addr`/`Ipv6Addr` or one const prefix table; slice compact codecs (from BUG-41); typed `sockaddr_in/in6` conversions; explicit 20-byte `encode/decode_bin_layout` for blocklist `.bin` (D-166); sockets on std `UdpSocket`/`TcpListener`/`TcpStream`, `rustix` for non-blocking connect, TOS/TCLASS, congestion, v6only, buffers; `getifaddrs`/`if_nametoindex` in one safe libc wrapper (`IfAddrs` iterator); `evutil_*` helpers replaced by std (check IPv4-compatible IPv6 formatting against `difftest-lib addr`).
- Where: `net.rs:270-1260, 1550-2130, 2160-2324, 2401-2700`; `blocklist.rs:340-686`; users in peer_mgr, tr_dht, tr_udp, tr_lpd, announcer_*, port_forwarding, rpc_server.
- Medium-high (ripples) · GL (`addr`/`c4`/`c6`), GPe, GK (blocklist .bin both directions), GS (all transports + u7-lpd/dht), net_test tables · BUG-41, UNS-14, UNS-00 · n · sonnet · L
- Status (C58, D-6440): done in 4 commits on C58-RW08 (golden tests, address core on std, sys_net sockets, union -> private [u8; 16]); std + vendored libc, rustix/socket2 not adopted until fds are owned (RW-31); unsafe TOTAL 2993 -> 2943, net.rs 58 -> 4.

### RW-09 `web.rs` core + libcurl FFI → `curl` crate (net-web R1; deps step 5)
- Design: `tr_web { shared: Arc<Shared>, thread }`, `Shared { queue: Mutex<VecDeque<Task>>, cv, deadline: AtomicI64, running: AtomicUsize, mediator: Arc<dyn Mediator+Send+Sync> }`; curl thread owns `Multi`, easy pool, paused map, running `Vec<Box<Task>>`; `curl::easy::Easy2<Handler>` replaces C callbacks and `PRIVATE`; pause via `WriteError::Pause`; ~7 raw calls in one `curl_raw` module (share, `SOCKOPTFUNCTION`, `NETRC_FILE`); mediator snapshot taken on the session thread (NW-B3 kept); invalid URLs complete at once (NW-B2 kept).
- Where: `web.rs:429-2219`; `utils.rs` curl init `:1622-1717`; session mediator `session.rs:3644-3645, 4310-4371, 8120`.
- PORT-01: this unit also takes the curl `setopt` sites with `long` arguments (PORT-01 in `docs/audit/PLAN-units-rustify-dc.md`): typed `c_long` or the curl crate's setter, never i64.
- Medium (pause/resume, deadline, connection reuse) · web_test, GS (tracker-smoke, u7-trk-*, u7-ws-*, u8-*), GRPC (by-URL, blocklist-update, port-test), GDC smoke; shutdown repro of BUG-54 unchanged · UNS-06, BUG-40, BUG-54, UNS-00 · n · sonnet · L
- Status (B60, D-6601): done (web.rs on the curl crate; DEV web.601, 603-605, 607; unsafe web.rs 170 -> 10; reviewed twice, ACCEPT).

### RW-10 `webseed.rs` (net-web R2; U12 carry-over, D-607)
- Design: `tr_webseed_impl { tor_id, tasks: Slab-like Vec<Option<Task>> + free list (no new crate) }`; fetch callbacks capture `(SessionPtr, tor_id, webseed key, task key)` and re-resolve on the session thread; `got_piece_data`/`on_rejection`/`request_blocks(&mut self) -> Vec<tr_peer_event>` published after the borrow; curl-thread data callback sends `(task key, n)` resolved under the session lock. Real raw-pointer removal (not block merging; D-607 lesson).
- Where: `webseed.rs:150-1272` (91 unsafe).
- Medium (throughput, accounting) · GS (u7-ws-*), peer_mgr tests, torrent_metainfo/magnet webseed paths, new Miri webseed unit test · RW-09, BUG-42, UNS-04 · y · sonnet · L
- Status (B60, D-6602): done (webseed.rs slab and Core rewrite; unsafe webseed.rs 92 -> 13; reviewed, two fix-ups, ACCEPT; open: no Miri webseed test, Drop without the session lock).

### RW-28 `tr_upnpPulse` (dht-udp R4)
- Design: `enum UpnpState` with exhaustive match, per-state methods, `Proto::{Tcp,Udp}` loop, one error-log helper; `tr_upnp` owned as `Box`.
- Where: `port_forwarding_upnp.rs:514-800`.
- Medium (no router in CI) · stubbed miniupnpc seam test identical log/results before and after, GDC smoke · BUG-43d, UNS-17b · y · sonnet · M
- Status: done (D-645).

## Peer layer

### RW-12 `handshake.rs` state machine (peer-wire R3)
- Design: `fn step(&mut self, io: &mut tr_peerIo, mediator: &dyn Mediator) -> Step { Read(ReadState) | Done(bool) | Retry }`, typed `State` enum; the `extern` trampoline borrows, steps, drops the borrow, then fires `on_done` once; same shape for `on_error`.
- Where: `handshake.rs` (48 unsafe; `:305-355, 400-2306`).
- Medium (callback order vs peer_mgr) · 11 HandshakeTest cases, GPe (`--modes handshake`), GS (MSE and plaintext both directions, tracker-smoke-utp) · BUG-06, BUG-08, UNS-09a · y · sonnet · M
- Status (A59): done (D-6500)

### RW-13a `peer_msgs` stage 1: typed message writer and ids (peer-wire R4)
- Design: `#[repr(u8)] enum BtMsg/LtepMsg/MetadataMsg` with `TryFrom<u8>`; messages built as byte vectors by a typed writer replacing the 170-line variadic `protocol_send_message` emulation (`:1993-2232`); `process_peer_message` split per id.
- Where: `peer_msgs.rs:543, 701-723, 1993-2232, 3225-3700`.
- Medium · GPe (byte-identical wire), GS · BUG-04, UNS-09b · n · sonnet · M
- Status (A59): done (D-6520)

### RW-13b `peer_msgs` stage 2: event queue
- Design: handlers take `&mut self`, push `tr_peer_event`s into a local `SmallVec`; trampolines (`can_read`, `did_write`, timers) publish after the borrow while holding `keep_alive`; `GotBitfield` re-checked (publishes `&have_`).
- Where: `peer_msgs.rs` raw receivers (`1214, 1333, 1757, 2321, 2384-3225, 3704-4234`).
- Medium-high (event order) · GS, GPe, peer_msgs_test, peer_mgr tests, trace-log diff of event order over a recorded session · RW-13a, BUG-09 · n · sonnet · L
- Status (A63, D-6920): done; peer_msgs.rs unsafe 60 -> 37; raw receivers left: publish, process_peer_message, client_got_block, maybe_send_block_requests, send_ut_pex, reply_to_ltep_handshake, did_write, got_error -> RW-15b.

### RW-14 Wishlist wiring + test fixture (peer-mgr R2, R3)
- Design: `Wishlist { candidates, salter }` with plain `on_*` methods called where the swarm emits today, `next(&mut self, med: &dyn Mediator, n, has_piece)`, `upkeep(&mut self, med)`; delete 15 observables and 24 forwarders; test fixture helpers `make_mediator`, `set_spans`, `run_n`, `get_spans` with every test name, input and `EXPECT_*` kept.
- Where: `peer_mgr_wishlist.rs:640-1160`; `peer_mgr.rs:1999-2100, 3330-3590`; `tests/peer_mgr_wishlist_test.rs` (4778 lines).
- Medium · 41 wishlist tests (pass counts per test equal; mutation check), GS, GM(wishlist test) · BUG-03, UNS-08 · n (peer_mgr.rs) · sonnet · M
- Status (A59): done (D-6530)

### RW-15a peer_mgr ownership: manager-owned swarms (peer-mgr R1 stage 1)
- Design: `tr_peerMgr` owns `HashMap<tr_torrent_id_t, Swarm>`; torrent refers to its swarm by id; `remove_swarm(id)` after doomed (PM-B1 shape kept); swarm holds no back-pointers.
- Where: `peer_mgr.rs:2183-2857, 3656-3909`; `torrent.rs` swarm field.
- High · GS (all), GRPC (`peers`, `peersFrom`), tr_peer_info_test, torrents_test, trace-log diff of rechoke/reconnect/pex decisions · RW-14, BUG-11c, UNS-04 · n · sonnet · L
- Status (B64, D-7000): partial (manager owns the swarms by torrent id, `SwarmBox` in `tr_peerMgr`, torrent finds its swarm by id via `swarm_ptr`; BUG-11c rest done, the wishlist mediator is a borrowed view; `tr_swarm` `tor`/`manager` back-pointers stay for RW-15b/c; peer_mgr.rs unsafe 215 -> 209, torrent.rs 170 -> 170; golden tests `rw15a_regress` 4/4 before and after; reviewed, FIX round fixed in 327184cb).
- Status (A82, D-8812): closed as split -> RW-15e (D-19021 item 5); back-pointers are RW-15e item 6.

### RW-15b peer_mgr event queue drain (stage 2)
- Design: peer events returned/queued (`Vec<PeerEvent>` from RW-13b) and drained by `Swarm::handle(event, ctx)`; no re-entrant callback.
- Where: `peer_mgr.rs:2474-2647` (`peer_callback_bt`), `4025-4190` (`on_handshake_done`).
- High · as RW-15a · RW-15a, RW-13b · n · sonnet · L
- Status (A73, D-7930): partial (cancel walk drains SentCancel after the walk; pulse residual done (raw `unsafe fn` off the trait); peer_callback_bt drain and on_handshake_done homed to RW-15c (a deferred drain changes when wishlist/torrent see GotBlock/Error/Port; on_handshake_done destroys its caller); unsafe peer_msgs 37->37, peer_mgr 209->209, torrent 171->171, +3 in the new test file; golden tests rw15a+rw15b 9/9 before and after, 4 mutations killed; opus review ACCEPT).

### RW-15c peer_mgr pulses with `Ctx` + facade references (stage 3; PM-B9 step 2)
- Design: every pulse/entry `fn x(&mut self, ctx: &mut Ctx)`, timers call `mgr.pulse_*(ctx)` through session-owned closures; `tr_peerMgr*` facade takes `&tr_torrent`/ids (PM-B9 step 2 removes the `unsafe fn` markers of BUG-55b).
- Where: `peer_mgr.rs:5375-6770`, facade fns.
- High · as RW-15a · RW-15b, RW-17 · n · sonnet · L
- Adds (A73, D-7930): peer_callback_bt drain and on_handshake_done from RW-15b; tests for the drained on_sent_cancel and the pulse timeout SentCancel (review gap).
- Status (A75, D-8120): partial (golden tests rw15c 3/3 before and after, 3 mutations killed; GotPort path takes the publishing peer by `&mut`, on_got_port/on_got_port_duplicate_connection safe, peer_mgr.rs unsafe 209 -> 207, total 1866 -> 1866; no deferred event queue: no callback entry has a live swarm reference and every later drain point reorders against upstream; on_handshake_done unchanged (caller destruction safe on can_read/on_error via RW-12 Finish; timer path frees the executing timer closure: finding outside the file set); rest (Ctx pulses, facade, typed dispatch, callback type, on_handshake_done by `&mut`, duplicate-port test) -> RW-15d; note docs/audit/batches/A75/RW-15c-fixer-note.md). Opus review ACCEPT (D-8121); rest homed to RW-15d.

### RW-15d peer_mgr pulses with `Ctx` + facade references, rest of RW-15c (stage 3 rest; PM-B9 step 2)
- Design: as RW-15c (every pulse/entry `fn x(&mut self, ctx: &mut Ctx)`, facade by `&tr_torrent`/ids), plus the rest list of docs/audit/batches/A75/RW-15c-fixer-note.md items 1-6.
- Where: `peer_mgr.rs` (pulses, facade fns, on_handshake_done).
- High · as RW-15a · RW-15c, BUG-83 (before on_handshake_done) · n · opus · L
- Adds (A75, D-8121): golden test for on_got_port_duplicate_connection (no test pins its order); a test that catches a timeout drain moved after the same pulse's new requests.
- Status: partial (A78, D-8410, D-8411); rest -> RW-15e. A78 detail (D-8410): golden tests rw15d 3/3 before and after (duplicate-port GotPort, pulse-timeout re-requests in the same pulse, read facade), 2 mutations killed; typed dispatch `tr_swarm::handle(&mut self, peer, event)` for SentCancel/GotHave*/GotBitfield/GotChoke/SentRequest/GotRej; peer_info_pulse by `&mut self` + `Ctx` (timer calls `pulse_peer_info`); peer_mgr.rs unsafe 207 -> 204, total 1862 -> 1859; bandwidth/reconnect/rechoke pulses, facade rest, callback type and back-pointers need a design change (torrent signals inside the pulses) -> proposed RW-15e; on_handshake_done waits for BUG-83; note docs/audit/batches/A78/RW-15d-fixer-note.md).
### RW-15e peer_mgr pulses by `&mut` + facade rest (stage 3 rest 2)
- Design: bandwidth/reconnect/rechoke pulses by `&mut self, ctx` once their torrent signals and peer teardown no longer re-enter the manager; facade rest GetNextRequests, tr_swarmGetStats, AddPex/AddTorrent wrappers; item 3 callback type (needs a forced line in tools/difftest session_modes.rs); item 6 back-pointers after the pulses.
- Where: `peer_mgr.rs` (bandwidth_pulse :6390, emit :6417; reconnect_pulse :6077; rechoke_pulse :5692, stop_if_seed_limit_reached :5716; facade rest tr_peerMgrGetNextRequests, tr_swarmGetStats, tr_peerMgrAddPex/AddTorrent; item 6 `tr_swarm` tor/manager back-pointers); callers in `peer_msgs.rs`, `webseed.rs`, `torrent.rs`, `session.rs`; `tools/difftest/src/bin/difftest_peer/session_modes.rs` (forced line for item 3).
- High · as RW-15a · RW-15d, BUG-83 (before on_handshake_done) · n · opus · L
- Status: partial (A82, D-8820): done rechoke P phase (`rechokeUploads(&mut tr_swarm, now)`, `updateInterest(&mut tr_swarm)` safe fns; the `&mut tr_swarm` made in rechoke_pulse from the SwarmBox root via `swarm_ptr()`, no manager reference live) and owned id snapshots re-resolved after each callback in rechoke_pulse and bandwidth_pulse (peer_mgr part of the freed-torrent bug); golden tests rw15e 5/5 before and after, filters `rw15 peer_mgr peer_msgs torrent webseed resume` 206/206 before and after, ASan rw15b_regress 16/16 rc 0; peer_mgr.rs unsafe 204 -> 202, total 1833 -> 1831 (production 1324 -> 1322, tests 509 -> 509); no test line changed; rest -> RW-15f, RW-19, RW-27, BUG-86 (proposed) (D-8821; design docs/audit/batches/A82/RW-15e-design.md sec. 5-6, note docs/audit/batches/A82/RW-15e-fixer-note.md).
### RW-15f peer_mgr facade rest and handshake creation by `&mut` (stage 3 rest 3; A82, D-8821)
- Design: (1) `handshake_mediator_` (peer_mgr.rs:3862, built :3653) becomes its own `Box::into_raw` object held by a NonNull field, freed in the manager's drop after `incoming_handshakes` and all swarms; first prove that no `HandshakeMediator` method reads manager memory (handshake.rs:224 `timer_maker`, :312 `torrent`, `allows_dht`, `torrent_from_obfuscated`, `is_peer_known_seed`); then (2) `make_new_peer_connections` (6835; uses :6814) and `tr_peerMgrAddIncoming` (4269; uses :4315) by `&mut self`, the on_done closures capturing the manager root (:3669), never `self as *mut`. (3) `tr_peerMgrAddTorrent` (4783) as `add_torrent(&mut self, tor: *mut tr_torrent)` with the session table's pointer (session.rs:8409) stored in `swarm.tor` and the observer closures (2145-2190), never one derived from a `&mut tr_torrent`. (4) `tr_peerMgrAddPex` (4335) to `fn(&tr_torrent, ..)`, lock via :4342. (5) `tr_peerMgrGetNextRequests` (4010) to `(&tr_torrent, peer, n)`; the webseed argument (webseed.rs:312) stays raw unless no `core.with_peer` on another thread can overlap the call. (6) callback type `PeerSink { Swarm(NonNull<tr_swarm>), Raw(fn, *mut c_void) }` (peer_msgs.rs:77, :1994, :5078; peer_mgr.rs:4067, :3019; webseed.rs constructor); `create_for_swarm`, no line in session_modes.rs; the swarm pointer is a copy of `swarms_[id].0` (:3895) or `swarm_ptr()`, never from `swarm_mut`. (7) reconnect_pulse decide/close split and enforceSessionPeerLimit list without `swarm_ptr`; first a golden test pinning the per-torrent interleave of remove_all_peers/close_bad_peers. (8) `tr_swarmGetStats(&tr_swarm)` (4870; changes test lines c40_regress.rs:156, peer_mgr_wishlist_test.rs:4159, :4161: list under D-697). (9) New/Free owner newtype (3968/3980; unsafe moves into Drop, D-685). (10) `tr_swarm.manager` uses after (1)-(3): :4342, :4759, :5209, :6814, :4315, :5495 (stays a raw read after RW-15e) and :2842 (on_torrent_doomed -> `detach_swarm`, a `&mut tr_peerMgr` made inside any callback that reaches freeTorrent); no RW-15f `&mut tr_peerMgr` method may be live across a path that reaches freeTorrent.
- Where: peer_mgr.rs 2145-2190, 3019, 3640-3700, 3862, 3968-4060, 4067, 4269-4380, 4783-4800, 4870-4890, 5209, 5839-6137, 6800-6880 (lines of port 14f52d22); handshake.rs (read only, unless the mediator type moves); peer_msgs.rs 77, 1994, 5078, GetNextRequests/AddPex call sites; webseed.rs; session.rs 8409 and New/Free sites; resume.rs AddPex sites; tests c40_regress.rs:156, peer_mgr_wishlist_test.rs:4159-4161.
- High · rw15 golden tests, peer_mgr/peer_msgs/webseed tests, GPe, full ASan · RW-15e, BUG-83 (before item 2's on_done path is touched) · n · opus · L
- Status: done (A86, D-9210): items 1-8 and 10 in code commit 5c2493b2 (design docs/audit/batches/A86/RW-15f-design.md round 2, review r2 ACCEPT with LOW 1-5 inline; note docs/audit/batches/A86/RW-15f-code-note.md): mediator in its own MediatorBox (last field), `add_incoming(&mut self)` and `make_new_peer_connections(&mut self)` with on_done capturing `root_`, AddTorrent swarm built with only the raw root live, `tr_peerMgrAddPex(&tr_torrent)`, `tr_peerMgrGetNextRequests(&tr_torrent, &dyn tr_peer)` + `_raw` (webseed), PeerSink (peer_msgs) and `create_for_swarm` (peer_msgs, webseed) with the swarm's `self_root`, `close_and_cull(&mut self)`, `tr_swarmGetStats(&tr_swarm)`, rechokeUploads session via `tor`; no behaviour change; filters `rw15 peer_mgr peer_msgs torrent webseed resume handshake c40 wishlist` 239/239 before and after (same names), ASan rw15b (rw15b-f) 20/20 + rw15a, c40, wishlist rc 0; peer_mgr.rs unsafe 202 -> 181 (added 2, removed 13, merged 10), total 1808 -> 1781 (production 1263 -> 1241, tests 545 -> 540); test lines changed per D-697 (code note sec. 5); item 9 and the `tr_swarm.manager` / session-receiver rests -> RW-19, `tr_torrent::add_pex(&mut self)` -> RW-27 (adds below).

## Torrent, session, announcer

### RW-27 torrent object model remainder (torrent R1)
- Design: what BUG-10/11a-c/12, UNS-05/07 left: raw-receiver `pub unsafe fn`s (DEV torrent.557) become `&mut self` with re-entrant calls moved to the deferred-event list; `verify_done_callback_` plain call (S9); `tr_torrent::init` split (load-resume, dirs, announcer-register, start-decision).
- Where: `torrent.rs:1972-1983, 3771-3824, 4176-4319, 4639-4890, 6142-6152, 7483-7553`.
- Medium-high (observer ordering) · GS, GRPC, torrent/move/rename/resume tests, signal-order trace diff, new session-less Miri tests (M-17..M-21) · BUG-11c, UNS-07 · n · sonnet · L
- Status (A56, D-6220): done for torrent.rs: `set_queue_position` is `&mut self`; `set_metainfo` split with `set_metainfo_raw`; `init` split into four steps; `verify_done_callback_` take/restore helpers; 29 unsafe sites removed (torrent.rs 234 -> 205). Deferred: the four segment-raw receivers (announcer/session re-entry, RW-19/RW-20); `set_metainfo` callers in torrent_magnet.rs (after UNS-11); BUG-11c wishlist-mediator in peer_mgr.rs (track B).
- Adds (A82, D-8821): `&mut tr_torrent` live across synchronous re-entry (RW-15e review B3; Stacked Borrows only, no upstream bug): `do_idle_work_queued(&mut self)` (torrent.rs:1886) across `tr_torrentStop(self)` (:1901) -> stop_now (swarm stop, remove_all_peers, wishlist reading the torrent by raw pointer); `recheck_completeness_queued(&mut self)` (:6464) across onTorrentCompletenessChanged (:6548); `tr_torrentStop(tor: &mut tr_torrent)` (:4497) across the synchronous `stop_now` (run_for_torrent_with :4267, session_thread.rs:584-587). Fix: raw receivers (as stop_if_seed_limit_reached, DEV torrent.557) or end the borrow before the run. Callers in peer_mgr.rs (bandwidth_pulse do_idle_work_queued) need no change (lines of port 14f52d22).
- Status (A85, D-8920): add done in part: `do_idle_work_queued` and `recheck_completeness_queued` (head/tail split at the session callback) take raw receivers, new `stop_ptr` for the idle stop; left `tr_torrentStop(&mut)`, `tr_torrentVerify` (:6574), `set_location` (:6623) and the `&mut self` callers of the recheck -> RW-19 / BUG-55a.
- Adds (A86, D-9210): RW-15f L3: `tr_torrent::add_pex(&mut self)` keeps `&mut tr_torrent` live across tr_peerMgrAddPex while the swarm reads the torrent through `tr_swarm.tor`; becomes `&self` or goes with the announcer/resume callers (with `tr_torrentStop(&mut)`).
- Status (A88, D-19038): no cell left; the open adds (A85 rest: tr_torrentStop(&mut), tr_torrentVerify, set_location, recheck callers; A86 D-9210 add_pex(&mut self)) and item 30 moved to RW-19b.

### RW-17 session C-API takes references (session rewrite 1; SESSION-B2 step 2)
- Design: fns take `&tr_session`/`&mut tr_session`; one `set_in_session_thread(s, impl FnOnce(&mut Settings)+Send)` replaces the four toggle copies and off-thread writes; `tr_sessionInit` returns an owning handle, `tr_sessionClose` consumes it; removes BUG-55a markers.
- Where: `session.rs:4399-7917, 5553-5609, 6870-7177`; callers rpcimpl, daemon, utils, tests.
- Medium (many call sites, compiler-checked; re-entrant callers keep raw receivers until RW-19) · GRPC, GL, session_test, settings_test · BUG-55a, UNS-18 · n · sonnet · L
- Status (A63, D-6930, D-6931): done (partial by design): 85 safe / 34 raw with homes; owned init + channel; toggles deduped; SESSION-B13 and timer_maker homed per D-6931.
- Adds (C87, UNS-19 review 1): the daemon's `on_rpc_callback` StopHandle deref (daemon.rs:636-639) belongs here: `tr_sessionSetRPCCallback` takes `tr_rpc_func` + `*mut c_void` user data, so the RPC callback becomes an owned closure. Also the two `tr_sessionClose` sites (daemon.rs:104 `SessionGuard::drop`, daemon.rs:811 contended config dir in `start()`) go away once `tr_sessionClose` consumes an owning handle.

### RW-18 `setSettings__2` (session rewrite 2)
- Design: `let old = mem::replace(&mut self.settings_, new)`, then `apply_*(&mut self, &old, force) -> Vec<Deferred>` steps (log/dirs, bandwidth, listeners with BUG-14 order, udp, lpd/dht/utp, port forwarding), deferred re-entrant calls run after borrows end; one v4/v6 bind helper.
- Where: `session.rs:5211-5483`.
- Medium (side-effect order) · GS, GDC smoke, GRPC `session-set`, new table test applying each setting · RW-17, BUG-16b · n · sonnet · M
- Status (A75, D-8130): done: field-only steps are `&mut self` helpers (swap_settings, apply_peer_port, emplace_listener via one v4/v6 `rebind_listener`, drop_listeners, udp/dht arg readers, apply_verify_and_bandwidth) between the raw re-entrant calls at their upstream positions (inline, no Deferred list); table test tests::rw18_regress pins the step order, unchanged before/after; session.rs 286 -> 273; rest to RW-19: set_blocklist_enabled `&mut` across the blocklists emit, raw receivers of setSettings/tr_sessionSet. Opus review ACCEPT (D-8131). The `apply_* -> Vec<Deferred>` form of the design is superseded: no `&mut` borrow is open at any re-entrant call, so a deferred list would re-encode the same inline order. `setSettings__2` stays a `pub unsafe fn` raw receiver; it and the raw receivers of setSettings, tr_sessionSet and set_in_session_thread are homed to RW-19.

### RW-19 session construction and ownership (session rewrite 3)
- Design: subsystems receive their context per call (`&mut SessionCore` or a short-lived mediator) instead of storing `*mut tr_session`; thread-crossing callbacks carry one `SessionPtr`; mediators of web, ip_cache, port_forwarding, lpd, dht, announcer_udp, alt_speeds, torrent_queue updated; raw-receiver members (DEV session.553/.100/.101/.051/.052) become `&mut self` once notifications are queued.
- Where: `session.rs:256-843, 2459-2577, 2906-3070, 4108-4382, 8016-8177`.
- High (crosses A06/A10/A11; do last among session units) · full suite, GS, GDC, Miri on newly reachable parts · RW-18, BUG-43a, RW-09 · n · sonnet · L
- Adds (A75, D-8131): raw receivers left by RW-18 (`setSettings__2`, setSettings, tr_sessionSet, set_in_session_thread); `set_blocklist_enabled` (session.rs ~5508) keeps `&mut tr_session`/`&mut Blocklists` alive across `changed_.emit`, whose peer_mgr observer `on_blocklists_changed` (peer_mgr.rs ~3736) reads through raw pointers (pre-existing, Stacked Borrows, read-only): queue the emit after the borrow.
- Adds (A78, D-19013): the rpcimpl.rs session setters `sess_set!`/`sess_get!`/`session_ref`/`session_mut`, the rpcNotify sites and the getTorrents raw pointers (UNS-18 rest).
- Adds (A82, D-8811): RW-17b of D-6931 (Mediator `timer_maker(&self)`, about 18 files, ~0 unsafe) is folded into RW-19 (D-19021 item 4). The announcer `unsafe fn` entries upkeep, onAnnounceDone and onScrapeDone (inline completion re-entry, D-19020) and the now-unused session field `announcer_udp_mediator_` (D-19011) go to RW-19. RW-18 receivers and `set_blocklist_enabled` (D-19008) are listed in the A75 line above. The UNS-18 rpcimpl rests (D-19013, D-8430) and the RW-22 Notify kind (`rpcNotify` raw pointer, D-8420) go to RW-19.
- Adds (A82, D-8821): RW-15e leaves two peer_mgr items that need the swarm lookup off the session. (a) The back-pointer `tr_swarm.tor` (peer_mgr.rs:3372) and its readers: the peer event arms (`tor_of(&self.tor)` in `tr_swarm::handle`, the raw arms of peer_callback_bt), `tr_swarm::unique_lock` (:2127) and `session_lock`, and `s.tor` in rechokeUploads/updateInterest (shared reads after RW-15e). (b) The peer-pulse loop and upkeep stay raw: pumpAllPeers (:6344-6385) -> `tr_peerMsgsImpl::pulse` -> maybe_send_block_requests (peer_msgs.rs:4538) -> tr_peerMgrGetNextRequests -> `swarm_ptr()` (peer_mgr.rs:4017), which reads the manager through `(*session).peer_mgr_`. Precondition: the swarm lookup no longer reads through `session->peer_mgr_` (the torrent or the pulse gets its swarm handle by context), with RW-27 for the torrent receivers. Tests: rw15 golden tests (rw15a-e), GPe, full ASan (lines of port 14f52d22; design docs/audit/batches/A82/RW-15e-design.md sec. 5).
- Adds (D-19027): announcer `*mut tr_session` (the UNS-06 rest) -> RW-19 (D-19027).
- Adds (A86, D-9210): RW-15f item 9: `tr_session__peer_mgr_unique_ptr` holds `PeerMgrBox(NonNull)`; readers get `peer_mgr()`; tr_peerMgrFree becomes the Drop (readers: session.rs 4, torrent.rs 1, peer_mgr.rs 1, tests bug86, wishlist, rw15c, rw15e x3, rw15f x4). RW-15f rests: `tr_swarm.manager` uses on_torrent_started `rechokeSoon` (`&mut tr_peerMgr` inside the started_ emit), on_torrent_doomed `detach_swarm` (inside freeTorrent's doomed_ emit), the PeerStats assert and the AddPex blocklists raw read; the field goes with `tr_swarm.tor`. Session receivers `tr_session::addIncoming(&mut self)` and `addTorrent(&mut self)` keep `&mut tr_session` live across the manager calls (Stacked Borrows only).
- Status (A88, D-9401): done (staged S0-S7, design r3 accepted; stacked gate D-9490). Stages: S0 golden tests rw19_* (12) with base mutations 12/12 killed and Miri base evidence; S1 peer manager freed by its owner's Drop (`tr_peerMgrFree` gone), raw addIncoming/addTorrent; S2 `announcer_udp_mediator_` field gone, RW-17 getters back to `&tr_session`; S3 setSettings/alt-speeds load raw receivers, initImpl head, `Blocklists::set_enabled` split (mutations 3/3, Miri rc 0); S4 `tr_torrentStop`/`tr_torrentSetLocation` take the raw torrent (mutation M5c killed by G5b); S5 RW-17b `TimerMaker::create(&self)` and every `timer_maker()` accessor (DEV timer.001); S6 rpcimpl session setters raw, `sess_get!` and `set_blocklist_enabled` wrapper gone, `tr_torrentVerify` raw (M1g killed); S7 dead `&mut tr_session__AnnouncerUdpMediator` impl removed. Goldens 12 (mutations 12/12 on the base plus a site mutation killed per stage). Unsafe production booked -4 (D-685; 1238 -> 1234 on the pre-B83 base), measured -6; tests 563 -> 607 on that base; final on the stack with UNS-07: 1834 total (production 1218, tests 616) vs C87g 1809 (1240/569). LEFT, with homes: the rests of RW-19b (items per D-19038/D-19043, session `&mut self` across synchronous re-entry, owning Box, queue get_pos/set_pos) and RW-31f items 1, 3 and 12 (per-call session context for mediators, run/queue/lock across threads, timer-callback session storage; RW-19 design r3 R3). Gate on bec3d33d (stacked on C87g 8f34bfb3, valid for 0a65912d per D-19044): G0 1889/0/12 (rc 1 by count-unsafe step only, fixed in 0a65912d), full ASan rc 0 (185 groups), hang loops 90 0/0, GPe rc 0, GRPC 2944/2690/254/29 identical, GS 52/52, GK rc 0. Notes: docs/audit/batches/A88/ (gate-A88g.md, RW-19-code-note.md, RW-19-design.md).
- Status (C100, D-10600 Q1, D-11003): the run/queue/lock part of item 3 (the cross-thread raw forms `queue_session_thread`, `run_in_session_thread`, `unique_lock` and the base/thread lookups of rpc_server, peer_io, tr_udp) is done in RW-31f S4c through the session loop registry (`SessionLoops`, R1 closed). Items 1, 12 and the data part of item 3 (per-call session context in the mediators and the announcer) with their texts above are RW-19c (track A; RW-31f is the prerequisite and has landed). RW-19c wave 2 lines in tr_lpd.rs are now 545-551, 627-651 and 1352 (RW-31f S4b removed two import lines before them). RW-31f also left `tr_session::am_in_session_thread` (session.rs:1909) reading the field (not on a curl-thread path).

### RW-19b protected `&mut` across synchronous re-entry, rests (from A88 RW-19 design r3; D-19038)
- Design: first item 32 (alt-speed `&mut self` method set; most reachable: on_now_timer -> check_scheduler at every schedule flip; cost first the option where `check_scheduler`/`update_scheduler` return the decision, as the pure `scheduler_change` already does, and the raw callers apply it with `set_active__2` on the field place, before seven new `unsafe fn` receivers); then items 15 (set_metainfo via peer_msgs.rs:2392), 16 (`tr_swarm.tor`, pump path), 18 (`rechokeSoon` :4808, `detach_swarm` :2847), 24 (`&mut self` Stop/Verify/set_location/recheck callers), 26 (peer_msgs session `&mut` :2642/:3952/:4207/:4762), 27 (Cache write_block_in/write_contiguous across tr_ioWrite), 28 (tr_ioWrite `&mut tr_torrent` across inline stop) and the item-4 setters; each with a per-path trace and an unsafe budget before code. Also item 30 (moved from RW-27 by D-19038): `init` hands the Box root to `tr_session::addTorrent` (raw receiver across the BUG-86 completeness callback). Also the open RW-27 adds: the A85 rest (`tr_torrentStop(&mut)`, `tr_torrentVerify`, `set_location`, the `&mut self` recheck callers) and the A86 D-9210 add (`tr_torrent::add_pex(&mut self)`).
- Where: `session_alt_speeds.rs`, `session.rs` (addTorrent, session setters), `peer_msgs.rs`, `peer_mgr.rs`, `torrent.rs`, `inout.rs` (tr_ioWrite), the Cache write path.
- High · full suite, ASan, GS, GPe, GRPC, Miri where session-less · RW-19 · n · opus · L
- Status: partial (A92 wave 1, D-9802): S0 goldens, S1 item 32, S2 items 26b/26e/26f, S3a item 35, S3b item 35b, S4 Q/Qs/C6s/L1/L2/A3/26a/25 done; production 1194 -> 1193 (-1 real, peer_mgr.rs; S2's -2 are moves, booked 0, D-685). Open, wave 2: S5 item 30 (+4), S6 items 15/15b (+3..+6), S7 items 24, Start/StartNow, 36, F18, 16-C3 (by-id form per D-19045), S8 items 27, 28, 26d, CL, read-path flush error, S2 own-path error frames (torrent.rs:4479/:4512 at f3c2ce21), S9 webseed peer handle (closes UNS-06b item (d)); BUG-88 runs with wave 2. Closed as sound (D-19045 R5): 18, 26a, 26c, queue set_pos, the 11 item-4 setters; 16 closes when S5 lands. Not done (D-19045 R2): `tr_torrents` owning `Box<tr_torrent>`: an owning Box retags on every move and kills the table/swarm/closure pointers; no soundness gain.
- Status (A95, COORD 95), wave 2: S5 (item 30; item 16 closes with it, D-19045 R5), S6 (15/15b), S7a-S7e (24 + Start/StartNow, 36, F18, 16-C3, files-wanted; D-19050) done on branch A95-RW, gate pending; production unsafe 1164 -> 1194 (+30, all booked per D-19045/D-19050); S8 (27, 28, 26d, CL, read-path flush error, stop_mut/do_idle_work rests) and S9 (webseed handle, UNS-06b (d)) go to wave 3; BUG-88 done (A95).
- Status (A98, COORD 98), wave 3: done. S8a/S8b/S8c (items 27, 28, 26d, CL, read-path flush error, S2 own-path frames; rests stop_mut, do_idle_work, init_files_wanted drain), S9 (webseed handle, UNS-06b (d) closed), S10 (BUG-94) and BUG-91, BUG-93 done; production +10 over the C97 base (S8 +8, S9 +2, S10 0); R1 -> RW-31f, R3 -> A91 RS-04 first step (D-10404, D-10411).
- Adds (A88, D-19043): `tr_torrents` owning `Box<tr_torrent>` with `remove` returning the Box, and queue `get_pos`/`set_pos` (`tr_torrent_queue::get_pos` mutates a cache, needs `&mut`; torrent_queue.rs) from the UNS-07 rest (docs/audit/batches/A88/UNS-07-plan.md).
- Add (D-9702, B89 UNS-06b rest): webseed task raw pointer — `Core::with_peer` `&mut *p` (webseed.rs:259) is the peer identity for the swarm callback and `tr_peerMgrGetNextRequests_raw` (publish :265, on_idle :312) and writes swarm-owned `tr_peer::active_requests` (request_spans :450, on_rejection :491, Step::UnsetRequests :294, on_block :559; swarm reads it via `&sw.webseeds`, peer_mgr.rs:4080); needs a peer handle.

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
- Status (B101, D-10703): S0 done on branch B101-D 399ef734: tests::rw19c_regress 12 goldens pass on 520bd0f3 (3 runs), 23/23 named mutations killed (docs/audit/batches/B101/RW-19c-S0-note.md); test unsafe +32 (design estimate +19; one block per entry call, none merged into helpers); design r2 ddfa7c47 after opus review 1 f07acc64 (ACCEPT WITH CHANGES, MF-1/MF-2 and SF-1..9 applied); S1-S6 wait for the OWNER (D-647 lines, Q1-Q8).
- Status (B101, D-10704, D-10705): S0-S3 done (production -5: S1 -2, S2 -2, S3 -1; goldens 12, mutations 23/23); open, wave 2 after RW-31f lands: S4 (after A91 R3 and RW-31f S4c; 24 test lines + show.rs 639/641 per Q3), S5 (tr_lpd.rs), S6 records; tr_udp_core reader trace open. Booked -5 production (measured -5 for S1-S3; cell measured -15 incl. RS-05 merges, D-10706).
- Item (A91 R3 code review N-1, OWNER via COORD 102, wave 2): rpcimpl `session_mut` forms a whole-session `&mut tr_session` (C6s residual); rpcimpl.rs:331 (38 uses, including rpcimpl.rs:889 `session_mut(session).torrents()`) overlaps a curl-thread `&tr_torrents` read wherever it runs without the session lock, the same SB pattern BUG-94 R3 removed for `tr_torrent` bytes. The form is pre-existing and R3 did not change it, so it is homed here as a wave 2 C6s follow-up, not against R3.
- Status (A106, wave 2): S4 (tr_web owns its mediator), S5 (tr_lpd owns its mediator Box), R (rpcimpl getTorrents/torrentGet through `session_ref()`), U (tr_udp_core `session()` SAFETY text) and the W0 goldens (W1, W2, W4, W4b, W5, W7, W8; 12 mutations killed, `RW-19c-W0-pass.log`, `RW-19c-W0-mutations.log`) done on branch A106-S45. Ran: S4/S5 module tests (`S45-S4-t-*.log`, `S45-S5-t-*.log`), check logs (`S45-*`, `S45b-*`), integration `I1-*`, `I2-*` (`I1-t-rw19c_wave2.log`, `I2-t-rw19c_wave2.log`). Code review RC45 (`RW-19c-wave2-code-review.md`): accept with changes; M1 (tr_lpd.rs:559 SAFETY) and S1/S2 done in S45b (`1fae5200c`, `e3528bb68`), S3 (contract text names closeImplPart2, whoever lands second) has no commit on the branch. S4 test setup lines: `S4-locked-lines.patch` (D-647, applied uncommitted, committed with the rebase onto the test cell). After the rebase onto C100 4d2fb2ff the `rw19c_regress` and `rw19c_wave2_regress` goldens pass in `RB1-tests-lib.log` and `RB1-tests-rw31f.log`. Integrated on the cell branch; DONE: gated on 0ba2ba9a9 (docs/audit/batches/A106/GATE-A114*.md), landed with cell A106 (D-12002).
- Adds (C100, D-10600 Q1): items 1, 12 and the data part of item 3 (the texts moved from RW-19, entry RW-19 above) are this unit's; RW-31f is the prerequisite and has landed the registry (SessionLoops, S4c: run/queue/lock part of item 3 done, R1 closed); tr_lpd.rs reserved lines are 545-551, 627-651, 1352 after RW-31f S4b.
- Status: done (D-12002).

### RW-19d whole-session `&mut tr_session` without the session lock (A106; reach A106-A19d 377b2b3e, design A106-D19d 2852be97, review A106-RD19d 3994031c; OWNER D-19062)
- Design: where another thread reads the session (the curl thread's locked `clamp` field-place read of `torrents_`), no
  thread holds a whole-session `&mut tr_session` without the session lock. Forms per item: narrow to `&` (N), field
  places (F), raw receiver (R, D-19050 form B), or the session lock first where the port already takes it (J, K).
  Scope (D-19062): the 8 class-3 items, on_queue_timer (session.rs:4799 at 15212a09), the raw wrappers
  tr_sessionSetIncompleteDirEnabled and tr_blocklistSetEnabled, and class 4 in upstream form; classes 1 and 2 record only.
- Where: net.rs, peer_io.rs, tr_utp.rs, bandwidth.rs (group A); session.rs, torrent.rs, rpcimpl.rs, shim/conc.rs (test
  hook only) (group B); new tests::rw19d_regress (H1, N1) and tests::rw19d_model (Miri M1-M5); session_test.rs:985 call
  line (D-647, RW-19d-locked-lines.patch until the rebase onto the test cell).
- Status (A106, current): done and run on branch A106-C19d, integrated on the cell branch (I3), rebased onto C100 4d2fb2ff; DONE: gated on 0ba2ba9a9 (docs/audit/batches/A106/GATE-A114*.md), landed with cell A106 (D-12002). Ran: base-fail/head-pass (`C19d-base-fail.log`, `C19d-head-pass.log`: 5 passed 2 ignored), module tests (`C19d-t-session.log`, `-torrent`, `-rpc`, `-net`, `-peer_io`, `-tr_utp`, `-bandwidth`, all ok), Miri SB/TB (`C19d-miri-sb.log`, `C19d-miri-tb.log`, `C19d-miri-ignored.log`: M2-M4 clean, M1 UB under SB only, M5 UB under SB and TB as recorded below), fmt, line-check, devcheck, count-unsafe (`C19d-*.log`); after integration `I3-t-rw19d.log` (1 passed), `I3-miri-sb.log`, `I3-miri-tb.log`, `I3-miri-ignored.log`, `I3-t-*` module logs. Code review RC19d: accept with changes; MUST 1 (M5 rest recorded, `3d30c78ee`) and SHOULD 1 to 5 (`781326d8f`, `591cf952b`) done; MUST 2 (landing order) is the COORD's. Not run after the rebase: Miri and ASan (native lib selection only: `RB1-tests-lib.log`, 309 passed 13 ignored 0 failed). `session_test.rs:985` call line stays in `RW-19d-locked-lines.patch` (applied uncommitted) until the rebase onto the test cell commits it.
- Status (A106, worker 107-C19d, branch A106-C19d on d55e5221, earlier, kept): coded. Production unsafe +6 (D-19062 Q1 form): tr_utp.rs
  +3 (restart_timer `unsafe fn` and one block per operation), session.rs +2 (getBandwidthGroup `unsafe fn` and its body
  block), rpcimpl.rs +1 (groupSet); every other item 0 (K by the session lock, J by the lock taken first). DEV net.032,
  tr_utp.013, bandwidth.011, session.623 (field places: on_queue_timer, on_save_timer, closeImplPart2), session.624
  (shared receivers: update_bandwidth, verify_remove, tr_sessionGetAllTorrents), session.625 (getBandwidthGroup raw);
  CORRECTION session.405, 605, 609 (K lock) and 620 (S4 contract closed; BUG-100 and BUG-101 named as open windows).
  Evidence and Miri results: docs/audit/batches/A106/C19d-*.log. Not gated, not reviewed (opus code review owed).
- Left as is (recorded, D-19062): the 38 C-API functions that keep `session: &mut tr_session`, because each writes a
  plain session field (or an rpc_server field, or a callback slot) that `&self` cannot write, and the field-level form
  needs a raw-pointer C-API layer (about 60 locked test call lines, +14 or more production unsafe); in this
  repository's production code each is reached only from the RPC handlers under the session lock on the session thread,
  or from tests: tr_sessionSetEncryption, tr_sessionSetIncompleteFileNamingEnabled, tr_sessionSetPeerPortRandomOnStart,
  tr_sessionSetRatioLimited, tr_sessionSetRatioLimit, tr_sessionSetIdleLimited, tr_sessionSetIdleLimit,
  tr_sessionSetPeerLimit, tr_sessionSetPeerLimitPerTorrent, tr_sessionSetPaused, tr_sessionSetDeleteSource,
  tr_sessionSetCompleteVerifyEnabled, tr_sessionSetQueueSize, tr_sessionSetQueueEnabled,
  tr_sessionSetQueueStalledMinutes, tr_sessionSetQueueStalledEnabled (one plain settings_ field each);
  tr_sessionLimitSpeed, tr_sessionSetAltSpeed_KBps, tr_sessionSetSpeedLimit_KBps (settings_/alt_speeds_ write, then
  update_bandwidth, which now needs only `&`); tr_sessionSetDownloadDir, tr_sessionSetIncompleteDir,
  tr_sessionSetScriptEnabled, tr_sessionSetScript, tr_blocklistSetURL (setters plus the D-111(b) C-string copies);
  tr_sessionSetAltSpeedFunc, tr_sessionSetQueueStartCallback, tr_sessionSetRatioLimitHitCallback,
  tr_sessionSetIdleLimitHitCallback, tr_sessionSetMetadataCallback, tr_sessionSetCompletenessCallback (a callback slot;
  read on the session thread without the lock, as upstream); tr_sessionSetRPCWhitelist,
  tr_sessionSetRPCWhitelistEnabled, tr_sessionSetRPCPassword, tr_sessionSetRPCUsername,
  tr_sessionSetRPCPasswordEnabled, tr_sessionSetAntiBruteForceThreshold, tr_sessionSetAntiBruteForceEnabled
  (rpc_server_ setters are `&mut self`; narrowing needs interior mutability in tr_rpc_server, DEV session.402);
  tr_sessionClearStats (`stats().clear()`). Plus the 7 methods reached only through them and the 4 with no production
  caller (torrent_queue, useAnnounceIP__2, add_file_created, setDefaultTrackers). Upstream takes the session lock in
  none of them (session.cc takes it only at 348, 466, 612, 756, 798, 1870).
- Rests (Q6, recorded; open, BUG-106, fixed in cell A106): the whole-object shared borrows on the
  daemon main thread (daemon.rs:82, 334, 920 `SessionRef::as_ref`; torrent.rs:4990, 5001, 5030, 5051 and 6985 `session_ref()`/
  `session_ref().top_bandwidth_`) and the class-1 overlap with the daemon thread. M5 models production UB today, in both
  directions, in the daemon with a watch dir (daemon.rs:359 tr_torrentNew -> tr_torrent::init, lock held), UB under SB and TB,
  older than RW-19d (before it the session thread formed a whole-session `&mut`, the M1 shape, which is worse): (a) the session
  thread's unlocked protected `&tr_session` (tr_utp.rs:297 allowsUTP, net.rs:1777 and 2047, session.rs:3723 update_bandwidth and
  7823 verify_remove) against the daemon thread's locked field writes (session.rs:8337 torrents_.add, 8341 torrent_queue_.add,
  7188/7204 getBandwidthGroup, torrent.rs:5173 announcer_.as_mut); (b) the daemon thread's shared retags (torrent.rs:4990, 5001,
  5030, 5051, 6985; daemon.rs:57/82/334/920) against the session thread's unlocked field writes (e.g. session.rs:4930
  session_stats_.save_if_dirty). Miri on the models (C19d-miri-sb.log, -tb.log, -ignored.log): M2, M3, M4
  clean under SB and TB; M1 (base form) UB under SB (foreign read of a protected Unique), clean under TB; M5 (this
  rest's shape: a protected whole-object `&` next to another thread's field write under the lock) UB under SB and also
  under TB ("write access ... is forbidden"), so the rest is not SB-only (review S1 confirmed); R1 of the design
  is corrected to match. BUG-103 (torrents_ read without the lock in the save and queue timers) is a
  separate unit on top of this branch.

### RW-20 announcer core (announcer R1; ANNOUNCER-B8 step 2)
- Design: announcer owns `HashMap<tr_torrent_id_t, TorrentAnnouncer>` (tiers + callback); `Tier { trackers: Vec<Tracker>, current: Option<usize> }`; scrape info by URL key; `onAnnounceDone/onScrapeDone(&mut self) -> Vec<(tor_id, event)>` dispatched after the borrow in the same order; transport callbacks capture `(info_hash, tier_id)`; typed enums; timer posts a tick.
- Where: `announcer.rs` (175 blocks + 14 `unsafe fn`).
- Medium (event order on re-entry, stop flush at shutdown, `resetTorrent` timing) · GS (tracker-smoke, -utp, u8-*), GRPC (`trackerStats`, `manualAnnounceTime`), GPe, announcer_test, new Miri state-machine suite with mock transports; BUG-54 shutdown repro unchanged · BUG-23, BUG-24, UNS-10, BUG-11c · n · sonnet · L
- Status (B57, D-6310): partial. Torrent-facing announcer fns and trait start/stop take `&tr_torrent`; tiers built without raw Box round trips; raw receivers kept for announce/scrape/flushCloseMessages/upkeep (UDP re-entry) and `*mut tr_torrent` for add/reset/remove. Rest (id-keyed state, deferred event dispatch, transport seam for a stop-flush test) open.
- Status (B60, D-6610): partial. Done: deferred event dispatch (publish helpers push events, `publish_helpers::dispatch` after the tier borrow; six tier re-derives gone in onAnnounceDone); `torrent_announcer_of` replaces four raw reads; test-only `announce_test_sink` seam; announcer.rs unsafe 133 -> 102, total 2627 -> 2597. Open: id-keyed HashMap (needs the `torrent_announcer` field removed in track A files), raw receivers of announce/scrape/flushCloseMessages/upkeep, `*mut tr_torrent` of add/reset/remove, `*mut tr_tier` lists in multiscrape/tierAnnounce/scrapeAndAnnounceMore.
- Status (B65, D-7100): partial. Done: id-keyed announcer state (`HashMap<tr_torrent_id_t, Box<tr_torrent_announcer>>`, the torrent field removed), safe add/reset/remove on `&tr_torrent`, tier walks by (tor id, tier index), `tr_tier.tor` as id plus session lookup; announcer.rs unsafe 102 -> 82. Open: raw receivers of announce/scrape/flushCloseMessages/upkeep/startShutdown/onAnnounceDone/onScrapeDone (UDP completions re-enter synchronously; home: RW-21 with a deferred transport tick).
- Status (B79, D-8500): rest done without a timer. Bodies of announce/scrape/flushCloseMessages/startShutdown/multiscrape/tierAnnounce run under `&mut self`; completion gate (depth counter + FIFO) delivers completions at the upstream point; the raw walks, `has_callback`/`dispatch` and session -> root -> impl lookups are gone. Left by necessity: `upkeep` (announcer.rs:3680), `onAnnounceDone` (2502), `onScrapeDone` (3088) as `unsafe fn` over `*mut Self` (inline completion re-entry; home RW-19). announcer.rs unsafe 82 -> 68.

### RW-21 UDP tracker (announcer R2)
- Design: `tau_tracker` with `&mut self`, requests in `VecDeque`, one generic `process<T: Request>(&mut VecDeque<T>, f) -> Vec<Completion>` replacing the four walks; completions run after mutation; `Rc<RefCell<AnnounceData>>`; DNS with owned inputs and `Send+Sync` resolver; `tau_action_t: TryFrom<u32>`.
- Where: `announcer_udp.rs` (107 blocks + 11 `unsafe fn`).
- Medium · announcer_udp_test (19, Miri-clean), GS (tracker-smoke-utp), `ut_udp.sh slow-announce`, wire-capture differential vs reference · BUG-25, UNS-10 · y (RW-20 different file) · sonnet · M
- Status (B57, D-6320, D-6321): done except the parts of D-102(a)/(b) superseded for announcer_udp.rs (see D-6320); `TryFrom<u32>` for `tau_action_t` dropped; DNS stays on `getaddrinfo` (D-6321).
- Adds (A78, D-19013): the `*const [u8]` sitename/scheme fields of rpcimpl.rs (UNS-18 rest).
- Status adds (B83, D-9131): done; rpcimpl sitename/scheme read by address-offset sub-slice of the borrowed base, no unsafe (rpcimpl 30 -> 28, removed); magnet scheme falls back to empty (not a curl scheme, same wire); golden tests::rs07b_sitename_golden

## RPC and CLI

### RW-22 rpcimpl handler layer (rpc R1)
- Design: `type Sync = fn(&mut tr_session, &Map) -> Result<Map, RpcError>`, async handlers get an owned `Pending`; `arg<T: TryFrom<i64>>` (from BUG-19) everywhere; torrentSet parses into `TorrentSetArgs` first; handler and accessor tables in a `LazyLock` built from `macro_rules!` rows `(key, getter, setter)`; `RpcError { code, message }`; one table for supported torrent-get keys.
- Where: `rpcimpl.rs:430-600, 1301-1660, 2186-2440, 3139-3310, 3670-4746, 5038-5336`.
- Medium (response bytes: key order, error strings, Tr4 conversion) · GRPC (all 39 groups; only recorded deviations differ), rpc_test, api_compat_test, phase6_regress, X-DEBUG-ASSERTS probes · BUG-19, UNS-18, RW-17 · n · sonnet · L
- Status (A78, D-8420): done (partial by design), last-1to1 781c5593: `//|` mapping dropped; `RpcError`/`RpcResult` (error carries `data` for free-space), `SyncFn::{Session,Notify}` + `handler_table!` rows, owned `Box<Pending>` for async, `arg::<T>`, `TorrentSetArgs` parse-then-apply, one `TORRENT_FIELDS` table, `session_rows!` accessor rows; 65 golden responses (tests::rw22_regress) pass before and after, no existing test line changed; unsafe rpcimpl.rs 34 -> 33 (0 removed, 1 moved into session_mut). Session kind (`&mut tr_session` per call): free_space, group_get/set, session_get, session_stats; Notify kind keeps the raw pointer (rpcNotify re-entry, `tor.session`): home RW-19. Rest: sess_set!/sess_get!/session_ref/session_mut, getTorrents raw pointers, TorrentAddArgs (UNS-18 rest). Finding: group_set speed limits not range-checked (-1 -> 18446744073709552). Notes: docs/audit/batches/A78/RW-22-fixer-note.md

### RW-23 rpc_server ownership (rpc R2)
- Design: `Rc<Inner>` with `Cell` counters and `RefCell` evhttp state never borrowed across a libevent call; `Weak::into_raw` as the only trampoline pointer; reply closures and retry timer capture `Weak`; `start_server(&self)` after construction; `EvRequest` wrapper with null checks (prepares RW-31d).
- Where: `rpc_server.rs:1277-2549`.
- Medium (shutdown order, reply inside callback) · GRPC (HTTP status/header groups), GW, rpc_test, GDC smoke, GA shutdown test · BUG-21, BUG-20 · y · sonnet · M
- Status (A35, D-4110): done; gates in the A35 cell gate.

### RW-24 `transmission-remote` (utils-daemon R1; curl crate for remote)
- Design: typed getopt `enum Opt`; one static table `(Opt, mode mask, Target, key, ValueKind)` for session-set/torrent-set arms incl. on/off pairs; `send_request(method, params, id) -> Result`; `print_field`/`yes_no`/`fmt_limit`; bounded `flush` loop; `Mode` bitflags (own consts, no crate); curl via the `curl` crate.
- Where: `crates/utils/src/remote.rs` (6930 lines).
- PORT-01: this unit also takes the curl `setopt` sites with `long` arguments (PORT-01 in `docs/audit/PLAN-units-rustify-dc.md`): typed `c_long` or the curl crate's setter, never i64.
- Medium (output bytes are the contract) · GL (`tools/difftest/lib-remote.sh` byte diff vs reference), GRPC, new golden tests for `-i`/`-l`/`-si`/`-st` against recorded stub responses · BUG-51b, UNS-19, RW-09 · y · sonnet · L
- Status (B64, D-7010): done on the `curl` crate (tr-curl-sys removed, link test re-homed in crates/utils/tests/rw24_curl_link.rs); remote.rs rewritten (`//@ rewritten-from:`, 1:1 mapping dropped; SET_OPTS table, send_request, bounded flush); PORT-01 remote.rs rows done; unsafe remote.rs 64 -> 6 (58 removed, 0 moved; utils.rs and announcer_http.rs moved to curl_sys, not removed); TOTAL 2116 -> 2058; 36 golden tests (before and after logs); two review rounds (FIX, then ACCEPT). Deferred: typed `enum Opt` for the getopt arms (integer codes kept), `send_request -> Result` (c_int status kept), `print_field`/`fmt_limit` helpers, `libc::isdigit` at remote.rs:669 (could be `is_ascii_digit`), the 3 shim copy_n/OutputIt and 2 format_date shim sites (home: shim removal), stale `tools/u10d/Cargo.lock` (own workspace, already stale before RW-24; needs its own regenerate).

### RW-25 daemon (utils-daemon R2)
- Design: `DaemonRt` (Cell fields, stable Box) with one trampoline per C callback; `start -> Result<(), StartError>` with guards `EventBase`, `SignalFd(OwnedFd)`, `Session` (Drop saves+closes), `PidFile`; `parse_args` table for ~20 toggles; `spawn/init -> Result`; rustix `setsid/umask/dup2`, keep `fork/_exit`.
- Where: `crates/daemon/src/daemon.rs:839-2228`; `daemon_posix.rs`.
- Medium (shutdown order: save, close, pidfile; SIGHUP/RPC close re-entrancy) · GDC smoke (start, SIGTERM exit 0, `Closing transmission session... done.`), GRPC, GS, new daemon tests (`--dump-settings` golden, pidfile, SIGHUP reload, lock-contended exit code) · BUG-52, UNS-19 · y · sonnet · M
- Status (C61, D-6730): done; gates in the C61 cell gate. Deferred: residual cross-thread loopexit race on the event base at shutdown (daemon.257), not narrowed further.

### RW-26 transmission-edit announce walkers (utils-daemon R3)
- Design: one `for_each_tracker(&mut metainfo, |tier, node| -> Action { Keep, Replace(Vec), Remove })`, typed getopt enum, empty-needle guard kept.
- Where: `crates/utils/src/edit.rs:262-546`.
- Low · `tests/p6_u18_utils.rs`, `tests/p6_ud_edit.rs`, new golden tests for `-r/-d/-a` on multi-tier fixtures · BUG-51a · y · sonnet · S
- Status (B41, D-4730): done in B41 (320109ed), last-1to1 0629ecfd; edit.rs unsafe 2 -> 2. Deferred: none.

## Test and script infrastructure

### RW-29 `tests/test_fixtures.rs` helpers (shim R4)
- Design: std `fs`/`env` helpers returning `Result`, one `wait_until(deadline, pump)`, verify notifier `Arc<(Mutex<Vec<_>>, Condvar)>`, `Option<&mut Map>` settings; `//|` lines kept where line-check requires.
- Where: `tests/test_fixtures.rs` (48 unsafe).
- Low · whole libtransmission suite · BUG-50c, UNS-16 · n (every test file imports it: run alone) · sonnet · M
- Adds (D-19027): test_fixtures `depthFirstWalk`, `rimraf`, `blockingFileWrite` and `sync()` (the UNS-16 rests) -> RW-29 (D-19027).
- Status: done (D-9701, D-9790: B89 gate passed, RW-29).

### RW-30 `scripts/soak-long.sh` (tools R1)
- Design: `soak.sh` takes `PROJ`, data root, image tags, `SOAK_TIMEOUT` from env; `soak-long.sh` is a ~10-line wrapper that snapshots images/binary/tools; compose parametrised by env (no sed).
- Where: `scripts/soak-long.sh`, `scripts/soak.sh`, `docker/soak/compose.yml`.
- Low-medium · `SOAK_TIMEOUT=600` run through both entry points: compose/info/status diff empty except intended; output paths `target/soak-long`, `ci-logs/soak-long` unchanged · HK-07, HK-08 · y · sonnet · S
- Status: done (D-637: RW-30 closed on `port`).

## libevent → mio (deps step 7, PD-7). Last in category 3.

Go/no-go: after RW-31b the OWNER's COORD compares GS, GPe, GRPC and a 30-minute local soak-like run (not the multi-day soak) against the pre-bridge HEAD. Any unexplained regression stops the series at RW-31b (the bridge stays, the rest is recorded as not done with the reason).

### RW-31a evutil helpers → std
- What: `evutil_make_socket_nonblocking`, `evutil_inet_ntop/pton`, `evutil_socketpair`, closesocket → std (`set_nonblocking`, `IpAddr` with the IPv4-compatible-IPv6 special case, `UnixStream::pair`, `OwnedFd`).
- Where: 7 `inet_ntop` sites, 9 nonblocking sites, net.rs/session/rpc_server/tr_udp/tr_lpd.
- Low-medium · GL `addr`, GPe, GS · RW-08 · y · sonnet · S
- Status (C61, D-6710/D-6720): done; gates in the C61 cell gate. Deferred: none.

### RW-31b bridge: `mio::Poll` inside libevent; timers, utils_ev, tr_udp, tr_lpd
- What: register the `mio::Poll` epoll fd as one libevent read event; std `BinaryHeap` deadline queue drives the poll timeout; move timer_ev/utils_ev (with DHT-UDP R1/R2 shapes), tr_udp, tr_lpd to tokens.
- Where: `timer_ev.rs`, `timer.rs`, `utils_ev.rs`, `tr_udp.rs`, `tr_lpd.rs`, `session_thread.rs` registration.
- High (timer ordering) · GS (all + u7), timer_test, GPe, GA · RW-31a, BUG-16a, BUG-43a, UNS-00 · n · sonnet · L
- Status (C61, D-6710/D-6720): done; gates in the C61 cell gate. Deferred: utils_ev.rs and session_thread.rs evthread registration to RW-31f; tr_utp, peer_io/listener sockets and watchdir to RW-31c; evhttp to RW-31d; signals to RW-31e. Go/no-go (PD-7) open for the OWNER.

### RW-31b2 timer_ev.rs bridge interest API
- What: micro-unit of track C, before RW-31d phase 2 (stage S2) and RW-31c's peer_io stage. The bridge takes the interest API that the mio-side responder needs: register (not reregister) after None; WRITABLE interest only while output is pending; the watch is dropped before the socket closes. dispatch_ready changes for every source.
- Where: `crates/libtransmission/src/timer_ev.rs` (bridge), its callers in the mio sources.
- Gates: G0, timer_test, bridge tests, tr_udp/lpd/watchdir, and the 90 container hang loops (D-19029 (4)).
- High (timer ordering, fd lifetime) · G0, timer_test, bridge tests, tr_udp/lpd/watchdir, 90 hang loops · RW-31b · n · sonnet · S
- Adds (D-19048 Q1): OWNER ruling on the bridge interest API; the micro-unit is entered on track C.
- Status (C97, COORD 97, D-10301 (A)): **closed**, no code stage. Delivered by RW-31c W3 (`IoWatch`, D-10030); evidence is the existing IoWatch tests (`rw31c_bridge_io`). No timer_ev.rs edit. Reopens only by an OWNER range.

### RW-31c watchdir_inotify, session bound sockets, peer_io on mio
- Status (B94, D-10040): done in three stages (W1 watchdir_inotify on the bridge, W2 BoundSocket, W3 peer_io readiness via bridge io sources with weak-capturing closures); design docs/audit/batches/B94/RW-31c-design.md r4; UB-peer_io-002 fixed for TCP, residual HK-32; gate docs/audit/batches/B94/GATE.md.
- What: inotify via `rustix::fs::inotify`; listener sockets and peer_io read/write readiness as mio sources; `event_new/add/del` gone from these modules.
- Where: `watchdir_inotify.rs`; `session.rs:4476-4516`; `peer_io.rs:1152-1155, 1700-1782`.
- High · GS (u8-watch, all transports), GPe, watchdir_test · RW-31b, UNS-09a · n · sonnet · L

### RW-31d evhttp → own HTTP/1.1 responder on `httparse`
- What: reproduce evhttp framing and defaults (`Content-Type: text/html; charset=ISO-8859-1` default, 405/501, body limit, keep-alive/close, unix-socket listener `rpc_server.rs:1890`) on the mio loop; uses the RW-23 `EvRequest` seam.
- Where: `rpc_server.rs` (~57 libevent calls).
- Test-first (user, D-697): the tests of the old code (libevent's http tests for the evhttp paths we use, and our tests through the RPC server) are migrated to Rust first and pass on the evhttp build; then the responder is written and passes them unmodified; tests may be added, never removed; every changed line of an existing test is listed with its reason in the unit's record; the unit still waits for the PD-7 GO (NO-GO for now, D-694).
- High (HTTP edge cases) · GRPC (incl. HTTP-level corpus), GW, GDC smoke · RW-31b, RW-23 · y · sonnet · L
- Adds (D-19041): flush pending RPC replies before the RPC server is freed at session close (session_close reply lost in the window of DEV daemon.259, UB-daemon-001); its test is migrated first and passes on the evhttp build (D-697).
- Adds (A92, D-19045): `tr_rpc_response_func` becomes `+ Send` (reaches rpc_server.rs), which removes the `AssertSend` left at the rpcimpl.rs torrentRenamePath caller by UNS-07b. Moved to RW-31d-U (D-19048).
- D-19048: Q11 flush in Drop with a fixed 1-s cap, no session.rs edit, DEVIATIONS row in phase 2, W22 must pass 50/50; Q12 reuse an existing getaddrinfo wrapper if the tree has one, new sys_getaddrinfo (+3 unsafe) only if the review finds none; Q7 the five evhttp white-box tests moved onto the tests-only seam http_test_seam (25e45cba), bodies unmodified in phase 2.
- Status (C90, COORD 93): phase 1 done on branch C90-T: 157 black-box tests in `tests/rw31d_*.rs` (inventory `docs/audit/batches/C90/RW-31d-test-inventory.md`, notes `RW-31d-phase1-notes.md`) pass on the evhttp build except W22 (flush-before-free, UB-daemon-001), marked `cfg_attr(rw31d_evhttp, ignore)` with the cfg emitted by `crates/libtransmission/build.rs`; phase 2 removes only that emit line. BUG-90 fixed first. Design note r3 on branch C90-D (`docs/audit/batches/C90/RW-31d-design.md`, reviews 1 and 2); OWNER questions Q1, Q7, Q8, Q11, Q12 open.
- Status (C97, COORD 97, D-10301..D-10303): **phase 2 code complete** on branch C97 (base bef0bea9; design r4 67d02f91). Stages: S1t 3153b058 (N1-N7 on the evhttp build); S1 f757cf86, review fixes d63b1897; S1g d5df48c3 (`sys_getaddrinfo`, +3 unsafe); S2 ff75132f and e7d61f22; S3 a280426c (the switch: evhttp gone, rpc_server.rs unsafe 50 -> 8); S3 reviews 49c184c1 (code, ACCEPT WITH CHANGES) and e5656a51 (drop, ACCEPT); S4 eb4fd825 (D-19041 flush, W22 enabled, build.rs cfg line removed); S5 4949cef6 (`Send` ReplyToken, rule R1). S5 review: pending. Records (S6) on branch C97-P: DEVIATIONS rows, unit record `docs/audit/batches/C97/RW-31d-unit-record.md`. Gates (G0, GRPC, GW, 90 hang loops in the reduced form, D-10302) are COORD work, not run in this unit.

### RW-31d-U tr_rpc_response_func: Send
- What: `tr_rpc_response_func` becomes `+ Send` (D-19048 Q8, replaces the D-19045 add of RW-31d). One atomic commit: `rpcimpl.rs`, 10 test files, and the `tr_rpc_idle_data` literal. `tr_ctor` is not Send (torrent_ctor.rs:534), so the AssertSend is narrowed to torrent-add-by-URL; unsafe delta 0.
- Where: `crates/libtransmission/src/rpcimpl.rs`, 10 test files, `tr_rpc_idle_data` literal.
- Exception: the changed test lines are listed in the unit record as an OWNER-accepted exception (D-19048 Q8).
- High · G0, GRPC, the 10 changed test files · RW-31d-U prerequisites: none beyond RW-31b · n · sonnet · S
- Status (C97, D-10303): **done (C97 landed 7123c407, D-19055)**. Starts only after track A's wave 2 lands on `port` (D-10303); READ only until then; ranges re-taken from `port` at that time. Unsafe delta is **-1** (D-10301 (C): the rpcimpl.rs:1267 `AssertSend` goes once the reply closure is `Send`; the `ManuallyDrop` leak stays and is recorded). The "unsafe delta 0" in What above is superseded by this line.

### RW-31e daemon signals on `signal-hook-mio`
- What: replace `signalfd`/`event_new` signal handling; event base guard goes.
- Where: `crates/daemon/src/daemon.rs`, `daemon_posix.rs`.
- Medium · GDC smoke (SIGTERM, SIGHUP), daemon tests from RW-25 · RW-31b, RW-25 · y · sonnet · M
- Status (C87, D-9301/D-9302): done. Signals on signal-hook-mio (main blocks HUP/INT/TERM, parked `tr-signals` thread, daemon mio::Poll); StopHandle = atomic flag + Waker. The daemon libevent base is lock-enabled and stays on libevent; its remaining libevent sites moved to RW-31f.

### RW-31f flip the driver; drop evthread and `tr-libevent-sys`
- What (corrected in S5; the C87 text named `mio::Poll` directly and deleting `shim::Mutex::lock_raw`): a Rust event loop, `ev_loop.rs` (epoll through `mio::Poll` with a `Waker`, its own timer heap and activation queue, a libevent-compatible subset `evcompat` for the daemon, difftest and the tests), replaces libevent on the session thread, the daemon and every `EvTimerMaker`/`FdWatch`/`IoWatch`; cross-thread work is an activation of the loop (replaces `event_active`, `session_thread.rs:533`); delete the evthread lock/condition callbacks (`tr_evthread_init` stays a no-op entry) and `RecursiveMutex::lock_raw/unlock_raw/try_lock_raw` (`shim/conc.rs:285-294`); the `shim::Mutex::lock_raw/unlock_raw` raw API and its test `raw_lock_unlock_across_calls` STAY (D-10600 Q3; a DC-02 candidate if left without production callers); `tr-libevent-sys` leaves the workspace as a non-member crate with its original C tests (D-10601 Q-A; final fate DC-04; behaviour gated by the rw31f goldens, GS/GRPC).
- Where: `session_thread.rs`, `shim/conc.rs`, `Cargo.toml` files, `crates/tr-libevent-sys`.
- High · full G-set: G0, GS (all + u7), GRPC, GW, GPe, GL, GK, GA, GDC NO_CACHE · RW-31c, RW-31d, RW-31e · n · sonnet · L
- Status (C87, UNS-19 review 1): daemon sites not in "Where" and still to do here: `crates/daemon/src/daemon.rs` event_base_new/dispatch/free (118, 126, 133), event_del/free (144-145), `periodic_update_cb` deref (632-633), event_new/add (885, 894); `crates/daemon/src/daemon_posix.rs` `poll_fd_cb` libevent callback (92, 94, 96), `event_base_loopexit` (119), event_del/free (135-136), event_new/add on the mio poll-fd event (184, 189). The daemon base runs on libevent until this unit.
- Adds (A88, D-19038): per-call session context for mediators (item 1), the cross-thread run/queue/lock raw forms (item 3) and the announcer's stored `*mut tr_session` (item 12, from D-19027) need the driver to own the session.
- Adds (B94, D-10017): driver-coupled RS-12 spots left untouched: tr_udp.rs `event_callback` (the `match` on the first bytes of a packet, `if let` for dht_/announcer_udp_) and the `watch_udp_socket`/`event_add_or_close`/`FdWatch` registration in `tr_udp_core::new`, with the `open_udp_socket(family)` twin helper that shares it; tr_lpd.rs `onCanRead` and its registration in `initImpl` (event_new/event_add) -> RW-31f (D-10017).
- Add (A98, D-10404): residual R1 of BUG-94/S10: the curl thread retags `&mut session_thread_` (same pattern as DEV session.603); docs/audit/batches/A98/BUG-94-S10-design.md (branch A98-D10).
- Status (C100, COORD 104, D-10600..D-10611, D-11000..D-11003): done in stages S0-S4d (landed, D-11800, D-19067). S0 goldens (50 tests, D-10602), S1 `ev_loop.rs` beside libevent (D-10609), S2 the flip (D-11000; mutations 26/26, T 10/10, R 15/15), S3 `tr-libevent-sys` non-member crate (D-11001; workspace 2337 -> 2334 = the 3 link.rs tests, all with counterparts), S4b tr_udp `on_readable` and the tr_lpd closure, S4a daemon main loop native, S4c session loop registry (R1 closed; the run/queue/lock part of RW-19 item 3 done), S4d getaddrinfo (D-11002, D-11003). Unsafe 1948 -> 2015 on port 34b6d4e3: production -38 (design -39), tests +105 (design about +57: S0 +47, S1 unit tests +43, S4 modules +15); per file in docs/audit/batches/C100/RW-31f-unit-record.md sec. 2. Loop entries and timeval functions are `unsafe fn` under the loop-thread contract (D-10603). RW-19 items 1, 12 and the data part of item 3 are RW-19c (track A, D-10600 Q1; RW-31f is its prerequisite). The BUG-95 soundness gap of the safe timer API is opened (D-10604, home A94 step 1). RS-12 `open_udp_socket` skipped. Record: docs/audit/batches/C100/RW-31f-unit-record.md (stage records S0-S4d beside it); DEV rows partly waiting for code anchors (record sec. 9).

### RW-02b `values.rs`, rest of RW-02 (D-636)
- Design: the part of RW-02 not done in C14 (D-2002): `#[repr(u8)]` unit enums, a distinct `StorageUnits` type, a single type parameter `Value<U>`, `to_string() -> String`; `values_test` uses of the inherent `to_string(buf)` adapted with the same assertions; `tools/difftest/src/bin/difftest-lib.rs` call sites adapted.
- Where: `values.rs`; `tests/values_test.rs`; `tools/difftest/src/bin/difftest-lib.rs`.
- Low · values_test, utils_test formatter cases, GT, GU, GL, GRPC `units` · RW-02 (partial, on `port`); `difftest-lib.rs` free of track A · n (difftest-lib.rs) · sonnet · S
- Status: done (D-2403, D-640: on `port` from track C).
