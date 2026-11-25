# PLAN units, category 1: confirmed bugs (BUG)

Part of `docs/audit/PLAN.md` (rules §1-2, decisions PD-*, gate codes §5). Every confirmed bug in `docs/audit/review/*.md` and every STILL-PRESENT row of `review/ledger-bugs.md` is in exactly one unit below (index in PLAN.md §7). Fix sketches and regression-test ideas are in the cited review rows; a unit implements them as written unless it says otherwise.

Every BUG unit gate includes **GR** (a regression test that fails on the parent commit and passes after) and **GD** (DEV row; for upstream-inherited `y` also an UPSTREAM_BUGS note and a DECISIONS entry). Not repeated per unit.

Paths are relative to `crates/libtransmission/src/` unless they start with `crates/`, `scripts/`, `tools/` or `docker/`.

Line format: **Risk · Gate · Depends · Parallel (conflicts) · Model · Size**.

---

## Remote input and data-loss (do first)

### BUG-04 peer_msgs remote-input bounds: PW-B1 (high), PW-B2, PW-B5, PW-B6, PW-B7, PW-B8
- What: cap Have index without metainfo; reject oversize message lengths as soon as id+length are known (per-id max, LTEP 1 MiB); checked metadata piece math; u64 request-end check; LTEP port 1..=65535 and ext id 0..=255; `index < piece_count` before `piece_loc`.
- Where: `peer_msgs.rs:3368-3384, 3966-3990, 4023-4031, 3266, 3175, 4470, 3060, 2915, 2928, 3654-3666, 3704-3720`; `block_info.rs:195-197`.
- Why: one 9-byte message allocates ~512 MiB; any peer can make us buffer 4 GiB; we may serve bytes outside a piece.
- Medium · G0, GPe, GS · BUG-05 · y (BUG-08, BUG-09 touch peer_msgs/peer_io) · sonnet · M
- Status: done (PLAN s7 B03).

### BUG-05 bitfield invariants: A12-B12, A12-B13, A12-B14, UB-bitfield-001, A07-B6 (bitfield half)
- What: `has_all` hint only when `bit_count_>0`; `count__2` empty/reversed range returns 0 and clamps; `set`/`set_span` ignore `nth >= bit_count_` when sized; `set_raw` truncates to needed bytes then masks; assert `ret <= end-begin`.
- Where: `bitfield.rs:408-544, 526-527, 658-668, 769-799, 843-905`; `completion.rs:624-646` (empty tabs, with BUG-12 A03-B9).
- Medium · G0, GPe, GK · none · y · sonnet · S
- Status: done (D-1203).

### BUG-26 metainfo parser: A07-B1 (high), A07-B3, UB-torrent_metainfo-001, UB-torrent_metainfo-003, X-DEBUG-ASSERTS (`block_info.rs:354`)
- What: reject negative `length`/`files[].length`; checked total; reject `n_blocks > u32::MAX`; `migrate_file` returns the real result; `pathIs` array slot `None`; reject piece length < 16 KiB (no assert).
- Where: `torrent_metainfo.rs:876-877, 933-934, 1356, 1496, 882, 1073-1080, 2034-2040`; `torrent_files.rs:199`; `block_info.rs:195-197, 354, 370-372`.
- Medium (parser output) · G0, GP (new differences must be exactly the rejected inputs, listed in DEV), GK · none · y (RW-07 later) · sonnet · M
- Status: done (D-1205).

### BUG-27 magnet metadata: A07-B2 (high), A07-B8, UB-magnet_metainfo-001
- What: `is_valid_metadata_size` upper bound (named const, 64 MiB); set `info_hash2_str_` for btmh; base32 lookup with `.get()`.
- Where: `torrent_magnet.rs:59-61, 236, 288`; `peer_msgs.rs:2969-2981`; `magnet_metainfo.rs:272-286, 615-634`.
- Low · G0, GP (magnet 0 differ), GPe · none · y · haiku · S
- Status: done (PLAN s7 B03).

### BUG-28 resume robustness: A07-B4, A07-B5, A07-B6 (resume half)
- What: legacy `time_checked` short list → unchecked, `checked_add`; one range-checked `load_field` helper for the 10 narrowing sites; blob length ≠ `(blocks+7)/8` → needs verify.
- Where: `resume.rs:1231-1239, 606, 780, 807, 816, 1438, 1484, 1500, 1516, 1620, 1654, 1060, 1313, 1327`.
- Low · G0, GK (disk-compat 18 runs, same counts) · BUG-05 · y (RW-16 later) · sonnet · S
- Status: done (PLAN s7 B03; D-1201, D-1210).

### BUG-35 block cache correctness: DISKIO-B1, DISKIO-B2
- What: serve cache hits from `buf[off..off+len]`, else flush overlapping blocks then read disk; discard orphan blocks after a failed close-flush, report trim errors to the owner; `session.rs:7820-7841` stop dropping the flush result (DISKIO-B2 part).
- Where: `cache.rs:369-376, 514-525, 609-638`; `session.rs:7820-7841`; caller `peer_msgs.rs:4408-4412`.
- Why: unaligned peer requests get wrong bytes (peers ban us); one failed torrent poisons writes for all.
- Medium · G0, GK, GS (u8-verify, u8-move), GPe · none · y (RW-11 later) · sonnet · M
- Status: done (PLAN s7 B03; D-1209).

### BUG-20 blocklist gzip bomb and allocation checks: A05-B5, A05-B9
- What: cap decompressed blocklist (256 MiB) with error "blocklist too large", hoist decompressor; check `evbuffer_reserve_space`, `evbuffer_new`, `libdeflate_alloc_compressor` (null → never gzip), `evhttp_new`.
- Where: `rpcimpl.rs:2771-2823`; `rpc_server.rs:1017, 1090, 1122-1146, 2037, 2424`.
- Low · G0, GRPC, GW, GS (u8-blocklist) · none · y (BUG-21) · sonnet · S
- Status: done (PLAN s7 B03; D-1206).

### BUG-23 announcer state: ANNOUNCER-B1 (high), B2, B3, B4, B5, B6, UB-announcer-200
- What: move `older.callback` into `newer` in `resetTorrent`; clamp tracker intervals at store + `saturating_add` in the 5 time sums; `tr_announcerNextManualAnnounce` = min over running tiers else -1; merge tier events on reset; saturate counts to i32; `u16::try_from` peer port; `errmsg.unwrap_or(b"")`.
- Where: `announcer.rs:3667-3770, 1508, 1829, 2299, 2307, 2930, 2320, 2551, 2113, 1446-1449, 2515, 1855-1866, 3712-3726, 3446-3452, 2724-2725`; `announcer_http.rs:707-716, 744, 1260-1262`.
- Why: after any tracker edit the torrent stops receiving tracker peers/errors (high); a hostile tracker makes us spin.
- Medium · G0, GS (tracker-smoke, tracker-smoke-utp), GRPC (`manualAnnounceTime` now differs: allowlist + DEV) · none · y (BUG-24, BUG-25) · sonnet · M
- Status: done (D-1208).

## Core soundness primitives (unblock the rest)

### BUG-46 observable rewrite: A12-B3, UB-observable-001 (= core-utils R3)
- What: `SimpleObservable { inner: Rc<RefCell<Inner>> }`, tag holds `Weak`+key, `emit` snapshots observer `Rc`s and skips removed ones, key counter is a field, `#[must_use]` on `observe`, delete `new_move`/`operator_move_assign`.
- Where: `observable.rs` (229 lines, all).
- Why: remove-during-emit happens on every torrent removal (PM-B1 trigger).
- Medium · G0, GM(observable unit tests: self-drop in emit, move then drop, first removes second), GS · none · y · sonnet · M
- Status: done (D-1300).

### BUG-16a EvTimer dispatch: DHT-UDP-B1 (high), DHT-UDP-B10, SESSION-B6, A05-B7
- What: `onTimer` works only through the raw pointer (no `&mut EvTimer` across the callback; call the boxed closure through `*mut dyn FnMut`); check `event_new`/`event_add`; set `is_running_` only on success; a timer callback never drops its own timer: session close stops it and defers the drop (`queue_session_thread(move || drop(t))`), rpc_server retry cancel `stop()`s instead of dropping.
- Where: `timer_ev.rs:117-134, 169, 194-204, 312-349`; `session.rs:6497-6500, 6547`; `rpc_server.rs:1924-1958, 2025-2063`.
- Medium · G0, GM(new timer_ev test with a restart-from-callback and a self-drop callback; re-enable `tests/timer_test.rs:361,417` if they pass), GS (utp, dht) · none · y · sonnet · M
- Status: done (D-1900, D-635).

### BUG-15b shim thread-safety bounds: SHIM-B1, SHIM-B2, SHIM-B5, SER-B9
- What: `SharedPtr`/`WeakPtr`/`DeleteGuard` Send/Sync require `T: Send+Sync`; `AssertSend` field private + `pub unsafe fn new` with `# Safety` at all 43 sites (each site gets a SAFETY comment); `TypeMap<V: Send>` closure API `with::<T,R>(f)` under a lock; serializer converter storage via `RwLock` read-copy.
- Where: `shim/ptr.rs:90-93, 207-211, 256-259, 346-372`; `shim/global.rs:15-18`; `shim/slice.rs:180-204`; `serializer.rs:398-406`; 43 AssertSend users (`torrent.rs:4158,4408`, `announcer_udp.rs:911`, …).
- Medium (compile fallout at call sites; count-unsafe grows by the 43 explicit blocks, recorded exception; UNS-05 removes them) · G0 (+`compile_fail` doctests), GM(serializer_tests 8-thread case) · none · n (touches many files; run alone in its batch slot) · sonnet · M
- Status: done (D-3300, D-649, D-3200).

### BUG-31 variant lifetimes: VARIANT-B1 (high), VARIANT-B2, VARIANT-B3, VARIANT-B4
- What: `trait ValueIf<'s>` tied to the borrow (delete the `*const [u8]` laundering); unmanaged views become `&'static [u8]`, non-static callers copy (`inplace()` a no-op for benc); `make_raw`/`tr_variant*AddRaw` take `&[u8]`; `reserve` means total capacity.
- Where: `variant.rs:234-237, 516-547, 880-916, 999-1035, 1285, 1716-1740, 1843, 1944-2062, 2159, 2188, 2262, 2342-2346`; `variant_benc.rs:293`; ~395 `value_if` call sites (compiler-driven); callers `makemeta.rs:1114`, `tr_dht.rs:1044,1082,1120`, `peer_msgs.rs:2702,2727,2787`.
- Medium (wide, compiler-guided) · G0 (+`compile_fail` doctest), GP, GRPC, GM(variant_test, benc/json suites) · none · n (touches most areas; alone in slot) · sonnet · L
- Status: done (D-649, D-652, D-3610).

### BUG-34 quark table: QUARK-RACE, QUARK-GROWTH, INTERNED-B11, A14-B2 (NUL-truncation part)
- What: one runtime lock for search+id+push; do not intern unknown parsed dict keys (keep owned bytes in the map, or cap and fall back to lookup-only); no NUL truncation; static table as `c"..."` literals so `c_str()` is NUL-terminated; `Box::leak` instead of raw writes.
- Where: `quark.rs:2243-, 2987-3079`; `variant_benc.rs:335`; `variant_json.rs:397`; `interned_string.rs:29-34, 131-146`.
- Medium · G0, GP, GRPC, GM(quark_test 8-thread case), bounded-table test (100k random keys) · BUG-31 · y · sonnet · M
- Status: done (D-4530, D-667, D-4711).

### BUG-50a shim API soundness: SHIM-B3, SHIM-B4, UB-tr_strbuf-001, UB-getopt_test-001
- What: `&CStr`/`&[u8]` instead of raw pointers in `tr_strbuf` `*__3`, `std_locale::new`, `c_stdio_write` private, gtest `CharPtr`; `tr_getopt(usage:&[u8], args:&[&CStr], opts:&[tr_option], ..)`, `tr_option` fields `&'static [u8]`, usage printed with `bprint!` (no printf format string); `ensure_sz()` after move; getopt_test bounds.
- Where: `tr_strbuf.rs:97, 114, 354-357, 390-393, 464-469, 663-665`; `shim/locale.rs:22-34`; `shim/strings.rs:273-282`; `shim/gtest.rs:404-419`; `tr_getopt.rs:78-105, 427-505`; callers in `crates/utils/src/*.rs`, `crates/daemon/src/daemon.rs`; `tests/getopt_test.rs:84-91`.
- Low · G0 (usage text of all 5 binaries byte-identical except a usage containing `%`), GL · none · y (BUG-51a/b, BUG-52 use getopt) · sonnet · M
- Status: done (D-1310, D-623; PLAN s7 B04).

### BUG-08 MSE, arc4 and peer-io buffer APIs as slices: PW-B4, UB-tr_arc4-001, A12-B1 (`tr_arc4` part)
- What: `Filter::encrypt/decrypt(&[u8], &mut [u8])` + in-place + `skip`; `write_bytes(&[u8])`, `read_bytes(&mut [u8])` + `drain(n)`; `pad(&mut [u8]) -> usize`; `request_blocks(&[tr_block_span_t])`; `utp_init` becomes `unsafe fn`; `tr_arc4::new/init(&[u8])` rejects empty key, `process(&[u8], &mut [u8])`.
- Where: `peer_mse.rs:146-212`; `peer_io.rs:1876-1963, 2131`; `handshake.rs:161`; `peer_mgr.rs:1543-1549`; `peer_msgs.rs:1921-1924`; `peer_common.rs:495, 566`; `tr_arc4.rs:50-158`.
- Low (wire unchanged) · G0, GPe, GL (`dh`), GS · none · y (BUG-04, BUG-09) · sonnet · M
- Status: done (D-627, D-630).

## Concurrency

### BUG-10 torrent cross-thread state: TORRENT-XTHREAD, A03-B10, A07-B11
- What: split verify-written state into `Arc<VerifyShared>` (atomics for dirty/changed/progress/state, `Mutex<tr_bitfield>` for `checked_pieces_`), or post the bookkeeping of `on_piece_checked` to the session thread (pick the post when it keeps ordering; record the choice); `completion::status()` from one guard; torrent_magnet_test reads on the session thread.
- Where: `torrent.rs:5887, 5990-6170` (`6008-6049, 6088-6090`); `completion.rs:204-222`; `verify.rs:255`; `tests/torrent_magnet_test.rs:157-180`.
- Medium · G0, GS (u8-verify), GA, stress test: recheck while another thread polls `tr_torrentStat` · BUG-16a · y (BUG-11*, BUG-12 touch torrent.rs: serialize within batch) · sonnet · M
- Status: done (D-644, D-3621, D-653).

### BUG-15a session cross-thread access: SESSION-B3, SESSION-B4, SESSION-B13, NW-B3, UB-web-002
- What: session-thread queue takes `Box<dyn FnOnce()+Send>`; one audited `SessionPtr(NonNull<tr_session>)` with `unsafe impl Send`; off-thread getters lock or read atomics, setters go through `run_in_session_thread`, pre-checks move inside the closure; cond/lock libevent callbacks use `&` not `&mut`; WebMediator proxy/bind values snapshotted on the session thread at `fetch`; `is_idle` takes `tasks_mutex_`.
- Where: `session_thread.rs:82-84, 255-285, 452, 547-587`; `session.rs:1909-1926, 4310-4371, 5749, 5804, 6372-6379, 6879, 6947, 6984`; `crates/daemon/src/daemon.rs:897-902`; `web.rs:884-889, 1666`.
- Medium · G0 (+`compile_fail` for a non-Send closure), GS, GW, polling stress test (getter thread vs toggler thread) under GA · BUG-15b · n (session.rs hot spot) · sonnet · M
- Status (B54, D-6011): rest done. allowsUTP, useIncompleteDir, shouldPauseAddedTorrents and the useIncompleteDir setter take the session lock (DEV session.605; test bug15aRestGettersTakeSessionLock). Not done: SESSION-B13 lock_lock/lock_unlock callbacks (libevent-owned mutex, need lock_raw/unlock_raw) -> RW-17.

### BUG-29 makemeta worker: UB-makemeta-003, A07-B10, A07-B7 (= metainfo R2)
- What: `ChecksumJob` owning `Arc<Progress{piece: AtomicU32, cancel: AtomicBool}>` and its inputs; hashing into `hashes.chunks_exact_mut(20)`; returns `Result`; `save` refuses an empty `benc()`.
- Where: `makemeta.rs:69-115, 726-944, 958-962, 1144-1146`; `crates/utils/src/create.rs:603`.
- Low-medium · G0, `transmission-create` vs reference on the same tree (byte-equal .torrent), GM(makemeta_test cancel case) · none · y · sonnet · M
- Status: done (D-629).

### BUG-40 web task completion: NW-B2
- What: tasks with an unparsable URL or null `curl_easy_init` complete at once (status 0, `did_connect` false) via `mediator.run`; null `curl_multi_init` fails all tasks with a log.
- Where: `web.rs:851-876, 899-915, 1340-1342, 1844, 1923-1931`; trigger `rpcimpl.rs:2911-2925, 3912`.
- Low · G0, web_test new case, GRPC (`blocklist-update` with bad URL answers) · BUG-15a · y · sonnet · S
- Status: done (D-3211, D-3200, D-651).

### BUG-47 subprocess via std: A12-B15 (= core-utils R1)
- What: `tr_spawn_async(argv:&[&[u8]], env, work_dir) -> Result<(), tr_error>` on `std::process::Command`, waiter thread per child (no SIGCHLD handler, no `waitpid(-1)`), messages via `tr_strerror`.
- Where: `subprocess_posix.rs` (321 lines), caller `torrent.rs:3722`.
- Low-medium · G0 (`tests/subprocess_test.rs`), new zombie-count test, GS (done-script runs) · BUG-44 (`tr_strerror` owned bytes) · y · sonnet · M
- Status: done (D-629).

### BUG-07 bandwidth tree: PW-B3, PW-B11 (UB-bandwidth-001, -002), SHIM-B18 (= peer-wire R1)
- What: `Arc<tr_bandwidth>` nodes, `Weak` parent/children, full-chain cycle check, `saturating_sub` window; owners hold `Arc`; `phase4_regress` uses scoped threads and `&self`.
- Where: `bandwidth.rs` (all); owners `torrent.rs:392, 4684, 6495, 6505`, `session.rs:7146, 8080`, `peer_io.rs:904`, `webseed.rs:457`; `tests/phase4_regress.rs:37-73`.
- Low-medium · G0, GM(`p6_bandwidth_tests` SB+TB, fails today), GS (u8-speed-up/down), `SessionTest.p6BandwidthGroupLimitsSurviveRestart` · none · y (conflicts BUG-15a on session.rs lines: different hunks) · sonnet · M
- Status: done (D-660, D-3790, D-4520).

### BUG-06 handshake: PW-B10 (UB-handshake-101, -102), PW-B12 (UB-handshake_test-250), PW-B9
- What: compare `usize` before narrowing; test results via `Arc<Mutex<Option<..>>>`, ASSERT the waits, clear io callbacks before drop; test helpers with `assert!`, slices, `UnixStream::pair`.
- Where: `handshake.rs:833-839, 1374-1380, 173`; `tests/handshake_test.rs:218-367, 444-446, 509-725`.
- Low · G0, GPe (`--modes handshake`), GS · none · y · sonnet · S
- Status: done (D-1801).

## peer_mgr and torrent aliasing

### BUG-01 swarm freed inside its own observer: PM-B1
- What: `on_torrent_doomed` only stops and unlinks; `freeTorrent` takes `Option<Box<tr_swarm>>` and drops it after `doomed_.emit` returns.
- Where: `peer_mgr.rs:2221, 2840-2857`; `torrent.rs:4018-4057`.
- Medium · G0, GA (remove a torrent with peers), GS · BUG-46 · y (BUG-02/03 same file, different hunks) · sonnet · S
- Status: done (D-1800, D-1711, D-639).

### BUG-02 peer_mgr counters and narrowing: PM-B2, PM-B3, PM-B4, PM-B5, PM-B8
- What: recompute `known_peer_from_count` after prune; `saturating_add`; availability `min(i8::MAX)`; `N_KNOWN_CONNECTABLE: AtomicUsize`; lock before snapshot in `tr_peerMgrPeerStats`.
- Where: `peer_mgr.rs:137-262, 671-682, 916-921, 981, 2455-2460, 3196-3274, 4720-4731, 5104-5112, 6111-6192`.
- Low · G0, GRPC (`peers`, `knownPeersFrom`), GS · none · y · sonnet · S
- Status: done (D-629, D-1703, D-639).

### BUG-03 peer_mgr provenance: PM-B6, PM-B7, PM-B10, UB-peer_mgr_wishlist-001
- What: port getter captures the session (or a shared `Rc<dyn Fn>`); single-provenance construction (`Box::into_raw` once, `NonNull`, explicit drop, never re-box) for swarm, manager and wishlist; test derives `med` and wishlist pointer from one raw pointer; wishlist never unwraps an empty `unreq`.
- Where: `peer_mgr.rs:1784, 2183-2240, 2443-2449, 3656-3705, 3909, 4117-4121, 4684, 4707`; `peer_mgr_wishlist.rs:516-524, 1121-1151`; `tests/peer_mgr_wishlist_test.rs:749-4724`.
- Medium · G0, GM(`MIRI_ONLY=PeerMgrWishlistTest MIRI_TIMEOUT=3000 peer_mgr_wishlist_test`, SB+TB), GS · BUG-01 · y · sonnet · M
- Status: done (D-629, D-639, D-641).

### BUG-11a torrent pointer casts and queue mediator: A03-B3, A03-B4
- What: `left_until_done`/`size_when_done`/`stats` take `&self`, drop `cast_mut`, withdraw DEV torrent.010/.202, peer_mgr.656; torrent_queue mediator passed per call, withdraw torrent_queue.001.
- Where: `torrent.rs:669-683, 3294-3296, 4144, 5443`; `peer_mgr.rs:4853-4856`; `torrent_queue.rs:52-58, 363-380`; `session.rs:8033, 8112-8113`.
- Low · G0, GM(torrent_queue_test, now session-free) · none · y · sonnet · S
- Status: done (D-2307, D-644).

### BUG-11b torrent interior self-pointers: A03-B2
- What: `tr_completion` holds a `tr_block_info` copy and takes the wanted predicate per call; `tr_files_wanted`/`tr_file_priorities` take `&tr_file_piece_map` per call (also metainfo U3: `set__2(&[..])`, no `#[derive(Clone)]` with back-pointer); delete `placeholder_fpm_` and the `new__2(null,..)` setup.
- Where: `torrent.rs:353-355, 393-403, 431-442, 2459, 4561-4581, 6629`; `completion.rs:432-435, 475-482`; `file_piece_map.rs:174-252, 573-693`.
- Medium · G0 (completion_test, torrents_test, file_piece_map_test), GS (u8-verify), GK · BUG-11a · n (torrent.rs) · sonnet · M
- Status: done (D-644).

### BUG-11c torrent signals emitted after the borrow: A03-B1
- What: mutating methods push `(signal, tor_id, args)` on a pending list; the caller drains it with no borrow live; observers take the torrent id (re-resolve via session). C-API wrappers stop holding `&mut *tor` across emits (`rpcimpl.rs:2240-2312` too).
- Where: `torrent.rs:1544-1580, 2465, 4035, 4242, 4298, 4916, 6397, 6633, 6808, 6990, 7048, 3349-3569, 6412, 6518, 6541`; subscribers in `peer_mgr.rs`, `session.rs`.
- Medium-high (observer ordering) · G0, GS, GRPC, trace-log diff of signal order on a scripted add/verify/complete/remove run · BUG-46, BUG-11b, BUG-01 · n (torrent.rs) · sonnet · L
- Status: done (D-670, D-6220, D-6290).

### BUG-12 torrent misc: A03-B5, A03-B6, A03-B7, A03-B8, A03-B9, A03-B12, X-DEBUG-ASSERTS (`torrent.rs:1703, 1789`)
- What: new helper `run_for_torrent(session, id, FnOnce(&mut tr_torrent))` (captures id, re-resolves, returns if gone/deleting) for start/stop/remove/set_location/rename closures; `duration_secs.max(0)`; trackers string join; `u16::try_from(..).unwrap_or(MAX)` for idle/peer limits; `amount_done(&mut [f32])` with exact bins; `create_empty_files` logs failures; invalid idle/ratio modes rejected without assert.
- Where: `torrent.rs:4158-4164, 4408-4440, 5134-5141, 7588-7600, 6064-6082, 3617-3639, 4783, 6262-6306, 1703, 1789, 832-834, 5773-5779`; `torrent_ctor.rs:602`; `completion.rs:624-650`.
- Low-medium · G0, GS (u8-move, u8-rename), GRPC · BUG-15a (SessionPtr), BUG-05 · n (torrent.rs) · sonnet · M
- Status: done (D-3620, D-653).

### BUG-13 torrent "C-API" takes references: A03-B11 (= torrent R2) (done, C40)
- What: the 70 `tr_torrent*` fns + 27 others take `&tr_torrent`/`&mut tr_torrent`/slices, lookups return `Option<&mut tr_torrent>`, out-params become returns, names kept; `freeTorrent`/`tr_ctorFree` take `Box`; enable `clippy::not_unsafe_ptr_arg_deref` for torrent.rs, torrent_ctor.rs, torrents.rs, completion.rs. Null-torrent probes in `tests/torrents_test.rs:60-311` become `None` probes (same assertions).
- Where: `torrent.rs:2840-3990, 5150-5830, 6860-7670`; `torrent_ctor.rs:558-564, 597, 717-722`; `torrents.rs:332-355, 398, 435`; callers `rpcimpl.rs`, `crates/daemon`, `crates/utils`, tests.
- Low-medium (mechanical, compiler-driven) · G0, GRPC (byte-equal), GL · BUG-11c, BUG-12 · n · sonnet · L
- Status: done (D-663, D-4600, D-670).

## Session and RPC

### BUG-14 session behaviour bugs: SESSION-B1, B14, B15, B16, B17, B18, B19, B20, B21
- What: drop old listener before binding (emplace order); stats clock `max(0)`; keep old default-trackers string on parse failure + warn; log dir-create errors; session_test blocklist loop calls `tr_blocklistSetEnabled`; ASSERT `tr_file_read` in snapshot; check `event_new`; corrupt settings.json → log, rename to `settings.json.bad`, never overwrite silently; corrupt stats → warn.
- Where: `session.rs:4476-4516, 5340-5371, 4663-4716, 7074-7082, 7939-7990`; `stats.rs:281-306, 383-388`; `tests/session_test.rs:372-379, 779-781`.
- Medium (B20 changes on-disk behaviour for corrupt files only) · G0, GRPC, docker smoke via GDC · none · n (session.rs) · sonnet · M
- Status: done (D-637, D-644).

### BUG-16b session re-entrancy and init: SESSION-B5, SESSION-B7, UB-session-551
- What: `DhtMediator` `&self` torrents accessor; `tr_udp_core::new` takes raw `this`; `setDefaultTrackers`/`setSettings__2` raw-receiver form; `initImpl(&init_data)` (or owned settings + channel); read `message-level` with `value_if::<i64>`.
- Where: `session.rs:4084, 4814-4853, 5211-5483, 5415, 7085-7101`; `tr_udp.rs:359-362`.
- Medium · G0, GS, init with message-level 5 test · BUG-15a · n (session.rs) · sonnet · M
- Status: done (D-652, D-653).

### BUG-16c alt-speed scheduler: SESSION-B10, SESSION-B11, SESSION-B12, UB-session_alt_speeds-001 (= session rewrite 4)
- What: pure `AltSpeeds::check(now_local) -> Option<Change>` applied by the session; bounded loop `end.min(begin + MinutesPerWeek)` keeping upstream wrap semantics (update DEV session_alt_speeds.005); local time via the existing `localtime_r` helper in `shim/fmt.rs:279-285` with result check (PD-2 allows `chrono`, but one libc funnel already exists: KISS); bit array.
- Where: `session_alt_speeds.rs` (690 lines), `tests/session_alt_speeds_test.rs:146-314`.
- Low · G0, GM(SessionAltSpeedsTest), GRPC (alt-speed keys; begin=1380,end=1500 equals reference) · none · y · sonnet · M
- Status: done (D-639, D-2507, D-641).

### BUG-17 session id: SESSION-B8, SESSION-B9 (= session rewrite 5)
- What: `SessionId` returns `[u8;48]` by value, std `File` with `try_lock`/`set_permissions` keeping OFD semantics where the reference shares the lock file (deps.md: keep OFD `fcntl` via the `tr_sys_file_lock` wrapper, not `File::try_lock`), rejection sampling for the alphabet.
- Where: `session_id.rs` (437 lines).
- Low · G0 (`SessionTest.sessionId`), GRPC (409 handshake) · none · y · sonnet · S
- Status: done (D-629, D-639).

### BUG-19 RPC numeric validation: A05-B1, B2, B3, B4, B14, B15, SER-B10, X-DEBUG-ASSERTS (`session.rs:7671, 7725`, `rpcimpl.rs` mode/threshold setters)
- What: one `arg_in_range<T: TryFrom<i64>>` helper → `INVALID_PARAMS` naming the key for every narrowed input; tracker ids `try_from`; keep first error in torrentSet; non-`Option` callback; serializer converters `try_from` (keep old value); test labels `tr4 -> tr4`.
- Where: `rpcimpl.rs:514-516, 1966, 2118, 2159, 2192-2417, 3127-3298, 3702-4409, 5226-5334`; `rpc_server.rs:575`; `api_compat.rs:1464`; `serializer.rs:1311, 1368, 1442, 1634, 1662, 1736`; `tests/api_compat_test.rs:2188-2216`.
- Medium (new error responses) · G0, GRPC (only the new, listed error cases differ), table test per key (-1, 2^16, 2^32+k, i64::MAX) in a debug build · none · n (rpcimpl.rs) · sonnet · M
- Status: done (D-631, D-1900, D-635).

### BUG-21 rpc_server lifetime and hygiene: A05-B6, A05-B8, A05-B10, A05-B11, A05-B12, A05-B13
- What: `alive: Rc<Cell<bool>>` shared with reply closures (cleared in `stop_server`); `load` returns `want_start`, callers start after; HTML-escape simple responses / no URI in 404; no password hash in log; reject over-long unix socket path; mode 0 text.
- Where: `rpc_server.rs:1025, 1322-1340, 1831-1833, 1864-1908, 2352, 2428, 2499`; `session.rs:5193, 6454, 6491`.
- Medium · G0, GW, GRPC, GA daemon test (slow URL torrent_add then session_close) · BUG-16a · y · sonnet · M
- Status: done (D-1900, D-635).

### BUG-54 shutdown: why the 10 s web deadline does not release `closeImplPart2` (shutdown-timing.md §3, open question)
- What: trace both implementations with a paused tracker; if the cause is a defect (e.g. tasks killed after 10 s but `is_idle`/announcer_udp/ip_cache stays non-idle), fix it as a deliberate deviation so close returns at ~10 s; if it is by design, record that in DECISIONS with evidence. No timeout change otherwise (shutdown-timing §5 rejects shortening `tr_sessionClose`).
- Where: `session.rs:6445-6581`; `web.rs:1887-1965` (`startShutdown`), `announcer_udp.rs` `is_idle`, `ip_cache.rs` `try_shutdown`.
- Low · G0; local Docker repro of case (d) from shutdown-timing.md before/after; GS · HK-08, BUG-40 · y · sonnet · M
- Status (A82, D-8810): done, rests owed: local Docker repro of case (d) (not in ci-A78f.log, only the in-process test ran) -> no home yet. Evidence: `test tests::bug54_regress::SessionTest_bug54SessionCloseReturnsAtWebDeadlineWithSilentTracker ... ok` (ci-logs/ci-A78f.log:512) and `test tests::bug54_regress::bug54_web_deadline_releases_is_idle_with_a_silent_tracker ... ok` (:513); fix at session.rs:4442 (deviation session.601, D-3212).
- Adds (D-19027): rest (Docker repro of case (d)) -> cell A85 (D-19027).
- Status (A85, D-8940): rest done (A85): `tools/bug54/run.sh` repeats case (d) in Docker with a PASS/FAIL bound; Rust 11.20 s and 10.37 s PASS, C++ reference 15.70 s FAIL (expected); head evidence at the A85 gate.

## Announcer, net, DHT/UDP

### BUG-24 announcer soundness: ANNOUNCER-B7, B9, B10, B11, B12, MIRI-M-02, ANNOUNCER-B8 (step 1)
- What: read `scrape_info` presence before publishes; announcer timer via `NonNull` root (no re-boxed alias); DNS lookup closure takes owned inputs + `Send+Sync` resolver, drop `AssertSend`; tests use `Rc<RefCell<..>>` and `handle_message(buf.to_string_view())`; `tau_tracker::new` takes raw mediator; B8 step 1: mark the listed fns `unsafe fn` with `# Safety` (step 2 is RW-20/RW-21), `announce_list::set` takes a slice.
- Where: `announcer.rs:284-290, 567-597, 1076-1129, 1506-1519, 2389-2497, 2558-2670, 3135, 3270, 3595-3769`; `announcer_udp.rs:697-750, 908-918, 1704, 1804-1808`; `announcer_http.rs:1373-1395`; `announce_list.rs:338-352`; `tests/announcer_udp_test.rs:526-538, 756-1153`.
- Medium · G0, GM(`announcer_udp_test` SB+TB clean, 12 rows today), GS (tracker-smoke-utp) · BUG-23 · y (BUG-25 same file region: serialize) · sonnet · M
- Status (A39, D-4540): test hunks and B10 rest done (unsafe announcer_udp.rs 136 to 135, test 34 to 33). announcer.rs:341 handle_message still deferred.

### BUG-25 UDP tracker dual-stack failure: UB-announcer_udp-001
- What: on a connect ERROR fail only requests of that family (plus UNSPEC when no other family is up).
- Where: `announcer_udp.rs:817-830, 1038-1097`.
- Low · G0, dual-stack unit test, `tools/swarm/ut_udp.sh slow-announce:35`, GS · BUG-24 · n · sonnet · S
- Status: done (D-631, D-1900, D-655).

### BUG-41 net compact codecs, blocklist, mime, interface: NW-B1, NW-B4, NW-B5, NW-B6, NW-B7, UB-blocklist-002 (+ UB-web_utils-001 hardening)
- What: UB-web_utils-001 is NOT-A-BUG (ledger §3) but is named in the user ruling: add bounded `.get(..)` slicing in `getSiteName` (`web_utils.rs:711-720`) as defence in depth, no behaviour change; `from_compact*(&[u8]) -> Option<(T, &[u8])>`, `to_compact(&mut Vec<u8>)` (net and `tr_pex` in peer_mgr), `display_name` tied to `out`, `tr_netSetCongestionControl(&CStr)`, `blocklist::save(&[..])`; mime table sorted bytewise + sortedness test; `loaded_: Cell<bool>`; I/O errors logged, not EOF; `if_nametoindex == 0 → None`; `strip_suffix`.
- Where: `net.rs:942-966, 1688-1704, 2163-2324, 2247-2265, 2445-2450`; `peer_mgr.rs:4266-4470`; `blocklist.rs:371-406, 760, 925-928, 1021, 1037-1038, 1074, 1122, 1205-1206`; `mime_types.rs:1188-1196, 2433-2441`; callers `announcer_http.rs:793-827`, `announcer_udp.rs:569-576`, `peer_msgs.rs:2430-2456, 3026-3097`, `resume.rs:273-295`, `tr_dht.rs`, `tr_lpd.rs`, `tools/difftest`.
- Low-medium · G0, GL (`addr`/`c4`/`c6`), GPe, GK (blocklist .bin), GS · BUG-04 · n (many callers) · sonnet · M
- Status: done (D-646).

### BUG-42 ip_cache and webseed provenance: NW-B8, NW-B9, MIRI-N-01
- What: constructors take the raw `*mut tr_torrent` / `*mut dyn Mediator` and initialise through it (no `&mut` reborrow after the raw copy); `update_global_addr`/`on_response_ip_query` raw-receiver form (or deferred done callback); test fixture owns `Box<tr_ip_cache>`.
- Where: `webseed.rs:447-457`; `peer_mgr.rs:2731-2734`; `ip_cache.rs:496-536, 617-618, 734-735, 827`; `tests/ip_cache_test.rs:42-45`.
- Low · G0, GM(`ip_cache_test` clean incl. `IPCacheTest_onResponseIPQuery`), GS (u7-ws-*) · none · y · sonnet · S
- Status: done (D-1711, D-639, D-641).

### BUG-43a DHT/LPD/port-forwarding owner pattern: DHT-UDP-B2, DHT-UDP-B3 (= dht-udp R1)
- What: `Handle { inner: NonNull<Inner> }` from one `Box::into_raw`, freed in `Drop`; closures/userdata copy that `NonNull`; `Inner` owns `Box<dyn Mediator>` (no transmute); tests share mock state via `Rc<RefCell<_>>`.
- Where: `tr_dht.rs:463-558, 1512`; `tr_lpd.rs:600-628, 697-705, 950, 1458`; `port_forwarding.rs:141-297, 462-499, 579`; `timer_ev.rs:117-139, 312`; `tests/dht_test.rs:1005-1066`, `tests/lpd_test.rs:223-226`; session mediators `session.rs:3635-3653`.
- Medium (callback order) · G0, GS (u7-dht-*, u7-lpd-* with route), GM(dht_test/lpd_test where runnable) · BUG-16a · n (session.rs mediators) · sonnet · M
- Status: done (D-2500, D-2509, D-641).

### BUG-43b UDP/uTP wrappers: DHT-UDP-B4, B8, B9, B11
- What: `sendto(&self, &[u8], &tr_socket_address)`, `handle_message(&[u8], &sockaddr_storage, socklen_t)`, `add_pex(&[tr_pex])`, `tr_dht__API` slice/struct signatures (or `unsafe fn`), clamp `sslen`/`fromlen`, errno captured right after the failing call, check `event_new`/`event_add` (close socket on failure), check `utp_getpeername`; utils_ev guard `new`/`reset` become `unsafe fn`; tr_utp uses a closure timer.
- Where: `tr_udp.rs:55-117, 444-446, 523-525, 578-645`; `tr_lpd.rs:196-262`; `tr_dht.rs:119-148, 199, 215`; `tr_utp.rs:169, 314, 375`; `utils_ev.rs:49-148`.
- Low · G0 (`p6_u13_tests` style), GS (utp, dht), GPe · BUG-43a · n · sonnet · M
- Status (A39, D-4500): sendto still deferred: session.rs:289/328 and the trait in announcer.rs (track C file).
- Status (C46, D-5220): done: `tr_announcer_udp__Mediator::sendto(&mut self, &[u8], &sockaddr_storage)` and `tr_announcer_udp::handle_message(&mut self, &[u8], &sockaddr_storage, socklen_t)` (fromlen checked against the family length); session impl without `#[allow(clippy::not_unsafe_ptr_arg_deref)]`; compile_fail doctests in announcer.rs.

### BUG-43c DHT data files: DHT-UDP-B5, B6, B7, B14, UB-tr_dht-002
- What: `checked_add` id TTL; split also on `\x0B`; log read errors; test `fs::write(..).unwrap()`; skip bad/overflowing ports.
- Where: `tr_dht.rs:1176, 1256-1325`; `tests/dht_test.rs:1305-1310`.
- Low · G0, GL (`dht`) · none · y · haiku · S
- Status: done (D-629, D-1704, D-639).

### BUG-43d port forwarding: DHT-UDP-B12, DHT-UDP-B13, UB-port_forwarding_upnp-002, UB-port_forwarding_natpmp-001
- What: free the late UPnP devlist when the receiver is gone; log `UPNP_DeletePortMapping` failures; log miniupnpc codes not errno; finish (or resend) an unmap on a reply for another port.
- Where: `port_forwarding_upnp.rs:178-185, 299-306, 455-463, 523-528, 645-648`; `port_forwarding_natpmp.rs:410-430`.
- Low · G0, stubbed-seam unit tests (no gateway in CI) · none · y · sonnet · S
- Status: done (D-639, D-3301, D-649).

## Disk, core utils, variant parsers

### BUG-30 file maps and paths: UB-torrent_files-001, UB-torrent_files-002, UB-file_piece_map-001
- Where: `torrent_files.rs:786-788, 1201-1205`; `file_piece_map.rs:525-526`.
- Low · G0 · none · y · haiku · S
- Status: done (D-631, D-635).

### BUG-32 benc and JSON: BENC-B5, BENC-B6, JSON-B7, UB-variant_benc-001, X-DEBUG-ASSERTS (`variant_json.rs:346, 390`)
- What: set the empty/truncated error message; `Context<'a>`/`BasicHandler<'a>` with offsets (no raw spans); u64 above `i64::MAX` → double, Val saturates; heap-formatted big doubles with `nan`/`inf` text; duplicate and empty JSON keys accepted without assert.
- Where: `benc.rs:62-119, 208-266, 688-701, 727, 865, 913-929`; `variant_json.rs:163-165, 346, 390`; `variant.rs:622-623`; `variant_benc.rs:703-706`; handlers in `torrent_metainfo.rs`, `announcer_http.rs`.
- Medium (parser outputs) · G0, GP (8 JSON-to-benc panics now pass; other diffs unchanged), GRPC · BUG-31 · n (variant files) · sonnet · M
- Status: done (D-3790).

### BUG-33 serializer typing: SER-B8 (SER-B9 is in BUG-15b, SER-B10 in BUG-19)
- What: `impl<M: Field__MemberPtr, K> Field__Item<M::Owner> for Field<M, K>`, `load(&self, owner: &mut M::Owner, ..)`.
- Where: `serializer.rs:540-584`.
- Low · G0 (+`compile_fail`), GRPC (`session-get` byte-identical) · BUG-15b · n (serializer.rs with BUG-19) · sonnet · S
- Status: done (D-3790).

### BUG-36 file_posix and I/O loops: DISKIO-B3, B4, B5, B6 (UB-file_posix-003, -004), B10, B15, UB-inout-001 tail
- What: check close of copy destination (remove partial, keep source); 0-byte progress = EOF/error in copy, read, write and preallocate loops via one `read_exact_at`/`write_all_at` helper; invalid lock op → EINVAL; EOF read sets an error; `tr_sys_dir_get_files` returns `Result` (makemeta fails on error); `O_CREAT|O_EXCL` decides `already_existed`.
- Where: `file_posix.rs:540-837, 1112-1114, 1481-1485`; `inout.rs:126-182`; `open_files.rs:318-337, 469-502`; `file.rs:757-768`; `utils.rs:1437`; `makemeta.rs:603`; `session.rs:6640`; `blocklist.rs:906`.
- Medium · G0, GK, GS (u8-move, u8-rename, u8-verify) · none · y (UNS-13a later) · sonnet · M
- Status: done (D-637, D-2303, D-644).

### BUG-37 file capacity: DISKIO-B7, B8, B9 (= disk-io rewrite 3, mount/quota half)
- What: `mount_for(path)` parsing `/proc/self/mounts` (unescape `\040`, walk to `/`), pure saturating `quota_capacity`; `quotactl`/`statvfs` stay FFI.
- Where: `file_capacity.rs:140-560, 670-671`.
- Low · G0, GRPC (free-space probes), 8-thread capacity test · none · y · sonnet · S
- Status: done (D-627, D-1601, D-630).

### BUG-38 tr_buffer and watchdir: DISKIO-B11, B12, B13, B14
- What: correct inotify log value; `copy_within` compaction; `tr_buffer` concrete `u8` slice API (= disk-io rewrite 2: `StackBuffer { buf, begin, end }`), `file_posix` read/write over slices, `tr_sys_dir_read_name -> Option<&CStr>` tied to `&mut Dir`, `inout` gets `&mut tr_session` passed (no `with_session`); watchdir inner via `NonNull`/Rc+Weak, never re-boxed.
- Where: `watchdir_inotify.rs:86-104, 253, 376-388`; `tr_buffer.rs` (838 lines); `file_posix.rs:1014-1177, 1706, 1788, 1850`; `inout.rs:535-538`; `watchdir_base.rs:65-88`; `watchdir_generic.rs:57-80`; callers in announcer_udp, handshake, peer_io, peer_msgs, peer_socket.
- Medium · G0, GM(`buffer_test`, watchdir with mock timer maker), GPe, GS (u8-watch) · BUG-36 · n · sonnet · M
- Status: done (D-651, D-3751, D-3790).

### BUG-39 disk test bugs: DISKIO-B16, B17, B18, B19 (UB-rename_test-200, UB-move_test-200/201/202)
- What: wrap the 3 discarded checks in `EXPECT_TRUE!`; truncate on a read-only fd; ResumeHelper raw constructor in rename_test; `Arc` atomics for callback state and ASSERT the waits; unregister completeness callback.
- Where: `tests/rename_test.rs:225-249, 381-389, 548, 573-582, 640, 655`; `tests/file_test.rs:1963-1976`; `tests/move_test.rs:160-373`.
- Low (strengthens tests) · G0, `file_test --test-threads=16` loop · none · y · haiku · S
- Status: done (D-627, D-1651, D-630).

### BUG-44 core utils: A12-B2, A12-B5, A12-B6, A12-B7, A12-B16, UB-utils-002
- What: `String`-based `tr_truncd`; `tr_file_save` with `create_new`+`mode(0o666)` and cleanup (no `umask`); `tr_file_read` branches on `info`, `usize::try_from` size; `tr_num_parse_range` rejects malformed fragments and caps expansion (remote passes max); `tr_strerror(e) -> Vec<u8>` via `strerror_r` (one funnel; ~30 callers drop `cstr_to_sv`); exact `tr_strratio` sentinels.
- Where: `utils.rs:647-819, 871-886, 1217-1335`; `error.rs:166-175`; `crates/utils/src/remote.rs:350, 1058, 1218, 1345`; ~30 `tr_strerror` call sites.
- Low-medium · G0, GL, GRPC · none · n (many call sites) · sonnet · M
- Status: done (D-652, D-656, D-3790).

### BUG-45 crypto and clients: A12-B4, A12-B8, A12-B9, A12-B10, A12-B11, UB-crypto_utils-001, UB-clients-001, -003, -004
- What: sealed `RandBytes` bound; constant-time ssha1 compare; null/length checks on OpenSSL path (or superseded by UNS-25: do the minimal checks now); longest-prefix client match; `u8` everywhere in clients; `tr_rand_int(0) == 0`; length guards; empty buffer early return.
- Where: `crypto_utils.rs:301-310, 390-404, 508-525, 695-698`; `crypto_utils_openssl.rs:190-236, 275-300, 414-430`; `clients.rs:315-316, 479-485, 632, 801, 1138-1169, 1186-1258`.
- Low · G0, GL (`client` mode; differences only on the listed ids), GPe · none · y · sonnet · S
- Status: done (D-1601, D-1602, D-630).

### BUG-49 core-utils slice APIs and env tests: A12-B1 (remaining fns), A12-B17, A12-B18
- What: slices / `&CStr` / `&'static str` for `tr_logAddMessage` (file from `file!()`), `tr_logGetQueue -> Vec`, `tr_locale_set_global`, `tr_strv_to_buf`, `tr_wildmat`, `tr_env_key_exists`, `set__3`, `tr_crc32c`, `tr_rand_buffer*`, sha `add`, `tr_clientForId`, `bitfield::set_raw/set_from_bools`, `tr_spawn_async` (done in BUG-47); delete dead x509 and `*ToBuf` only in DC; `EXPECT_NEAR` for `b &= a`; `EnvGuard` fixture, `.cargo/config.toml` `force = true`.
- Where: `log.rs:564-747`; `utils.rs:583, 830-866, 1551`; `error.rs:115`; `crypto_utils.rs:1009-1057`; `crypto_utils_openssl.rs:252, 316`; `clients.rs:1186`; `bitfield.rs:769, 804`; `crates/daemon/src/daemon.rs:747-778`; `tests/bitfield_test.rs:736-738`; `tests/utils_test.rs:414-436`; `log.rs:851-861`; `tests/platform_test.rs:53-231`; `tests/subprocess_test.rs:425-428`; `tools/difftest/src/bin/difftest-lib.rs:158-160` (A15-B23 caller).
- Low · G0 (also with `RUST_TEST_THREADS=4` twice), GL · BUG-05, BUG-44, BUG-47 · n · sonnet · M
- Status (C55, D-6110): callers moved to the safe forms; `set_from_bools` and `tr_clientForId` deleted; other raw wrappers kept with their callers (list in D-6110); batch B10 open until those callers move.
- Status (C58, D-6410): last production callers moved (web.rs `tr_env_key_exists_cstr`, makemeta.rs `add_slice`, tr_dht.rs and crypto_utils.rs slice forms); `tr_env_key_exists` deleted; `tr_rand_buffer` and `tr_sha1::add` kept for test-only callers until DC; TOTAL 3023 unchanged; batch B10 has no production caller of the raw forms left.

## CLI, shim leftovers, tools

### BUG-50b shim fmt/time/strings: SHIM-B6, B7, B8, B9, B10, B11, B12, B13, UB-remote-100
- What: `resume_unwind` the task panic; raw locale bytes through `bescape`; `localtime_r`/`gmtime_r` results checked with a documented fallback; `fmt_runtime` argument kind + overflow panic; injective `bformat!` escaping; `io::Result` from stdout/stderr writers (CLIs exit non-zero); `to_time_t` truncates toward zero; saturating chrono arithmetic.
- Where: `shim/conc.rs:548-554`; `shim/fmt.rs:146-152, 279-300, 316-374`; `shim/strings.rs:46-74, 273-294`; `shim/time.rs:40-212`; `crates/utils/src/remote.rs:1786-1794`.
- Low · G0, GL (remote formatting), utils tests · none · y · sonnet · M

- Status (C49, D-5500): done on branch C49 (SHIM-B9, SHIM-B10, D-1612 writers); DEV shim.001, shim.002, tr_getopt.006, daemon.254, daemon.255.
### BUG-50c test infrastructure: SHIM-B14, B15, B16, B17, B19
- What: `HELPER_FAILURES` keyed by test id with a `gtest::spawn`; `OnceLock<Result<..>>` fixture setup; fatal asserts before dereferences in `sessionInit`/`quietSettings`/`blockingTorrentVerify`; check `wait_for`, sandbox and fixture writes; RAII cleanup + reported skip on case-insensitive FS.
- Where: `shim/gtest.rs:60-126, 621-683`; `tests/test_fixtures.rs:298, 330, 631-667, 733, 843-856, 947-969, 1021-1029`; `tests/p6_ue_regress.rs:56-62`.
- Low (strengthens tests) · G0 · none · y · sonnet · S
- Status: done (D-627, D-1624, D-630).

### BUG-51a transmission-edit/show/create: A14-B1, A14-B2, A14-B11, UB-utils-003, UB-show-300
- What: reject empty `-r` needle (+ guard in `replaceSubstr`); scrape: `let Some(top) .. else`, mpsc channel, compare raw hash bytes (needs BUG-34); `-s` checked_mul and power-of-two check; sort with `<`/`cmp`.
- Where: `crates/utils/src/edit.rs:209-218, 396-428`; `crates/utils/src/show.rs:381-391, 586-590, 668-766`; `crates/utils/src/create.rs:206, 283-290`.
- Low · G0, new binary tests (timeout-bounded), local tracker stub for `--scrape` · BUG-34, BUG-50a · y · sonnet · S
- Status: done (D-3790).

### BUG-51b transmission-remote: A14-B3, B4, B5, B6, B7, B8, B9, B10
- What: `--ssl` verifies certificates (PD-4 opt-out); bounded 409 retry loop; saturating/checked server integers; `.get(i)` for files arrays; `str::parse::<f32>` ratio filter with error; exit failure on missing `TR_AUTH` and unknown getopt codes; `[v6]:port` parsing with errors.
- Where: `crates/utils/src/remote.rs:357, 1983, 2006, 2476, 2565-2566, 4103-4112, 4533-4548, 4688-4728, 4999-5003, 6688-6693, 6805-6828`.
- Low-medium (B3 changes CLI behaviour: DEV + PD-4) · G0, GL (`tools/difftest/lib-remote.sh` with `remote_stub.py`, new always-409 mode), GRPC · BUG-50a, BUG-50b · y · sonnet · M
- Status: done (D-1800, D-1801, D-636).

### BUG-52 daemon: A14-B12, B13, B14, B15, B16
- What: checked pidfile write (remove on failure); `sigfd_` as `Option<OwnedFd>`, taken in cleanup; free `ev_base_` on early returns (guards); `"({})"`; check `open("/dev/null")`.
- Where: `crates/daemon/src/daemon.rs:67-82, 1700-1843`; `crates/daemon/src/daemon_posix.rs:51-54, 225-232, 315-329`.
- Low · G0, GA (lock-contended start), GDC (smoke start/SIGTERM) · BUG-50a · y · sonnet · S
- Status: done (D-1630, D-1601, D-630).

### BUG-53 tools and sys-crate bugs: A15-B13, B14, B18, B19, B20, B21, B22, B23, B24, B25, B26, B27, B28
- What: as the A15 rows (asan-leaks class, miri-native shim NULL checks and dropped pointer shims, libpsl version from `version.txt`, miniupnpc OS map, libevent Windows libs, stronger libb64/libdeflate link tests, difftest buflen clamp, checked fd dup, exit 2 on unreadable input / bad hex, harness abort on timeout (with session_modes R2 plumbing = UNS-20 later), stronger `lib_regress` empty rows, u10d usage/parse errors).
- Where: `scripts/asan-leaks.py:11,52`; `scripts/miri-native/shims.c:8-38`; `crates/tr-libpsl-sys/build.rs:11-12,57`; `crates/tr-miniupnpc-sys/build.rs:19-24`; `crates/tr-libevent-sys/build.rs:116-118`; `crates/tr-libb64-sys/tests/link.rs:24`; `crates/tr-libdeflate-sys/tests/link.rs:21-22`; `tools/difftest/src/bin/difftest-lib.rs:56-64,158-160,414-423`; `difftest-peer.rs:464-483`; `src/main.rs:253-266`; `difftest_peer/session_modes.rs:47-199`; `tools/difftest/tests/lib_regress.rs:50-63`; `tools/u10d/src/main.rs:70-116`.
- Low · G0, GL, GPe, GP (record streams unchanged) · HK-06 · y · sonnet · M
- Status: done (D-621, D-1410).

## Behaviour tail and API soundness marking

### BUG-09 uTP limited-download tail: UB-peer_io-001 (residual)
- What: cap the request queue by allowed rate × pipeline time and/or scale the request timeout with the speed limit; re-measure against the C++ control.
- Where: `peer_msgs.rs` request pipeline (`check_request_timeout` `:4195-4215`, queue depth), `peer_io.rs` uTP read path; evidence `docs/phase6/I1b.md:96-97`, `u5.md:45`.
- Medium (throughput behaviour) · G0, `scripts/u11.sh` (`U11_CHAOS=altfix`, uTP, limit on): 0 runs with a ≥ 25 s gap, median within 1.2× of size/limit; GS (u8-speed-*), GPe · BUG-04, BUG-08 · n (peer_msgs) · sonnet · L
- Status: done (D-3530, D-4140, D-661).

### BUG-55a session C-API soundness, step 1: SESSION-B2 (step 2 = RW-17)
- What: mark the ~119 `tr_session*` fns and the listed helpers `unsafe fn` with `# Safety`; `tr_sessionGetAllTorrents` returns `Vec`; mediator `timer_maker(&self) -> &dyn TimerMaker`; `session_c_bytes_or_empty -> Option<&CStr>`.
- Where: `session.rs:199, 365, 387, 486, 708, 792-819, 3880, 3939, 4399-7917, 5603, 6817-6828`; callers in rpcimpl, daemon, utils, tests.
- Low (mechanical; count-unsafe grows by the `unsafe fn` markers: recorded exception, removed by RW-17) · G0 (+`compile_fail` doctest) · BUG-15a · n · haiku · M
- Status (C46, D-5200): done on branch C46-BUG55a; deferred: mediator timer_maker (RW-17).

### BUG-55b peer_mgr facade soundness, step 1: PM-B9 (step 2 = RW-15) (done, C40)
- What: mark the ~30 raw-pointer `pub fn`s `unsafe fn` with `# Safety`; `tr_peerMgrTorrentAvailability(&tr_torrent, &mut [i8])`, `tr_peerMgrAddPex(.., &[tr_pex])` now (slice versions are local).
- Where: `peer_mgr.rs:1486, 1999, 2183, 2474-6629` (list in PM-B9).
- Low · G0 · BUG-41 · n · haiku · S
- Status: done (D-663, D-4630, D-670).

### BUG-55c metainfo/resume/announcer API soundness, step 1: A07-B9, ANNOUNCER-B8 (rest)
- What: slices/references where local (`file_piece_map` `set__2(&[..])`, `torrent_files::find(&[&[u8]])`, `set_metadata_piece(&[u8])`, `tr_torrentGetMagnetLink(&tr_torrent)`), `resume::load/save(&mut/&tr_torrent)`; remaining announcer fns `unsafe fn`.
- Where: `file_piece_map.rs:174, 573, 671, 691`; `torrent_files.rs:604, 648`; `torrent_magnet.rs:637, 701, 843, 852`; `resume.rs:1884, 1909`; announcer list in ANNOUNCER-B8.
- Low · G0, GK · BUG-11b, BUG-24, BUG-13 · n · sonnet · S
- Status (C46, D-5210): done on branch C46-BUG55c; deferred: set_metadata_piece slice (track B test caller).

## Tool bugs from HK-12 (review `docs/audit/review/tools-uncovered.md`; slotted into B02 per D-621)

- Status (C49, D-5510): set_metadata_piece slice done (DEV torrent_magnet.110); ptr+len tr_torrent wrapper left for peer_msgs.rs (A47 UNS04b).
### BUG-56 swarm lab servers: HK12-B1, HK12-B2, HK12-B3, HK12-B4, HK12-B5, HK12-B6
- What: harden the DHT lab (type and port checks, a guard around `handle`, a strict bencode with no negative lengths, ideally R1's shared helper); swap the tracker allow list under `LOCK`; validate the `ut_udp` mode and keep the dead-tracker socket referenced; end the webseed send loop on a short read.
- Where: `tools/swarm/dhtlab.py:54-67,126-184`; `tools/swarm/tracker.py:114-115,220-225`; `tools/swarm/ut_udp.py:64-65,176`; `tools/swarm/webseed.py:121-126`.
- Low · G0, GS (u7-dht-* ×2, u7-trk-*, tracker-smoke*, a webseed scenario), `tools/swarm/ut_udp.sh normal` both kinds · none (with HK9/A15-B16 route fix if done first) · y · sonnet · S
- Status: done (D-1411, D-3530).

### BUG-57 soak and stall measurement: HK12-B7, HK12-B8, HK12-B9, HK12-B10, HK12-B11, HK12-B12, HK12-B28, HK12-B29, HK12-B30
- What: add the missing failure-counter keys; flag missing logs; tighten the panic regex (one shared pattern); fix the small-`n` catalogue; keep HOLDS consistent after a failed remove or readd; snapshot SAMPLE-NOW before sampling; kill the leftover u10c workload; count the final gap in `maxgap`; undo chaos ops in `finally`.
- Where: `tools/soak/analyse.py:21-22,50-54,311-312,361-363`; `tools/soak/driver.py:200-203,424-451,645`; `tools/soak/sampler.py:113-118`; `tools/u10c/measure.py:67-71`; `tools/u11/stall.py:96-111,247-299`.
- Medium (B29 feeds the BUG-09 gate) · G0, analyse.py on the committed soak fixture (`ci-logs/soak-p4`: only the reference column and the panic counts change, as explained), `scripts/u11.sh` short run · land before BUG-09 · y · sonnet · M
- Status: done (D-621, D-3530).

### BUG-58 rpcdiff and diskcompat harness: HK12-B13, HK12-B14, HK12-B15, HK12-B16, HK12-B17, HK12-B18, HK12-B19, HK12-B20, HK12-B21, HK12-B22
- What: make `capture_remote` fail on a dead daemon; reject unknown template tokens; diff table rows by length; record `settle` timeouts; make `report.py` flag missing groups (exit 1 for A15-B6) and fix the resume `ratio-limit`; stop `diskcompat/compare` aborting on a missing key or torrents list; ignore `peer_port` in cold2; give `scenario.py` a real exit code and one 60 s Daemon.
- Where: `tools/rpcdiff/capture_remote.py:101-124`; `tools/rpcdiff/rpcdiff.py:268,295-296,379-384,525-537`; `tools/rpcdiff/report.py:61-64,236`; `tools/diskcompat/compare.py:260-317,380,404`; `tools/diskcompat/scenario.py:72,154-155,202-221`.
- Low · G0, GRPC (difference counts unchanged except the explained settle and row-length entries), GK (cold2 `peer_port` diff disappears, the rest unchanged) · with HK11 (A15-B6 exit codes) · y · sonnet · M
- Status: done (D-1412).

### BUG-59 gate tools: HK12-B23, HK12-B24, HK12-B25, HK12-B26, HK12-B27, HK12-B41
- What: count devcheck lines with `splitlines()`; make depgraph `graph` preserve LEDGER progress columns (or refuse without `--force`) and order the test-wave pass; give pass_compare no whole-log fallback and treat `ignored` as failed; make u10d `check.py` fail on 0 cases.
- Where: `tools/devcheck/devcheck.py:15-17,88-91,120`; `tools/depgraph/depgraph.py:482-484,683-699`; `tools/pass-compare/pass_compare.py:83,95-96,107`; `tools/u10d/check.py:5-14`.
- Medium (gate false-pass, ledger wipe) · G0 (devcheck 0 findings on the current tree), `pass_compare.py` on the last CI log gives the same totals, `u10d-wide emit 1000 1 \| check.py` exits 0 · with A15-B28 (u10d exit codes) · y · sonnet · S
- Status: done (D-1413, D-629).

### BUG-60 difftest Python comparers: HK12-B31, HK12-B32, HK12-B33, HK12-B34
- What: make the ERRMSG and ERRCODE keys use `.get`; narrow the `fmt-nan` and `clients-equal_range` classes to the explained difference only; make a missing case file an error; iterate the union of input names (R2 merges `compare.py` and `compare_peer.py`).
- Where: `tools/difftest/compare.py:40-87`; `tools/difftest/compare_lib.py:35-42,58-60,86-108`; `tools/difftest/compare_peer.py:75-117`.
- Medium (B32 can hide divergences from GL's UNCLASSIFIED) · G0, GP, GL, GPe (UNCLASSIFIED and class counts unchanged on the current outputs; any newly unclassified record is explained or fixed) · none · y · sonnet · S
- Status: done (D-1414).

### BUG-61 C++ reference drivers: HK12-B35, HK12-B36, HK12-B37, HK12-B38, HK12-B39, HK12-B40
- What: add `-DNDEBUG` for `driver.cc` (one shared flags file); exit 2 on an unreadable input or bad hex; check `dup`/`fdopen`/`dup2`; clamp `buflen`; on any timeout or failed syscall in the peer session harness, emit `STATUS HARNESS` and abort.
- Where: `tools/difftest/cpp/build.sh:21`; `driver.cc:261-270`; `driver_lib.cc:99-102,154-158,198-201,608-616`; `driver_peer.cc:525-539`; `driver_peer_session.inc:14-37,100,134-136,196-210,444-483,528-537`.
- Low · G0, GP, GL, GPe (record streams unchanged), ASan run of `cpp-driver-lib` on `clients.cases` · land with BUG-53 (A15-B23..B26 Rust twins: same exit codes and HARNESS record) · n (BUG-53) · sonnet · M
- Status: done (D-621, D-629).

### BUG-62 flaky gate results in B03: swarm u7-transport-mixed round 5, docker-ci amd64 `verify-ran` (D-631)
- What: find the cause of each from the logs and code. Either fix the product code with a regression test (fails before, passes after), or prove in writing (unit doc) that the failure is harness-only and fix the harness so the check is deterministic. No check is removed or weakened; a timing check may be made to observe the event reliably (e.g. log/state evidence instead of a 0.1 s poll).
- Where: evidence `ci-logs/swarm-B03-batch-u7-transport-mixed.log` (fail, round 5 ref2>rs2 tcp/both), `...-rerun1.log` (pass), `ci-logs/docker-ci-B03.log` (amd64 `verify finished too fast to observe`), `ci-logs/docker-ci-B03-rerun.log`; harness `tools/swarm/*`, `scripts/swarm.sh`, `tools/realtorrent/rt_driver.py:401`; product code only if the swarm cause is in it.
- Medium (gates that pass by rerun hide regressions) · G0, GS (u7-transport-mixed repeated), the rt_driver local self-test · none · y · haiku · S
- Status: done (D-631).

### BUG-63 G0 tests time out under load
- What: cache_test `SessionTest_cacheTrimSurvivesMissingTorrent`, rpc_test `RpcTest_idAsync` and inout.rs `P6UcInoutTest_truncated_file_read_reports_error` hit the 20 s verify wait (`tests/test_fixtures.rs` blockingTorrentVerify, ~line 739/985) when G0 runs beside other jobs; they pass alone. Find why verify slows so much under load and fix the cause (test design or code). Raise the limit only if the limit itself is shown to be the defect.
- Where: tests/test_fixtures.rs, tests/cache_test.rs, tests/rpc_test.rs, inout.rs, verify.rs.
- Medium (G0 flakes under load hide regressions) · G0, GR (fails under reproduced load before, passes after) · none · y · sonnet · S
- Status: done (D-637).

### BUG-64 torrent stays stopped after a verify issued right after completion
- What: a verify issued right after completion leaves the torrent stopped (found by BUG-62, swarm step 9; `docs/audit/batches/TB13/BUG-62.md`). Fix the cause with a regression test (fails before, passes after).
- Where: torrent.rs (verify/start-after-verify path).
- Medium (torrent left stopped with no error) · G0, GR, GS (u8-verify) · none; torrent.rs is held by track A, start when free · n (torrent.rs) · sonnet · S
- Status: done (D-637, D-644).

### BUG-65 block cache trim aborts with an index out of bounds (intermittent, D-636)
- What: `SessionTest_cacheTrimErrorGoesToOwningTorrent` aborted once with an index out of bounds at `cache.rs:347` (`ci-logs/ci-C14-51b-run1-flaky.log`) and passed in every other run. Find the cause. Fix it with a regression test that reproduces it deterministically (fails before, passes after), or prove in writing (unit doc) why it cannot happen in production and make the test deterministic. No test is removed or weakened.
- Where: `cache.rs` (trim/flush path around line 347); `tests/cache_test.rs` only if the cause is in the test.
- Medium (intermittent panic in the block cache) · G0, GR · none · y · sonnet · S
- Status: done (D-2200, D-638).

### BUG-66 rename_test loop checks discarded (D-1652)
- What: In `RenameTest_multifileTorrent` the two loops after the "incomplete torrent" section call `testFileExistsAndConsistsOfThisString` with the result discarded (as upstream does). Analysis (`docs/audit/batches/C32/BUG-66-analysis.md`): files 1 and 2 are deleted by the test itself and never recreated, so an EXPECT_TRUE fails in C++ too (upstream test bug, no product bug). Make both loops assert: contents for files 0 and 3, `find_file` is none for files 1 and 2. No check is removed or weakened; record the stricter-than-upstream asserts as a DEV row.
- Where: `tests/rename_test.rs` (lines ~705 and ~733); `DECISIONS.md` (close D-1652).
- Low (test only) · G0 · none; rename_test.rs is held by track B, start when free · y · sonnet · XS
- Status (A39, D-4510): done; closes D-1652. Stricter asserts in rename_test.rs (DEV rename_test.001).

### BUG-67 tr_bandwidth child outlives its parent: dangling parent link (D-3502)
- What: `Drop for tr_bandwidth` (`bandwidth.rs:158`) calls `deparent()`, which walks `parent.children_` (`remove_child`, `bandwidth.rs:725`); a parent's drop never detaches its own children. If a parent is dropped first, the child's later drop reads freed memory (ASan heap-use-after-free seen in `tests/bug07_regress.rs` before A29 fixed the test's drop order). Upstream has the same hazard (`upstream/libtransmission/bandwidth.h:97`, `bandwidth.cc:123`). Make a parent's drop orphan its children (clear their parent link), with a regression test that drops a parent before its child under ASan/Miri; record the stricter-than-upstream behaviour as a DEV row.
- Where: `bandwidth.rs` (Drop, deparent, remove_child); a new test in `tests/`.
- Medium (UB on a drop-order the API allows) · G0, GA · bandwidth.rs is held by track B; start when free · y · sonnet · S
- Status (A39, D-4520): done, no code change (B31 BUG-07 Arc/Weak tree orphans children); 3 regression tests in tests/bug67_regress.rs.

### BUG-68 soak/swarm tracker drops SYNs at session close (done, A29)
- What: `tools/swarm/tracker.py` used `ThreadingHTTPServer` with the default listen backlog 5; at session close about 112 stop announces arrive at once and SYN drops delay a daemon's exit by the 1/3/7 s retransmits (rs2 session_close_dt 7.9/8.5 s in the A29 soaks). Fixed: `request_queue_size = 256`, test `tools/swarm/test_tracker_backlog.py` (D-3511). Final A29 soaks: all |rs-ref| <= 1 s.
- Where: `tools/swarm/tracker.py`, `tools/swarm/test_tracker_backlog.py`.
- Low (harness) · soak · none · done · sonnet · XS
- Status: done (D-3511).

### BUG-69 lib tests race on process-global state; timer_test leaks on purpose (A29 ASan, D-3531)
- What: the full ASan run (`ci-logs/asan-A29-final*.log`, rc 123; same class of failures with port's asan.sh) shows tests that share one process changing global state while others run: locale (`tests/json_test.rs:63` via `shim/locale.rs:44` setlocale LC_ALL; French errno text and comma decimals in values/utils/tr_lpd/tr_udp tests), log level and log queue (`session.rs:8388-8392` bug14 `log_begin`, `tests/c30_ses_regress.rs:26-37`, `tests/torrents_test.rs:328`), port 51413 (bug14 test), plus unexplained UDP announce mismatches in announce_list/announcer_udp tests under load. Also `tests/timer_test.rs:680` leaks an `EvTimer::new_raw` root on purpose (test-only, `timer_ev.rs:124`). Serialize the global-state tests (shared test mutex or save/restore under one lock), reclaim the timer root, and make a full `scripts/asan.sh test` reach rc 0 (or allow-list rows with written reasons).
- Where: `tests/json_test.rs`, `shim/locale.rs` callers, `session.rs` bug14_tests, `tests/c30_ses_regress.rs`, `tests/torrents_test.rs`, `tests/announce_list_test.rs`, `tests/announcer_udp_test.rs`, `tests/timer_test.rs`, `shim/gtest.rs` (a shared lock), `docs/audit/asan-allow.txt` if needed.
- Medium (flaky tests, ASan gate never green) · G0, GA (full) · session.rs and announcer files held by tracks B/C; start when free · y · sonnet · M
- Status (A35 D-4130, A38 D-4410): partial; done: locale, timer leak and log-state tests (A35); A38: log-state locks in torrents_test, rpc_server and natpmp, log_state_lock_guard_tests, getopt tr_optind lock, gtest helper-failure ownership, announce_list leaf intern lock. left: session.rs bug14 (log_begin lock, port 51413; track C), tests/announcer_udp_test.rs and tests/test_fixtures.rs:1084 TearDown queue without lock (track B), quark.rs tr_quark_new race (track B), natpmp 5351 AddrInUse cause (10 s bind retry is the mitigation). log.rs itself needed no change (queue/level already atomic or locked). A38 GA full (D-4450): failing tests 8 on base 28be2fb8 -> 2 on head (torrents_test invalidArgsAreLogged, session.rs bug14 corrupt_settings_json_is_logged_and_kept_as_bad: both need session.rs bug14 tests under global_state_lock). Full ASan rc 0 is still the goal.
- Status (A39, D-4550): A39 parts done (test_fixtures closeSession, announcer_udp_test fixture). Left: session.rs bug14 (track C), natpmp cause.; left also: log-state racers listed in D-4570
- Status (C46, D-5250): rest done: bug14 tests and rebind_same_port take shim::gtest::global_state_lock (LOG_TURN); quark_test.rs:244 compares bytes, not pointers. Left: tests/torrent_metainfo_test.rs:154 (track B). GA full: see D-5290.

- Status (C49, D-5520): torrent_metainfo_test:154 done (already holds global_state_lock; no change).
### BUG-70 tr_quark_new race (D-4530)
- What: interning two overlapping strings from two threads could hand out different ids. B31's BUG-34 (`quark_new_locked`) holds one lock over search, len and push. Stress test `bug70_concurrent_overlapping_interning_maps_back` added (A39); A38's announce_list intern lock removed.
- Where: `quark.rs` (~3053), `tests/quark_test.rs`, `announce_list.rs` (3 sites).
- Status: closed by BUG-34 (B31), stress test added (A39).

### BUG-71 phase5_regress char tests expect signed `char` output on every target (D-5050)
- What: after BUG-45 (D-1663) the three `Phase5Regress_clients_{blizzard_formatter,transmission_formatter,bitspirit}_char_signedness` tests still expected the signed-`char` C++ output and FAILED on linux/amd64 (3 FAILED, 26 passed in the emulated run). docker-ci never runs the amd64 test suite. Now they expect the unsigned output on every target; no library code.
- Where: `crates/libtransmission/src/tests/phase5_regress.rs`.
- Status: done in A44 (commit 0dc9df31, cherry-pick of 5005d9f6; D-5050). amd64 after: 3 passed (ci-logs/gr-A44-P5R-amd64-after.log); arm64 after: 3 passed (ci-logs/gr-A44-P5R-arm64-after.log). Lane that runs amd64 tests: HK-17.

### BUG-72 webseed Drop runs without the session lock (D-688)
- What: `tr_webseed_impl::drop` (`stop()`, clear of `Core::peer`, bandwidth take) ran without the session lock, while the curl thread's `on_data_received` publishes under it through the stored peer address. Drop could finish (address cleared, object freed) inside that publish: a use-after-free window, inherited from upstream (`~tr_webseed_impl` frees without `session_mutex_`). Drop now takes the session lock (recursive guard). Regression test `bug72WebseedDropWaitsForACallbackThatIsPublishing`.
- Where: `crates/libtransmission/src/webseed.rs` (Drop ~570; test seam `bug72_create`), `crates/libtransmission/src/tests/bug72_regress.rs`, `crates/libtransmission/src/tests/mod.rs`.
- Status: done in B64 (commit bf248edd, D-7020). Before (unfixed, Linux container): FAILED "webseed was freed while a curl callback was still publishing" (ci-logs/gr-B64-BUG72-before.log); after: ok (ci-logs/gr-B64-BUG72-after.log). `webseed` filter 54 passed (ci-logs/gr-B64-BUG72-webseed.log); clippy and fmt clean (ci-logs/gr-B64-BUG72-lint.log). DEV webseed.013. Fetch-step liveness left as is (wasted request after ban or drop, not a race).

### BUG-74 peer_io try_read reads the io before testing utp_io (D-7410)
- What: `tr_peerIo::try_read` read `socket_.handle.utp()` before the `utp_io` test. On the TCP path the io can be freed inside `can_read_wrapper`, so that read was a heap-use-after-free (ASan peer_io.rs:1614:55). Introduced by UNS-09a (A52, 3bf6728a); the fix tests `utp_io` first. Port-only regression, upstream has no such read.
- Where: `crates/libtransmission/src/peer_io.rs` (try_read, uTP drained call), `docs/audit/batches/A68/BUG-74-fixer-note.md`.
- Status: done in A68 (fixer commit 1403302f, cherry-picked onto A68; A68 commit `git log --grep 'A68 BUG-74'`; D-7410). Before (unfixed, ASan): ci-logs/gr-A68-BUG74-before.log; after: ci-logs/gr-A68-BUG74-asan-after.log (peer_io 3 passed, no ASAN-ERROR); ci-logs/gr-A68-BUG74-after.log.

### BUG-75 ip_cache fetch closure leaks its weak handle on the run path (D-7420)
- What: UNS-14 part 2 (a0a479e6) wrapped the Weak in LeakUnrun without releasing it on the run path, so the `Rc<tr_ip_cache>` allocation leaked on every run. Fixed: the done closure releases the handle; the intentional unrun leak is isolated in `ip_cache.rs` `uns14_unrun_leak_tests` with an asan-allow row.
- Where: `crates/libtransmission/src/ip_cache.rs`, `crates/libtransmission/src/tests/ip_cache_test.rs`, `docs/audit/asan-allow.txt`, `docs/audit/batches/A68/BUG-75-fixer-note.md`.
- Status: done in A68 (fixer commits 23531c3f and 407e2261, cherry-picked onto A68; A68 commit `git log --grep 'A68 BUG-75'`; D-7420). Before: ci-logs/gr-A68-BUG75-before.log (FAILED); after: ci-logs/gr-A68-BUG75-after2.log; ASan: ci-logs/gr-A68-BUG75-asan-after2.log.
- Status (A68, D-7421): allow row also for group libtransmission:non-lib (684433b8).

### BUG-76 bug40_regress unrun-state test leaks the announce state on purpose (D-7430)
- What: test-only. `uns06_unrun_announce_state_is_leaked_and_run_state_dropped_once` leaves an unrun `SharedAnnounce` that LeakUnrun forgets by design (UNS-06); ASan reported `http_announce_data::new` at announcer_http.rs:172. The test now releases the state after its leak assertion. The production unrun leak is the intended UNS-06 compatibility leak, not a defect.
- Where: `crates/libtransmission/src/tests/bug40_regress.rs`, `docs/audit/batches/A68/BUG-76-fixer-note.md`.
- Status: done in A68 (fixer commit 9e3056a7, cherry-picked onto A68; A68 commit `git log --grep 'A68 BUG-76'`; D-7430). Before: ci-logs/gr-A68-BUG76-asan-before.log; after: ci-logs/gr-A68-BUG76-asan-after.log.

### BUG-77 announcer_udp clock-dependent tests leave the global clock set (D-7440)
- What: test-only. The rw21 golden tests set the global clock and left it, so `bug25_unspec_request_fails_only_when_no_other_family_is_up` failed in about 5 of 30 runs (announcer_udp.rs:2038). A `ClockPin` now sets the clock for each clock-dependent test and restores the real time on drop; bug25 sets `connecting_at = tr_time()`.
- Where: `crates/libtransmission/src/announcer_udp.rs` (bug25_tests, rw21_golden_tests), `docs/audit/batches/A68/BUG-77-fixer-note.md`.
- Status: done in A68 (fixer commits d9ac1447 and f6ae6fcb, cherry-picked onto A68; A68 commit `git log --grep 'A68 BUG-77'`; D-7440). Before: ci-logs/gr-A68-BUG77-before.log; after: ci-logs/gr-A68-BUG77-asan30-full.log and gr-A68-BUG77-asan30-narrow.log (30/30 each).
### BUG-73 bitfield debug-only asserts change output (A63 BF, D-6910)
- What: upstream `tr_bitfield::set_from_bools` (`bitfield.cc:308`) and `set` (`bitfield.cc:327`) reach states that trip count asserts in debug builds (set_from_bools with more flags than bit_count_ or on a has_all bitfield; set(n, false) on a zero-size bitfield holding the has_all hint). With NDEBUG they keep an invalid bitfield (count above size, or count wrapped to 2^64-1). Found as the GPe debug vs release difference in bitfield mode (912 of 3029).
- Where: `bitfield.rs` set_from_bool_slice and set; tests `Bitfield.setFromBoolsKeepsInvariantsA63BF`, `Bitfield.setUnsetOutOfRangeKeepsCountsA63BF2`, `zeroSizeGrowthDuplicateHaveA63BF3`.
- Status: done A63 (D-6910): bitfield.005 and bitfield.006; debug vs release 0 of 3029 differ (ci-logs/gpe-A63-BF3-debug-vs-release.log).

### BUG-78 tests start sessions without global_state_lock (natpmp transcript cut by log-state writes) (D-6950)
- What: test code only. `tr_sessionInit` writes the global log level and queue, which cut `natpmp_mock_gateway_transcript` when the `libtransmission:non-lib` ASan group ran the whole lib binary in parallel. SessionTest set-up holds `global_state_lock` around `tr_sessionInit` only; the session tests that start a session, `configDirIsContended` and `Rw23SessionCloseWithRequestInFlight` take the lock for their body. The natpmp transcript holds the lock for its run and repeats its scenario only when the process clock ticked during it (`renew_in` is read against `tr_time()`, which other sessions' timers advance). Production `tr_sessionInit` unchanged (upstream takes no lock); assertions unchanged.
- Where: `crates/libtransmission/src/tests/test_fixtures.rs`, `crates/libtransmission/src/tests/session_test.rs`, `crates/libtransmission/src/tests/rpc_test.rs`, `crates/libtransmission/src/tests/port_forwarding_natpmp_test.rs`, `docs/audit/batches/A63/BUG-78-fixer-note.md`.
- Status: done in A63 (commit 89f51df9; D-6950). Before (unfixed, ASan, parallel): natpmp_mock_gateway_transcript FAILED (ci-logs/gr-A63-BUG78-before.log); after: 30/30 runs, transcript and bug21 password-log test ok 30/30 (ci-logs/gr-A63-BUG78-after-transcript30.log, gr-A63-BUG78-after-bug21-30.log). Full lib `cargo test` 1228 passed, 0 failed (ci-logs/gr-A63-BUG78-lib-full.log).

### BUG-79 bug01 doomed-swarm test frees its torrent while the session thread finishes on_verify_done (ASan UAF, test only) (D-6951)
- What: test only. The fixture's verify callback signals from inside `on_verify_done`'s session-thread closure; the test thread freed the torrent before `restore_verify_done_callback_` (torrent.rs:2803) ran: ASan heap-use-after-free, in 2 of 10 full parallel runs (pre-existing since b3aea98e). The test now queues an empty closure on the session thread and waits for it before `freeTorrent`, so the free happens after `on_verify_done` returns. One `run_in_session_thread` call with a SAFETY comment; no production change.
- Where: `crates/libtransmission/src/torrent.rs` (test module `bug01_doomed_swarm_tests`), `docs/audit/batches/A63/BUG-79-fixer-note.md`.
- Status: done in A63 (commit 3614bd38; D-6951). Before: forced deterministically with a temporary sleep (ci-logs/gr-A63-BUG79-before.log, ASAN-ERROR); after: 20 of 21 full parallel ASan runs clean of it and the test ok (ci-logs/gr-A63-BUG79-after20.log). The 21st run aborted on a different, pre-existing webseed `on_idle` use-after-free at session close (finding recorded in DECISIONS.md under D-6951, not fixed here).

### BUG-80 rpc_server settings RefCell borrowed unguarded across threads (production data race, RW-23) (D-7910, D-7911)
- What: `Inner.cfg: RefCell<Config>` is borrowed on the session thread (start_server, HTTP handlers) and by callers on other threads (tr_sessionGetSettings, tr_sessionSetRPC* setters, tr_sessionSaveSettings) with no lock: "RefCell already mutably borrowed" (D-6941 item 1). Fix: `Mutex<Config>` (poison ignored), not routing through the session thread, because upstream also writes settings_ on the caller's thread. `login_attempts_` is an AtomicUsize. Round 2: the server's Weak is touched only on the session thread (`Arc<SessionWeak>`); a queued closure upgrades it there.
- Where: `crates/libtransmission/src/rpc_server.rs`, `crates/libtransmission/src/tests/bug80_regress.rs` (new), `crates/libtransmission/src/tests/mod.rs`, `docs/audit/batches/A73/BUG-80-fixer-note.md`.
- Status: done in A73 (commits 2d78f211, b742e292; D-7910, D-7911). Logs in ci-logs/ (main checkout). Before: test-A73-BUG80-before.log (RefCell panic); round 2 before: test-A73-BUG80r2-before.log (both tests fail). After: test-A73-BUG80-after.log, test20-A73-BUG80.log (20/20 pass), test20-A73-BUG80r2.log (20/20 pass), test-modules-A73-BUG80r2.log. Review ACCEPT after round 2 (two lows, wording fixed by comment; `*_c_str` dangling recorded, not fixed).

### BUG-80b rpc_server SessionWeak Sync invariant has no run-time check (D-8110)
- What: `unsafe impl Sync for SessionWeak` relies on the server's `Weak` being cloned and upgraded only on the session thread; no run-time check. Fix: `debug_assert!` that the caller is the session thread, run before `Inner::weak()` and before every upgrade (the session pointer is stored next to the Weak); checked when the session pointer is non-null and `session_thread_` is `Some`. Drops are not checked (see the note). Release unchanged.
- Where: `crates/libtransmission/src/rpc_server.rs`, `crates/libtransmission/src/tests/bug80b_regress.rs` (new), `crates/libtransmission/src/tests/mod.rs`, `docs/audit/batches/A75/BUG-80b-fixer-note.md`.
- Status: done in A75 (commit 2f3999b4; D-8110). Logs in ci-logs/ of the worktree: test-A75-BUG80b-before.log (2 off-thread tests fail with the assert neutralized), test-A75-BUG80b-after.log (5 pass), test-A75-BUG80b-rpc.log (13 pass), test-A75-BUG80b-session.log (39 pass). Unsafe 1866 -> 1871 (+1 production read, +4 test). review FIX round: commit 05f5d0bf (check before upgrade, dead post-join exemption removed, evhttp arg is Box<GencbArg>), log ci-logs/test-A75-BUG80b-r2.log; re-review ACCEPT (D-8111).

### BUG-81 rw10 webseed tests keep the parked webseed alive when an assert fails first (ASan UAF after tr_sessionClose, test only) (D-7920)
- What: test only. `rw10_webseed_golden.rs` parks the webseed in the session-thread thread-local `WS` and clears it only as the last statement of each test; a failing assert first left it alive past tr_sessionClose, and its idle timer read the freed torrent (ASan heap-use-after-free webseed.rs:303/424 -> torrent.rs:1619). Fix: `WsGuard` clears `WS` on the session thread in Drop, created right after the webseed is parked in each of the six tests. No assertion, timing value or test name changed; no production code changed; no test removed.
- Where: `crates/libtransmission/src/tests/rw10_webseed_golden.rs`, `docs/audit/batches/A73/BUG-81-fixer-note.md`.
- Status: done in A73 (commit 25377287; D-7920). Logs in ci-logs/ (main checkout). Before: asan-A73-BUG81-before.log and asan-A73-BUG81-before.out.log (ASan UAF torrent.rs:1619 via webseed on_idle, after an injected panic). After: asan-A73-BUG81-after-inject.log (no ASan error; only the injected failure), asan-A73-BUG81-after.log (6 passed under ASan), asan-A73-BUG81-par10.log (10/10 parallel ASan runs, 0 errors), test-A73-BUG81.log. Review ACCEPT; one low recorded, not fixed: in 5 tests the guard is created after start_webseed, so a 20 s on_session timeout inside start_webseed would leave a later-parked webseed unguarded (line 413's test already creates it first).

### BUG-82 rw10 webseed BadUrl test: Rej published before SentRequest; failed assert hung teardown (D-7940, D-7950)
- What: `request_spans` pushed the first `Fetch` before `Publish(SentRequest)`. A bad URL fails inline, so `Rej` and `UnsetRequests` were published first; the late `SentRequest` then removed the blocks from `unrequested` and they were never offered again. The rw10 BadUrl test's 10 ms poll caught that gap. Without BUG-81's guard, a failed assert left the webseed parked and teardown hung: this is the 10-minute G0 hang. Fix: publish `SentRequest` first (upstream order), then queue the first fetch. The test waits for two `Rej` and the `Sent`, asserts the exact order `[Sent, Rej, Rej]`, and keeps all old asserts. Reach: test-only in practice (`tr_web::fetch` completes inline only for a URL that does not parse, web.rs:756-764; every production webseed URL passes `tr_urlIsValid`).
- Where: `crates/libtransmission/src/webseed.rs` (`request_spans`, comments only beyond the fix), `crates/libtransmission/src/tests/rw10_webseed_golden.rs`, `docs/audit/batches/A73/BUG-82-fixer-note.md`.
- Status: done in A73 (commit fd329184 + this commit; D-7950). Evidence in ci-logs/ (main checkout): before-A73-BUG82-a.{1,2,3}.log (3/3 fail, order Rej, Rej, Sent), after-A73-BUG82-a.log, rw10x30-A73-BUG82.log (30/30 pass), diag-A73-rw10-*.log. Review ACCEPT. Unsafe 1866 -> 1866.

### BUG-83 handshake timeout: on_handshake_done frees the running timer closure (latent aliasing UB) (D-8121)
- What: on the handshake timeout path, `handleTimer` calls the boxed closure through `*mut dyn FnMut` (timer_ev.rs ~377-381); the closure reaches on_handshake_done, which drops the handshake, its `timeout_timer_` and so the closure Box (handshake.rs ~224-228) while `call_mut`'s protected `&mut self` is still live. No access after the free and ASan-silent, but UB under Stacked/Tree Borrows. Found by the RW-15c worker (A75), confirmed by opus review. Severity low-medium.
- Where: `crates/libtransmission/src/handshake.rs`, `crates/libtransmission/src/timer_ev.rs` (track C's C61 holds timer_ev.rs: schedule after C61 integrates, or with a D-683 line-level ruling).
- Fix idea: defer the drop of the handshake/timer until the closure returns (take the timer out and drop it after the callback), or let the timer own a guard that delays freeing a running closure.
- Status: done (C84, D-9001); commit: C84 unit commit.

### BUG-85 RPC group-set speed limits: no range check upstream (-1 wraps); u64 above i64::MAX reads 0 in Rust (D-19014)
- What: two parts. (1) `group-set` with `speed-limit-down`/`speed-limit-up` = -1: the reference 4.1.4 and Rust both accept it and `group-get` reads back 18446744073709552 (no range check in upstream groupSet, rpcimpl.cc:1936). (2) With 18446744073709551615 the reference reads back 18446744073709552, Rust reads back 0: DEV variant_json.017 (variant_json.rs:162-170, BUG-32/JSON-B7, D-3731) turns a u64 above i64::MAX into a Double and groupSet's `value_if::<i64>` ignores it. Evidence: ci-logs/A78-BUG85-reference.log. Ruling D-19014: the deviation stays.
- Where: `UPSTREAM_BUGS.md` (UB-rpcimpl-groupset-001), `DEVIATIONS.md` (DEV variant_json.017), `crates/libtransmission/src/tests/bug85_regress.rs` (new), `crates/libtransmission/src/tests/mod.rs`.
- Status: closed as records (A78, D-8450): UPSTREAM_BUGS row, DEV variant_json.017 sentence, golden tests::bug85_regress; no production change.

### BUG-84 session thread destructor holds is_looping_mutex_ across loopexit and join (shutdown deadlock past the 5 s deadline) (D-8305)
- What: `Drop for tr_session_thread_impl` kept the `is_looping_mutex_` guard across the second `event_base_loopexit` and the join; the session thread's final `toggle_looping` needs that mutex, so once the 5 s wait deadline passed with the loop still busy, the join never returned (C69 gdb logs: session thread in `toggle_looping` -> `Mutex::lock`, main thread in join). Upstream has the same order (session-thread.cc:189-192, :241-243).
- Where: `crates/libtransmission/src/session_thread.rs` (`drop`), `crates/libtransmission/src/tests/bug84_regress.rs` (new), `crates/libtransmission/src/tests/mod.rs`.
- Fix: release the guard right after the `wait_for` and before the loopexit and the join (DEV session_thread.013, UPSTREAM_BUGS BUG-84). Test `SessionThreadTest_bug84DropDoesNotDeadlockPastDeadline` (a queued callback holds the loop past the deadline; fails by a bounded timeout before the fix, passes after; about 6 s).
- Status: done in C77.

### BUG-86 torrent read after a client callback removed it (use after free; D-19027)
- What: a client callback run synchronously on the session thread (ratio/idle limit, completeness) may call tr_torrentRemove, which frees the torrent at once (torrent.cc:780-789 -> session-thread.cc:214-222 -> freeTorrent, torrent.cc:584-602); the caller then reads the freed torrent. Sites: torrent.rs `stop_if_seed_limit_reached` (`is_stopping_` after onRatioLimitHit/onIdleLimitHit; upstream torrent.cc:488), `recheck_completeness_queued` tail after onTorrentCompletenessChanged (`set_dirty`, `mark_changed`, ...; upstream torrent.cc:1857ff), `emit_pending_signals` for callers other than bandwidth_pulse (e.g. peer_mgr.rs:3155). RW-15e closed the peer_mgr reads (re-resolve by id).
- Where: `crates/libtransmission/src/torrent.rs`, `crates/libtransmission/src/tests/bug86_regress.rs` (new), `crates/libtransmission/src/tests/mod.rs`, `docs/audit/batches/A85/BUG-86-fixer-note.md`.
- Fix: each site re-resolves the torrent by id after the callback and returns when it is gone. Test: ratio, idle and completeness callbacks (and set_download_dir, idle pulse) that call tr_torrentRemove, run by `scripts/asan.sh` in the Linux container only (D-19004): heap-use-after-free before, clean after.
- High · torrent tests, ASan · RW-15e · n · sonnet · S
- Status: done (A85, D-8910): torrent part fixed, commits cc44e23a + 6b34de3d, evidence asan-A85-BUG86-before/after(2).log. Rests: init path (`tr_torrentNew` owns a Box) -> RW-19; `&mut self` across a removing callback in `set_files_wanted__2_queued`, compat wrappers `recheck_completeness` / `do_idle_work`, `tr_torrentSetFileDLs` -> RW-19 / BUG-55a; rpcimpl callers -> BUG-86b.
- Status addendum: review rounds done (D-8912).

### BUG-86b rpcimpl continues on a torrent freed by a completeness callback (proposed, D-8911)
- What: `rpcimpl.rs:962`, `:1097`, `:1128`: after `set_files_wanted_queued` (completeness callback) or the gated `set_file_dls` plus `emit_pending_signals(tor)`, `apply()` keeps using the same torrent pointer; a callback that calls tr_torrentRemove leaves it reading a freed torrent (same upstream defect as BUG-86, UB-torrent-001).
- Where: `crates/libtransmission/src/rpcimpl.rs`; test in `tests/bug86_regress.rs` (container ASan only, D-19004).
- Fix idea: re-resolve the torrent by id after each gated call and stop applying when it is gone. Needs an OWNER ruling on the per-torrent RPC result (success or an error).
- Medium · rpcimpl tests, GRPC, ASan · BUG-86 · n · sonnet · S
- Status: done (B83, D-9140): `TorrentSetArgs::apply` re-resolves the torrent by id after each gated call and returns `(result, gone)`; `torrentSet` skips the notify for a removed torrent; RPC result stays success (D-19032); DEV rpcimpl.508; torrentSet also looks each id up at the start of its turn (fix round 1); tests `bug86b_torrent_set_completeness_callback_removes_torrent`, `bug86b_torrent_set_duplicate_id_after_removal`, evidence asan-B83-BUG86b-before/after(2).log. Rests for RW-19 / BUG-55a: rpcimpl.rs `set_file_dls` (`&mut tr_torrent` across the removing callback) and the `gated` closure type `&dyn Fn(&mut tr_torrent)` move to the raw receiver together with torrent.rs `set_files_wanted`. torrent-remove with `ids` [id,id] reads freed memory (F5, no client callback needed): fixed in BUG-86c.

### BUG-86c torrent-remove and the other list walkers read a torrent freed by an earlier turn (D-19033)
- What: `rpcimpl.rs` `torrentRemove` (and `torrentStart/-StartNow/-Stop/-Verify/-Reannounce/-SetLocation`, queue-move notifications): `getTorrents` returns raw pointers; `torrent-remove` with `ids` `[id,id]` (or id plus hash string) calls tr_torrentRemove twice and the second turn reads the freed torrent (`tr_isTorrent` torrent.rs:3044 via rpcimpl.rs:459); an rpc callback that removes a torrent from a notification does the same to later turns (same upstream defect, UB-rpcimpl-remove-001).
- Where: `crates/libtransmission/src/rpcimpl.rs`; tests in `tests/bug86_regress.rs` (container ASan only, D-19004); `docs/audit/batches/B83/BUG-86c-fixer-note.md`.
- Fix: turn the list into ids and look each id up at the start of its turn (skip an id that no longer resolves; result stays success, no new error string); torrent-remove looks the id up again after the REMOVING notification.
- High · rpcimpl tests, GRPC, ASan · BUG-86b · n · sonnet · S
- Status: done (B83, D-9150): ids resolved per turn in torrentRemove, torrentStart(Now), torrentStop, torrentVerify, torrentReannounce, torrentSetLocation and notifyBatchQueueChange; DEV rpcimpl.509, UB-rpcimpl-remove-001; 9 tests `bug86c_*`, evidence asan-B83-BUG86c-before/after.log. Sweep table in the note: no walker outside rpcimpl.rs found.

### BUG-87 shim/fmt.rs: fmt_runtime and the strftime helpers differ from {fmt} on the paths its own library tests cover (D-19040)
- What: the PORT-02h migration of {fmt}'s tests (`shim/fmt_libtests.rs`, 16 tests were `#[ignore]`d) showed: (a) a missing argument or `{`/`{0{}` panicked with texts other than fmt's (`argument index out of range`, `unmatched '{'`; fmt: `argument not found`, `invalid format string`); (b) width and precision counted chars, not display columns (emoji and CJK are 2 wide); (c) the `0` flag put the zeros before the sign (`00-42`); (d) with an explicit align the `0` still switched the fill to zero (`42000`); (e) a NaN argument printed `NaN` (Rust Display), not `nan`; (f) type letters `o`/`x` were ignored; (g) a bool ignored `d` and accepted `c`; (h) a float went through Rust Display (`{}` of 1e-5 gave `0.00001`, `{:f}` was ignored); (i) chrono `%Ez`/`%Oz` gave `+0000` (fmt `+00:00`); the commit also made `%Z` of the gmtime helper `UTC` (fmt's sys_time), which round 2 reverted by OWNER ruling: the helper stands for the `std::tm` of `fmt::gmtime`, whose `%Z` fmt prints from `tm_zone` (`GMT` on glibc), so `%Z` is libc's again and the b67 strftime digest is back at its base value.
- Extra parts found in the same code: (j) a precision on a float printed the Display text cut to N chars (`{:.1}` of -3.5 gave `-`); now the general format, and the type letters `e E g G F` are understood; (k) integer type letters `X`, `b`, `B` were ignored; (l) a field name that is not an identifier (`{ a }`, `{0{}`) was looked up as a name (`argument not found:  a `), fmt says `invalid format string`; (m) a non-finite float with the `0` flag must be padded with spaces (fmt), and `{:F}` prints `NAN`/`INF`. Round 2 (fix round, OWNER rulings: format errors panic with exactly {fmt}'s message; same-kind defects are further parts): (n) a precision on an integer, bool or char cut the text (`{a:>8.3x}`), fmt panics `invalid format specifier` (checked before an overflowing precision); (o) `{a` panicked `invalid format string`, fmt says `missing '}' in format string` (a well-formed argument id without its `}`); (p) panic texts are byte-equal to fmt's: no `: <name>` suffix on `argument not found`, `number is too big` for an overflowing width or precision (was `width is too big` / `precision is too big`). Round 3 (review B87-review2): (q) the field id followed fmt's `parse_arg_id` only in part: `{0a}`, `{01}`, `{0`, `{zz`, `{a:`, `{a:>5`, `{:`, `{a b}`, `{a-b}`, `{a{}` gave other texts than fmt (`invalid format string`, `argument not found`, `unknown format specifier`, `missing '}' in format string`), and an automatic `{}` could be mixed with `{0}` or `{name}` (fmt: `cannot switch from ... argument indexing`); (r) specs fmt rejects that the shim accepted: `{a:00}`, `{a:5.}`, `{a:.x}`, the `0` flag on a string or char, `+`/space on an unsigned, string or bool, `#` on a non-number, `L` on a string, `x`/`d`/`s`/`c` on a kind that does not take it, text after a type letter (`{a:x5}`); (s) specs fmt accepts that the shim ignored or rendered otherwise: sign flags, `#` on integers (`0x`, `0b`, `0` prefixes, zero fill after the prefix), `c` on an integer, an integer type letter on a char (prints the code), widths and precisions from arguments (`{:{}}`, `{a:{n}}`).
- Where: `crates/libtransmission/src/shim/fmt.rs`, `crates/libtransmission/src/shim/fmt_libtests.rs` (`#[ignore]` removed, nothing else), `crates/libtransmission/src/tests/b67_sh_golden.rs` (one digest), `docs/audit/batches/P02/B92-P02h-fmt-note.md`, `docs/audit/batches/B92/BUG-87-callers.md` (static caller review: no production output changes).
- Fix: errors keep being panics with fmt's messages (fmt throws `format_error`; the migrated tests catch the panic and compare the message); display width ported from fmt (`display_width_of`, `//|` lines); sign-aware zero fill, ignored with an explicit align; kind-aware formatting of integers, bools and floats (`FmtArg::kind`); `%Ez`/`%Oz` rewritten before libc strftime; `%z` and `%Z` are libc's (OWNER: `%Z` stays `GMT` on the `std::tm` path of `fmt::gmtime`). Round 3: the replacement-field and spec parser is a 1:1 port of fmt's `parse_replacement_field`, `parse_arg_id`, `parse_dynamic_spec` and `parse_format_specs` (`//|` lines with base.h line numbers), so a spec fmt rejects panics with fmt's message. `fmt_float`, `fmt_fixed` and the other entry points keep their output.
- Medium · shim fmt tests, b67_sh_golden · PORT-02h · n · sonnet · S
- Status: done (B92, commit on branch B92-FM: "BUG-87: fmt shim fixed (errors, display width, zero flag, type letters, floats, chrono %Ez/%Oz/%Z); 16 ignores removed" (0e15e99d) and the round-2 commit "BUG-87: fmt shim round 2 (error texts, integer precision, %Z back to libc)"; see the note for the changed existing test lines); round 3 (review B87-review2): parts (q), (r), (s), anchor shim.fmt.002, tests `runtime_field_id_errors_are_fmts`, `runtime_rejects_what_fmt_rejects`, `runtime_accepts_what_fmt_accepts`, `strftime_gmt_ez_oz`; evidence 456 of 456 cases (round 4: digit-count check of parse_nonnegative_int, check_char_specs before `?`) byte-equal with {fmt} 12.1.0 in `ci-logs/B92-BUG-87-fmt-cxx.log`; not rendered, panic `unsupported format specifier`: `?`, `a A`, `#` on a float (DEV shim.fmt.001)

### BUG-88 inout.rs: a write to an existing path that cannot be opened is dropped with only a log line (A92, D-19045)
- What: `get_fd` found-branch (inout.rs:229-233) returns a failed open with no error set, and `read_or_write_bytes` (:352-354) treats the write as done. The data is lost and the torrent shows no local error. The Cache counts the span as written and drops it; `tr_ioWrite` returns 0. Only the `tr_open_files::get` log "Couldn't open '<path>': .." remains. Read path: the flush drops the block silently, then the disk read fails with rc 21 and still no local error.
- Upstream same: libtransmission/inout.cc:93-96, :146-149; open-files.cc:190-198 logs and returns `{}`. An upstream bug faithfully ported; the create branch (not found) alone sets "Couldn't get '{path}'".
- Repro: ci-logs/A92-S2-F4-repro.log (`<dir>/D/a` a directory instead of the file: flush `(w0 0, rc 0, cache len 0, error type 0)`, log only).
- UPSTREAM_BUGS row text (for the fix unit to file; this entry does not edit UPSTREAM_BUGS.md): "inout: a write to an existing file that cannot be opened is dropped with only a log line; no error reaches the torrent. upstream inout.cc get_fd found-branch / read_or_write_bytes; open-files.cc get logs and returns {}. Status: open, ported 1:1."
- Where: `crates/libtransmission/src/inout.rs` (`get_fd`, `read_or_write_bytes`), `open_files` (`tr_open_files::get`).
- First step: re-read upstream and state what the caller should see (the torrent's local error, as for other write failures), then write the regression test (fails on the base, passes after).
- Medium · GR, G0, GS, RW-19b cell tests · n · sonnet · S
- Status: done (A95 landed fe45e0ea, D-19054).
- Status: done on branch A95-RW (A95, 85023d11; verdict: same in upstream, UB-inout-002, DEV inout.014), gate pending.

### BUG-89 daemon startup race: RPC server answers before the session-close callback is set (D-19047)
- What: `tr_sessionInit` starts the RPC server (`crates/libtransmission/src/session.rs` ~8331) before main calls `set_rpc_callback` (`crates/daemon/src/daemon.rs` ~827-828). A session-close request in that gap gets 200 (rpcNotify, `session.rs` ~2957, sees no callback) but never stops the daemon. `rpc_func_` is a plain field written on the main thread and read on the session thread (`session.rs` ~7637). Upstream has the same order (daemon.cc:888, 904): latent upstream bug, needs an UPSTREAM_BUGS row.
- Where: `crates/libtransmission/src/session.rs`, `crates/daemon/src/daemon.rs`; found in the C87 gate (`ci-logs/hang-C87h-daemon-fail-parallel-1.log`); C87 got a test-only wait (commit 8be43501).
- Fix: the callback is in place before the server can answer; `rpc_func_` is not a plain cross-thread field. Regression test sends session-close in the gap (fails before, passes after).
- Owner: track C after C87 lands; session.rs line ranges go to the OWNER first (D-647). Done by COORD 96 track B (B95), form D of docs/audit/batches/B95/BUG-89-design.md (D-10210..D-10213); DEV session.613, daemon.260, UB-daemon-002.
- Status: done on B95-89, lands with B95.

### BUG-90 BUG-21 escaped the fixed markup of the 409, 421 and web-UI-missing 404 bodies (OWNER ruling, C90)
- What: BUG-21 (d1885d9b) escaped the whole fixed markup of the 409 and 421 bodies and of the web-UI-missing 404 page; only the inserted text is to be escaped.
- Where: `crates/libtransmission/src/rpc_server.rs` (`simple_response_body`); tests `tests/bug90_regress.rs` (black-box, 5 tests); DEVIATIONS row rpc_server.261 corrected.
- Fix: escape only the inserted text in `simple_response_body` (commits d192be41, f14e2602 on branch C90-T).
- Status: done on C90-T, lands with C90.

### BUG-91 unlocked `registration()` table read off the session thread (A95 S7 design K9, D-19050)
- What: `registration()` (`crates/libtransmission/src/session.rs` ~2873) reads `torrents_` with no lock when `set_download_dir` or `on_metainfo_completed` run off the session thread (seed branch). Reads at :2876 and :2884.
- Where: `crates/libtransmission/src/torrent.rs` (`registration`, `registered_torrent_gone`, `emit_pending_signals`: the off-thread table reads). Both table writers already run under the session lock (`start_stop_helpers::freeTorrent`'s own lock, `init`'s lock around `addTorrent`); `addTorrent`'s `# Safety` doc states it (session.rs).
- Upstream: pre-existing in the port; not in the S7 scope of RW-19b (design A95 RW-19b-S7-design.md, Q4).
- Fix: read the table under the session lock or move the read to the session thread; regression test fails before, passes after.
- Medium · GR, G0, GS, RW-19b cell tests · n · sonnet · S
- Status: done (A98, D-10401): `registration()`, `registered_torrent_gone()` and `emit_pending_signals` read `torrents_` under the session lock; writers were already locked, `addTorrent` gets a `# Safety` line only; 3 regress tests (bug91_regress.rs) fail before, pass after; unsafe 1190/758 unchanged; port-only (BUG-86 deviation). Review F1-F6 applied.

### BUG-92 after a `tr_torrentStart` that frees the torrent, rpcimpl.rs:433 and session.rs:5174 pass the freed pointer to client callbacks (A95 S7 design Q6, D-19050)
- What: in `start_torrents` (`crates/libtransmission/src/rpcimpl.rs:431-433`) and in `on_queue_timer` (`crates/libtransmission/src/session.rs:5161-5174`), a completeness callback that removes the torrent during the start leaves the caller holding a freed pointer, which then goes to the STARTED `rpcNotify` (rpcimpl.rs:433) or to the queue-start client callback (session.rs:5166-5174).
- Upstream same: rpcimpl.cc:357-358, :376-377 and session.cc:723-729 pass the same freed pointer. UPSTREAM_BUGS UB-rpcimpl-start-001; DEV rpcimpl.510, session.614.
- Fix (S7d, sec. 2.3 of the design): re-find the torrent by id after the start (`find_live_torrent` in rpcimpl; `torrents_.get(id)` per id in `on_queue_timer`, null means `continue`). 0 extra unsafe. Behaviour change: a client gets no STARTED notify or queue-start callback for a torrent its own completeness callback removed during the start.
- Tests: B92a and B92b in `bug86_regress.rs`, run under container ASan.
- Status: fixed in RW-19b S7d (A95, commit 6ef1b6af); tests B92a/B92b (container ASan); upstream has the same use (rpcimpl.cc:357-358, :376-377, session.cc:723-729); UPSTREAM_BUGS UB-rpcimpl-start-001; DEV rpcimpl.510, session.614. OWNER D-19050. Status: fixed on branch A95-RW; landed A95 fe45e0ea (D-19054).

### BUG-93 a read's pre-read flush failure stopped the torrent inline under the peer's pulse: UAF on the upload read path (A98 S8, D-10409)
- What: the port's pre-read flush for a read (cache.006) can fail a write. On the base, that failure stopped the torrent inline while `pumpAllPeers` -> `pulse` -> `fill_output_buffer` -> `add_next_block(&mut self)` was running: the stop's `remove_all_peers` dropped the swarm's last strong reference, the peer was freed, and `add_next_block` then read `self.io_ref()` (`crates/libtransmission/src/peer_msgs.rs:4795`). Heap-use-after-free.
- Where: `crates/libtransmission/src/cache.rs` (`Cache::read`, the flush before a disk read), `crates/libtransmission/src/session.rs` (`cache_read`), `crates/libtransmission/src/peer_msgs.rs` (`add_next_block`, ~4795 on the base).
- Upstream: not present. Upstream `Cache::read_block` (`libtransmission/cache.cc:175-184`) copies a hit or calls `tr_ioRead` and never writes, so a read never runs the write error step. Port-only; no UPSTREAM_BUGS row.
- Fix: the error step is queued to the session thread (R2, form F3) and a Cache pending-stop guard holds back every further read and write of that torrent until a step for it runs (D-10406); this gives upstream's inline-stop effect without freeing the peer under the pulse. 0 unsafe. Behaviour change on a port-only path (deviation cache.006 extended, cache.010).
- Tests: `bug93_upload_read_flush_error_no_uaf` and G26g `cacheS8PendingStopHoldsBackIo` in `cache_session_thread_test.rs`; container ASan fails on the base (`heap-use-after-free` in `io_ref` <- `add_next_block`) and passes after (rc 0, 0 ASan reports). Mutation MG (guard off) fails G26g and BUG-93.
- High · RW-19b S8 cell tests (G26g, BUG-93) · n · opus · S
- Status: done A98 (D-10409, RW-19b S8a; review fixes D-10406).

### BUG-94 webseed piece-data event and got_data ran on the curl thread: race on torrent and session counters (A98 S10, D-10410)
- What: a webseed's data callback runs on the curl thread and published ClientGotPieceData there; the swarm's handler writes torrent and session counters (`bytes_downloaded_`, date_active/date_changed/is_dirty, session stats) that the session thread uses without the session mutex; `got_data` (connection limiter) raced the same way.
- Where: `crates/libtransmission/src/webseed.rs` (`on_data_received`, `Core::run_in_session_thread`, `run_steps`); tests `tests/bug72_regress.rs` (R94a), `tests/rw10_webseed_golden.rs` (G94b, G94c).
- Upstream: same race (webseed.cc:250-257, :415-416; peer-mgr.cc:869-873, :922-927). UPSTREAM_BUGS UB-peer_mgr-001; DEV webseed.015.
- Fix: form Q1h (0 production unsafe): the event and `got_data` go to the session thread as one queued item in upstream's order, ahead of the task's done function; one safe helper `Core::run_in_session_thread` also used by `Step::Block`. R3 (`WebMediator::clamp` whole-torrent `&mut` on the curl thread) goes to A91 RS-04; R1 to RW-31f.
- High · GR, G0, GS, RW-19b cell tests · n · opus · M
- Status: done A98 (D-10410): R94a fails on base; mutations M94a-f killed; unsafe production 1160 -> 1160, tests 786 -> 789; design and code reviews applied.
- Status (A91, D-10800): R3 closed by A91: per-torrent `tr_bandwidth_share` registered and cleared under the session lock; `WebMediator::clamp` reads only the share; unsafe production -1, tests +2; Miri SB and TB clean.

### BUG-96 tr_dht_impl passed the Box root as libdht's closure while `&mut self` was protected (B101 RW-19c Q5, D-10704)
- What: `announce_torrent(&mut self)` and `periodic(&mut self)` gave libdht the `self_` root pointer as the callback closure; libdht calls the closure synchronously during the call, and the callback reads `mediator_` through the root while `&mut self` is strongly protected: Stacked Borrows UB.
- Where: `crates/libtransmission/src/tr_dht.rs` (892, 996 at 520bd0f3).
- Upstream: no counterpart (upstream passes `this`, tr-dht.cc:321, :376).
- Fix: the closure argument is `self as *mut Self as *mut c_void` at 892 and 996 (closure is `self`, as upstream's `this`); 0 unsafe change; `tr_dht_impl::self_` is now write-only (DC candidate).
- Tests: `DhtTest_BUG96_callbackInsidePeriodic`, `DhtTest_BUG96_callbackInsideSearch` in `crates/libtransmission/src/tests/dht_test.rs`; both fail under Miri Stacked Borrows on the base and pass after (Tree Borrows does not flag the base).
- Status: done B101 (D-10704, D-10705).

### BUG-95 the safe timer API accepts non-Send closures from any thread; the loop thread runs them (RW-31f review 3 H1, D-10604)
- What: `EvTimerMaker::new`, `create` and `EvTimer::set_callback` (timer.h mirror, `Timer::set_callback(Box<dyn FnMut()>)`) take closures that are not `Send` and are callable from any thread; since RW-31f the timer fires on the loop thread (the session thread, or the daemon's main thread), so a closure that captures thread-bound state (an `Rc`, a `Weak<Rc..>`, a `WeakPtr` of a `!Send` object) and is registered on another thread is a data race in safe code. RW-31f does not widen it (the old libevent bridge had the same shape, timer_ev.rs `Bridge::arm`, D-685 M7) and only rewords the loop-thread contract and the session SAFETY text (the loop block in session_thread.rs), which names these captures instead of claiming "no thread-bound state".
- Upstream: not affected (port-only: the Rust timer API is safe code; upstream's `std::function` is not a Rust type).
- Where: the callers found by the S2 grep of the 33 closures registered on the session base (S2-record sec. 5, D-10610 (c); lines re-located at 54269df7): `ip_cache.rs:530` (`rc::Weak<tr_ip_cache>`: created on the `tr_sessionInit` caller thread, `tr_ip_cache::create` at session.rs:8511 inside `tr_session::new_with_rpc_func`, before initImpl is queued; dropped on the `tr_sessionClose` caller thread with the session's fields, session.rs:6898 `Box::from_raw`; its callbacks run on the session thread; the hand-offs are ordered (arming under the loop's `state` lock, the close promise), so a cross-thread create/drop case that is sound only by that order), `rpc_server.rs:2140` (`start_retry_timer`, `rc::Weak<Inner>`; created and run on the session thread, traced), `peer_io.rs:985` (`flush_outbuf_trigger_`, `shim::WeakPtr<tr_peerIo>`) and `peer_io.rs:1160` (IoWatch, `AssertSend<WeakPtr<tr_peerIo>>`; session thread in production, created on a test thread in tests: handshake_test.rs:346, 382, rw31c_peer_io.rs:234, 863), `peer_msgs.rs:2651` (pex timer, `WeakPtr<dyn tr_peerMsgs__virtual>`; session thread), `rpc_conn.rs:286-291, 298-300, 440` (`Arc<SessionWeak>`: `Send` asserted at rpc_server.rs:578/580, upgraded on the session thread only; borderline). Library: `crates/libtransmission/src/{timer_ev.rs,ev_loop.rs,timer.rs}`.
- Fix: a `Send` bound on `Timer::set_callback` / `TimerMaker::create` (the timer.h mirror changes); each caller that cannot meet it is restructured (a `Send` handle, or created on the loop thread through `run_in_session_thread`) or wrapped with a stated SAFETY reason (`AssertSend` with the create/use/drop threads named), as ip_cache does today by order. Candidate alternative: a creation-thread check in `EvTimer::start`. Narrowing of `Bridge::arm` (take the pointer from `&EvTimer`, S1 record M7) goes with it.
- Medium (API change across 6 files; soundness only, no behaviour change expected) · full suite, ASan, timer_test, rw31c/rw31d, session_thread tests, Miri on the session-less parts · RW-31f (landed) · y (timer.rs, peer_io.rs, ip_cache.rs, rpc_server.rs, peer_msgs.rs) · opus · M
- Home: cell A106 (track A, D-19062). No UPSTREAM_BUGS row: no concrete upstream misuse. DEV row timer.002 (DEVIATIONS.md).
- Dependency: BUG-95 row 5 (ip_cache) depends on BUG-99 (lands first).
- Test dependency: until the rebase onto the test cell, BUG-95's head does not build its tests without docs/audit/batches/A106/BUG-95-locked-lines.patch (applied uncommitted; OWNER ruling D-19062). Evidence: test logs docs/audit/batches/A106/I1-t-bug95.log and docs/audit/batches/A106/I1-t-timer.log; natpmp check docs/audit/batches/A106/BUG-95-natpmp-hang.log (no hang, not a regression).
- Status: fixed and integrated on A106 (I7 head 6d10e5e13, was 07f4899e5); DONE: gated on 0ba2ba9a9 (docs/audit/batches/A106/GATE-A114*.md), landed with cell A106 (D-12002).

### BUG-114 single-shot fd read/write that assumes a full transfer (C100 DHT Miri finding, D-11800)
- What: `tr_file_read` (utils.rs:729, upstream utils.cc:170) over `tr_sys_file_read` (file_posix.rs:1199, one read(2) as upstream file-posix.cc:629) returns a truncated buffer when the read is short; under Miri (short fd reads by seed) `dht.dat` is read partly (seed 1003: 94 of 188 bytes) and `init_state` returns early: `DhtTest_loadsStateFromStateFile` and `...ExpiredId` fail or run to the 661 s deadline.
- Fix: the unit first fixes `tr_file_read` / `tr_sys_file_read`, then audits the other single-shot file read/write sites; loops until EOF/size, as a recorded deviation (DEVIATIONS row) with an UPSTREAM_BUGS row.
- Tests: regression is a Miri run of `DhtTest_loadsStateFromStateFile` and `DhtTest_loadsStateFromStateFileExpiredId` without `-Zmiri-no-short-fd-operations`. Evidence: D-11800 (ci-logs/C112-D1-miri, C112-D3-miri, C112-dht-native).
- Home: a later cell, track C (OWNER ruling, D-11800).
- Status: done. `tr_file_read_full` loops until size/EOF (DEV utils.130), copy fallback and write_pidfile continue short writes (DEV file_posix.130, daemon.280). Miri seeds 1001/1003/1005: base loadsState tests time out at 400 s, head passes (ci-logs/C115-W2b-*). Pipe test bug114_file_read_full_continues_short_reads_on_a_pipe.
- Status: DONE (cell C115, COORD 121): gated on C115 818f4be89 (G0 ci-logs/C120-G0.log 2464/0/27; full ASan ci-logs/C121-asan-full.log rc 0, 244 groups); landed on `port`.

### BUG-97 peer_io did_write_ loop unwrapped the outbuf front after the callback: panic when the callback empties the queue (A106 P97, base 15212a09)
- What: `did_write_wrapper` (`crates/libtransmission/src/peer_io.rs`, loop after the did_write_ callback) called `outbuf_info_.front_mut().unwrap()` after the callback; a callback that empties `outbuf_info_` (clear() through close() or reconnect()) made it panic on `None`. Upstream holds a reference into the deque across the callback (peer-io.cc:278-295): UB there.
- Where: `crates/libtransmission/src/peer_io.rs` (did_write_wrapper loop; base lines 1349-1380, panic at 1374:88); test `crates/libtransmission/src/tests/bug97_regress.rs` (`SessionTest_bug97_did_write_callback_empties_queue_does_not_panic`).
- Upstream: same hazard, UB (peer-io.cc:278/287/292/295); UPSTREAM_BUGS UB-peer_io-003; DEV peer_io.130. Not reachable upstream today either: the only did_write_ registrant does not touch the io's queue.
- Fix: the front is read again after the callback as `let Some(front) = .. else { break; }`; the payload and is_piece_data are read before the callback. Only the emptied-queue case is handled; clear-then-push gives wrong accounting (stated in DEV peer_io.130). 0 new unsafe. Commit 924651aa (code tag peer_io.130), test 3d756fdd.
- Tests: base fails (panic at peer_io.rs:1374:88, `docs/audit/batches/A106/BUG-97-base-fail.log`); after passes (`docs/audit/batches/A106/BUG-97-after.log`).
- Low · bug97_regress (base fail, after pass) · n · haiku · S
- Status: fixed and integrated on A106 (I7 head 6d10e5e13, was 07f4899e5); DONE: gated on 0ba2ba9a9 (docs/audit/batches/A106/GATE-A114*.md), landed with cell A106 (D-12002).

### BUG-99 deadline close dropped `ip_cache_` (an Rc) on the closer thread while the session thread upgraded a weak (A106 C99, RD99 review, D-19062)
- What: on the close deadline exit, the `tr_sessionClose` caller thread dropped the session's members, including `ip_cache_` (`Rc<tr_ip_cache>`); an in-flight ip-query done closure on the session thread upgraded its `Weak` at the same time, so Rc and Weak counts changed on two threads.
- Where: `crates/libtransmission/src/session.rs` closeImplPart2 (the take at 6510, DEV session.617); readers after the take: `docs/audit/batches/A106/BUG-99-ip-cache-readers.md`; `crates/libtransmission/src/web.rs` 742-749 (`deadline_exists()` early return, DEV web.611).
- Upstream: the cache is reset on the caller thread (`~tr_session`, session.cc:1533); the retry residue is latent and not reachable (UPSTREAM_BUGS UB-ip_cache-002).
- Fix: the take runs on the session thread at the end of closeImplPart2, so every Rc/Weak count change stays on that thread. Readers after the take: `has_ip_protocol`, `source_address` and `bind_address` return upstream's no-data values (DEV session.617); setSettings tolerates no ip cache after close (`if let Some`); `tr_web::fetch` returns at `deadline_exists()` before any mediator read (DEV web.611).
- Tests: `crates/libtransmission/src/tests/bug99_regress.rs`: `bug99_has_ip_protocol_after_take_is_true`, `bug99_source_address_after_take_is_none`, `bug99_bind_address_after_take_follows_settings`, `bug99_deadline_close_drops_ip_cache_on_session_thread` (the close test fails on the base, deterministically: it waits for the cache drop before the done closure runs); `crates/libtransmission/src/tests/bug99_web_fetch_regress.rs`: `bug99_fetch_after_deadline_reads_no_mediator_value`.
- Evidence: `docs/audit/batches/A106/BUG-99-*-r2.log` (head-bug99-r2, asan-r2, repeat-r2, mod-*-r2, fmt-r2, line-check-r2, count-unsafe-r2); ASan r2: `bug99_web_fetch_regress` clean, `bug99_regress` 4 passed with LEAK(harness) at exit (accepted class in `scripts/asan.sh`, script rc 0). Hang-loop row: `docs/audit/batches/A106/BUG-99-hang-row.txt`.
- Dependency: BUG-95 row 5 (ip_cache) depends on BUG-99 (lands first).
- Status: fixed (branch A106-C99, head 3cab0cdb) and integrated on A106 (I7 head 6d10e5e13, was 07f4899e5); DONE: gated on 0ba2ba9a9 (docs/audit/batches/A106/GATE-A114*.md), landed with cell A106 (D-12002).

### BUG-105 `mut_from_ref`: tr_torrentFindFromId / FromMetainfo / FromMagnetLink return `Option<&mut tr_torrent>` from `&tr_session` (RS-18 scan, A106-X104 21e59430)
- What: `tr_torrentFindFromId`, `tr_torrentFindFromMetainfo` and `tr_torrentFindFromMagnetLink` take `&tr_session` and return `Option<&mut tr_torrent>`; two calls give two live `&mut` to the same torrent. Aliasing hole, no UB shown on a normal path.
- Where: `crates/libtransmission/src/torrent.rs` 3424, 3433, 3447 (clippy::mut_from_ref; docs/audit/batches/A106/RS-18-correctness-scan.md).
- Home: the cell after A106 (with RS-18).
- Status: fixed on branch C115-RS18 (C115 W1, D-12110, DEV torrent.597): the three lookups return `Option<&tr_torrent>`; regression `tests::c40_regress::bug105_lookups_return_shared_references` (compile-level, does not compile on the base); 4 test casts changed (c40_regress x3, c37_regress x1: `t as *const tr_torrent as *mut tr_torrent`). Not integrated; integrated on C115 (not gated, not landed).
- Status: DONE (cell C115, COORD 121): gated on C115 818f4be89 (G0 ci-logs/C120-G0.log 2464/0/27; full ASan ci-logs/C121-asan-full.log rc 0, 244 groups); landed on `port`.

### BUG-106 the session thread holds a protected `&tr_session` without the lock while the daemon's watch-dir add writes session fields under the lock (Stacked and Tree Borrows UB today)
- What: on the session thread, several paths hold a protected `&tr_session` (a function argument) without the session lock. On the daemon thread, `tr_torrent::init` (reached from daemon.rs:359 through `tr_torrentNew`) writes session fields under the lock. Under Stacked Borrows and Tree Borrows this is UB in the daemon with a watch dir.
- Readers, all on the session thread without the lock: `crates/libtransmission/src/tr_utp.rs:297` (`allowsUTP`; it blocks on the lock at session.rs:6964); `crates/libtransmission/src/net.rs:1777` and `net.rs:2047`; `crates/libtransmission/src/session.rs:3723` and `session.rs:7823`.
- Writers, on the daemon thread through `tr_torrent::init` from daemon.rs:359, under the lock: `crates/libtransmission/src/session.rs:8337` and `8341`; `session.rs:7188` and `7204`; `crates/libtransmission/src/torrent.rs:5173`. Correction (A106 J1, D106 sec. 0, joint design sec. 7): `torrent.rs:4990`, `5001`, `5030` and `5051` are daemon-side READS (shared retags of the session under the lock), not writes; they are the reverse rows (the daemon holds a reference while the session thread writes).
- Line numbers are at A106-C19d 18a879c2.
- Evidence: the RW-19d Miri model case M5 (`tests::rw19d_model::m5_shared_whole_vs_field_write`) is UB under SB and TB (`docs/audit/batches/A106/C19d-miri-*.log` on branch A106-C19d; the ignored run is `C19d-miri-ignored.log`). Review: `docs/audit/batches/A106/RW-19d-code-review.md` (A106-RC19d a922ed89; copy it onto A106 with `git show a922ed89:docs/audit/batches/A106/RW-19d-code-review.md`).
- Older than RW-19d: before RW-19d, these sites formed a whole-session `&mut`, which is the M1 shape and worse. The UB is not a regression of RW-19d.
- Home: cell A106, fixed before its gate.
- Plan (OWNER ruling to COORD 107, 2026-11-22; D-line follows): the design note lists every reader/writer pair with lines. For each pair it says whether the same field is read and written (in those words: "a byte-level race") or only the whole-object borrow overlaps. For each pair it gives the form (lock taken, or a narrower borrow), with the unsafe count and the lock-order argument, and upstream's form for each reader. The Miri model M5 must fail on base and pass on the fix under SB and TB. Wherever a byte-level race exists, the unit adds a container test. A separate opus review follows. First candidate: take the lock before `allowsUTP` at tr_utp.rs:296-297 (0 unsafe).
- Design: `docs/audit/batches/A106/BUG-106-design.md`, `BUG-103-106-joint-design.md` (form B), review `BUG-103-106-joint-review.md`; OWNER: form B, R1 lock first.
- Fix (A106 J1): form B, `tr_torrentNew` (torrent.rs) runs the add on the session thread and waits when called off it (inline on it, on a registry miss, or when the caller holds the session lock; refused or dropped post -> null), DEV torrent.596, +1 production unsafe (count 2397 -> 2403: torrent.rs +1, tests/bug106_regress.rs +5; `J1-count-unsafe.log`); R1: tr_utp.rs restart_timer takes the lock before allowsUTP's reference (CORRECTION tr_utp.013, 0 unsafe). In steady state no thread but the session thread writes the table, queue, swarms or groups through an add; the construction window (BUG-101) and teardown (BUG-100/BUG-102) are the other two parts; the inline-under-lock branch is not covered (no production caller reaches it off the session thread: DEV torrent.596). Not in this unit: the daemon side (BUG-107 G1/G2, G3 tr_ctorNew), the constructor window (BUG-101).
- Tests: `crates/libtransmission/src/tests/bug106_regress.rs` T1 (add and duplicate check on the session thread), T2a-c (session.rs port-change snapshot, DHT walk, LPD walk parked at their first element while 10 torrents are added from another thread), T4 refused post (BUG-102 closed flag via the test-only hook `SessionLoops::set_closed_for_test`), T5 dropped unrun (test-only hook `SessionLoops::drop_queued_for_test`), T6 inline under the caller's lock. Base (b6872a8e tests on fdbc0fde code): ASan heap-use-after-free in all three walks (`J1-base-fail-asan-port.log`, `-dht.log`, `-lpd.log`, container); T1, T4, T5 fail natively (`J1-base-fail-native.log`). Head: 7 pass natively and under ASan (`J1-head-bug106.log`, `J1-head-pass-asan.log`); module tests `J1-t-{torrent,session,rpc,utp-net-bug103-rw19d,watchdir,daemon}.log` (daemon: rw31e_signal_mask_per_thread is the watch-dir add end to end; rw25_sighup_reloads_settings). Miri M5: base cases (b106_m5_base_direct_write, b106_race_base_direct_write, rw19d_model m5) UB under SB and TB (`J1-miri-ignored.log`; TB reports b106_m5 as a data race on the retag, not the protected-Frozen write the design expected), fix cases (b106_f1_marshalled_write, b106_f2_lock_first, b106_race_f1_marshalled_write) clean under SB and TB (`J1-miri-sb.log`, `J1-miri-tb.log`) (bug106_model mounted with `#[rustfmt::skip]` on its mod line, the file as written by D106).
- Status: fixed (branch A106-J1) and integrated on A106 (I7 head 6d10e5e13, was 07f4899e5); DONE: gated on 0ba2ba9a9 (docs/audit/batches/A106/GATE-A114*.md), landed with cell A106 (D-12002).
- Run record (110-RJ1run, head 722d7b26 + patches BUG-95, S4, RW-19d, HK-46; logs `docs/audit/batches/A106/J1r-*.log`): S2 base re-run with the CURRENT test text and the four production files of b6872a8e: T1 (bug106_regress.rs:226), T4 (:260) and T5 (:318) FAIL natively and under ASan (per-test runs, `J1r-base-native-T1T4T5.log`, `J1r-base-asan-each.log`); T6 passes; T2a-c: ASan heap-use-after-free (port walk, DHT walk session.rs:3873, LPD walk session.rs:4008), natively the base DHT walk aborts the test process (session.rs:3879). Head: all 7 pass natively (9.66 s) and per test under ASan (module in one process: 7 passed, harness leak exit only); tests::torrent 52 passed, tests::session 26 passed. Miri M5 (`bug106_model`) SB and TB at head: 3 clean, 2 ignored, as before the T5 change.
### BUG-98 EvTimer's own state (flags, interval, callback) was shared with the loop thread as plain members (A106 C98, base a8fd45cd, designs A106-D98 and A106-RD98)
- What: `EvTimer::start`, `stop` and the setters run on the caller thread while `handleTimer` runs on the loop thread of the timer's base; the members were plain (UB-timer_ev-001), `callback_` was a plain `Option<Box<..>>`, the methods took `&mut self`, and the handle's drop rebuilt the Box (a `&mut EvTimer`) while the loop could still touch the timer. A fire between the arm and the `is_running_` store left a fired single shot marked running, so every later start was a no-op.
- Where: `crates/libtransmission/src/timer_ev.rs` (EvTimer, handleTimer, EvTimerHandle::drop), `ev_loop.rs` (run contract text, per-core `cfg(test)` holds).
- Upstream: timer-ev.cc has the same plain members (UB-timer_ev-001); no upstream fix.
- Fix: `interval_`, `is_repeating_`, `is_running_`, `running_alive_` atomics (SeqCst), `callback_` a leaf `Mutex` (never held across a callback, a closure drop, arm or disarm; entry closure mutex, then `callback_`, is the only nesting); inherent methods take `&self`; `is_running_` is stored before the arm (DEV timer_ev.011); the handle disarms before the Box is rebuilt (DEV timer_ev.012). Review changes: `dying_` makes a start during the drop's wait a no-op (DEV timer_ev.013, S3), and `applyChanges` counts an armed entry as running (DEV timer_ev.014, S4).
- Tests: `crates/libtransmission/src/tests/bug98_regress.rs` R98a-d, S3, S4; R98a, R98b and R98d show their base failure under Miri only, R98c, S3 and S4 fail natively on the base. Evidence: `docs/audit/batches/A106/BUG-98-*.log`, `docs/audit/batches/A106/C98e-*.log` (built and run: S3 and S4 fail on the base, 6 bug98 tests pass on head, Miri SB and TB clean, fmt, line-check, count-unsafe).
- Not reachable in production today (both review residuals, fixed inside this unit): S3, a callback that restarts its own timer while another thread's drop waits for it (timer_ev.rs:459-470 at 59d00d2a): the self-restarting session timers (on_now_timer) are reset on the loop thread, where the drop does not wait. S4, an off-thread `set_repeating(false)` racing a fire (timer_ev.rs:282-327 at 59d00d2a): no session timer is reconfigured off the loop thread while armed. R6 stays open and is stated in DEV timer_ev.011: a start that overlaps a single-shot turn already taken is still a no-op, as upstream.
- Low (soundness only; no behaviour change on production paths) · GR, G0, Miri SB and TB on the bug98 tests · BUG-95 (landed) · y (timer_ev.rs, ev_loop.rs) · opus · M
- Part 3 (V98, a timer callback that panics): a timer callback that panics is not caught on the loop's timer path. The loop lines: `ev_loop.rs` `call` (542-556, no catch_unwind) runs the timer turn; the only production catch_unwind is the fd fan-out (ev_loop.rs:804), which re-raises with `resume_unwind` after `fan_out_unwound`; `session_thread.rs` has no catch: the thread dies, `join()` returns Err (456-458) and the destructor re-raises at 472-473 (`resume_unwind`); no `panic = abort` in any profile. So the unwind killed the session thread and left `running_alive_` dangling for `EvTimer::drop` (it formed a dangling `&Cell` and wrote through it into the dead frame). Fixed by a drop guard in handleTimer (DEV timer_ev.015, no new unsafe; the guard type is local to handleTimer, its invariant is stated there); test `bug98_panic_regress.rs` P98a/P98b fails on the base under Miri SB and TB, passes at head (P98b repeats P98a's path: `EvTimerMaker::create` returns the boxed `EvTimerHandle`). Logs `docs/audit/batches/A106/V98-*.log`. Note on the Miri logs (V98 S4): `scripts/miri.sh` appends to its results file, so the `=== summary` counts in `V98-head-miri-*.log` add the base run's 2 UB rows to the head's 2 clean rows; the head pass rests on `failing rows = 0` (V98-head-miri-sb.log:125, -tb.log:125) and on the clean count going from 0 to 2, not on the summary's UB count.
- Status: fixed (branch A106-C98, code review applied, C98b) and integrated on A106 (I7 head 6d10e5e13, was 07f4899e5); DONE: gated on 0ba2ba9a9 (docs/audit/batches/A106/GATE-A114*.md), landed with cell A106 (D-12002).
### BUG-103 the save and queue timers read `torrents_` on the session thread without the session lock while the daemon's watch-dir add pushes under it (A106 C103, D-19062)
- What: `on_save_timer` (snapshot of `torrents_`, queue-file id lookups through the QueueMediator) and `on_queue_timer` (`count_queue_free_slots`, `get_next_queued_torrents`) walk the table on the session thread with no lock. The daemon main thread's watch-dir add (`tr_torrentNew` -> `tr_torrent::init` -> `addTorrent`, `torrents_.add`) pushes to the same vectors under the session lock; a push that reallocates frees the buffer the walk reads: use after free.
- Where: `crates/libtransmission/src/session.rs` (`count_queue_free_slots`, `on_queue_timer`, `on_save_timer`; DEV session.627); readers, writers and the lock-order argument: `docs/audit/batches/A106/BUG-103-note.md`.
- Upstream: same shape, no lock (session.cc:665-750; `onQueueTimer`, `onSaveTimer`, `count_queue_free_slots`); UPSTREAM_BUGS UB-session-555.
- Fix: the smallest lock scope over each read: `count_queue_free_slots` holds the recursive session lock for its walk, `on_queue_timer` for the candidate vector and for each of its two by-id lookups around the start, `on_save_timer` for the snapshot and for `torrent_queue_.to_file`. No lock is held across a save, a start or a callback. 0 new unsafe blocks (the lock lines sit inside blocks that already exist; count-unsafe log C103-count-unsafe.log).
- Tests: `crates/libtransmission/src/tests/bug103_regress.rs` (3 tests; a cfg(test) hook parks the timer mid-walk, 10 torrents are added from another thread, the hook also checks the lock is held). Base 161d0b33: ASan heap-use-after-free in all three (`docs/audit/batches/A106/C103-base-fail-asan.log`, `-detail.log`, `-queue.log`); head: pass (`C103-head-pass.log`, `C103-head-pass-asan.log`).
- Low-Medium · bug103_regress (base ASan fail, after pass) · y · sonnet · S
- Status: fixed (branch A106-C103) and integrated on A106 (I7 head 6d10e5e13, was 07f4899e5); DONE: gated on 0ba2ba9a9 (docs/audit/batches/A106/GATE-A114*.md), landed with cell A106 (D-12002).
- Part B (the 13 residual unlocked `torrents_` readers of `BUG-103-code-review.md`, lines at f4d49008): closed by BUG-106 form B (A106 J1, DEV torrent.596), not by locks at the readers: the only off-session-thread writer of `torrents_` (and of the queue and `swarms_`, joint design F1) was the daemon's `tr_torrentNew`, which now runs on the session thread, so each reader is serialized with every add. B1 session.rs:5861 port-change snapshot, B2 3821 DHT walk, B6 3956 LPD walk: tested (bug106_regress T2a-c: ASan heap-use-after-free on the base, pass at head). B3 3852 and B4 3874 DHT lookups, B5 3920 LPD onPeerFound, B7 4000 LPD setNextAnnounceTime, B8 announcer.rs 2435/3125/784/1518, B9 torrent.rs 6482/6567 verify closures, B10 torrent.rs 4444/5394 posted closures, B11 torrent_magnet.rs 756, B12 peer_mgr.rs 6963: single lookups on the session thread; closed by the same move (T1: the add's writer runs on the session thread). B13 torrent.rs:5348 duplicate check: now inside the marshalled body, on the session thread (T1 "dup_check"). BUG-103's own lock forms stay as coded (OWNER): at session.rs 4869 (`count_queue_free_slots(&self)`, its lock at 4792), 4880 (candidate walk), 4890 and 4897 (by-id lookups around the start), 4944 (save snapshot) and 4965 (`to_file`), the session thread forms a `&tr_session` for `session_lock(&self)` and may wait for the lock; with form B no off-thread add holds the lock while it writes, so the overlap (a protected reference on the session thread while another thread writes under the lock) is gone at each of the six sites in steady state; what remains off the thread under the lock is the curl thread's `clamp` and the daemon's `tr_ctorNew` (`shouldPauseAddedTorrents`; reads, G3 is another unit) and a library caller that holds the lock off the session thread (the inline branch of DEV torrent.596; no production caller).
### BUG-104 safe functions dereferencing raw pointer arguments, hidden from clippy (A106, D-19063)
- What: `session_load_torrents`, `bandwidthGroupRead`, `bandwidthGroupWrite` took raw pointers in safe `pub fn`s inside private modules (never checked by `clippy::not_unsafe_ptr_arg_deref`; `allow(clippy::all)` at the root).
- Where: `crates/libtransmission/src/session.rs` bandwidthGroupRead/Write (~3601, ~3708), call 4641; session_load_torrents ~6842, call in tr_sessionLoadTorrents ~6925. DEV session.628 (unsafe session.rs 287 -> 290 = +3: removed 1, moved 0, new 4). Record: `docs/audit/batches/A106/BUG-104-note.md`; class scan `BUG-104-class-scan.md`.
- Fix: Write takes `&tr_session`; Read and load are `unsafe fn` with `# Safety`, their callers get `unsafe` blocks with `// SAFETY:` (no whole-session `&mut`, RW-19d/BUG-106).
- Status: fixed (branch A106-B104) and integrated on A106 (I7 head 6d10e5e13, was 07f4899e5); DONE: gated on 0ba2ba9a9 (docs/audit/batches/A106/GATE-A114*.md), landed with cell A106 (D-12002); built at I6/I7. Rest of the class: RS-18, RS-19 (next cell).
### BUG-109 a panic on the session thread left a dead session that still accepted posts (close and every post-and-wait hung) (A106, OWNER option U)
- What: a panic in a queued closure, timer or socket callback killed the session thread; its registry entry stayed open, posts were queued to a loop nobody ran, tr_sessionClose waited forever (or, after the close promise, re-raised the panic at session_thread_'s join). Folded in: tr_sessionInit and tr_sessionSet ignored a dropped done Sender.
- Where: `crates/libtransmission/src/session_thread.rs` `tr_session_thread_impl::new` spawn closure, panic hook, `session_thread_panicked`, `resume_unwind_or_abort`, and `shim/conc.rs` `AsyncFuture::get` (DEV session_thread.018); `crates/libtransmission/src/session.rs` ClosePromiseGuard, tr_sessionClose, run_in_session_thread_r (DEV session.629); tr_sessionInitWithRPCCallback, tr_sessionSet (DEV session.630).
- Upstream: an exception leaving the session thread's function (session-thread.cc:164; closures :218/:281, loops :253/:259) calls std::terminate.
- Fix: the port's form of upstream's terminate (session-thread.cc:218): a panic hook chained after the previous one aborts on the marked session thread before any unwind (one line naming the session thread, then std::process::abort); a catch at the spawn closure is the backstop and aborts the same way; test builds keep today's re-raise unless a child-process test turns the cfg(test) flag on. The close guard does not release the closer during an unwind; a refused close post is a second close (assert, return); the done waits of tr_sessionInit/tr_sessionSet assert. ev_loop.rs and shim/gtest.rs unchanged. A task panic re-raised by `AsyncFuture::get` on the session thread (announcer_udp.rs:874; upstream rethrows at announcer-udp.cc:442 and terminates) aborts the same way. Design: docs/audit/batches/A106/BUG-109-design.md (r4); run plan: docs/audit/batches/A106/BUG-109-run-plan.md.
- Tests: `tests::bug109_regress` A1 closure, A2 timer, A3 socket, A4 close, B1 backstop, N1 non-session threads, D1 DNS future re-raise on the session thread (Linux, child process), G0/G1 guard, S1 second close, T1 tr_sessionSet, I1 tr_sessionInit. No existing test changed.
- Other threads: curl (web.rs:729) and verify (verify.rs:624) hang on a panic today; BUG-110.
- Status: run (R109, container, logs docs/audit/batches/A106/R109-*.log). Base: 9 of the 10 cases at 496e6e18 fail (G0 passes), T1 and I1 fail at 3fe41677 (R109-base-bug109.log, R109-base-t1i1.log). Head: 12 of 12 pass in debug (three runs) and in release (R109-head-debug*.log, R109-head-release.log). Mutations M1-M11 each fail their named test (R109-M*.log; M10 does not fail D1, which the plan also expected). Module tests, Miri SB and TB (G0, P98a/b), fmt (after one mod-line reorder commit), line-check, devcheck pass; the nm check finds none of the cfg(test) names and the positive control finds 7 (R109-nm.log). Production unsafe -1 (session.rs 292 -> 291), tests +7 (2397 -> 2403, R109-count-unsafe*.log). After integration all 12 `tests::bug109_regress` cases pass in the I7 lib run (`I7-tests-lib.log`) and after the rebase in `RB1-tests-lib.log` (309 passed 13 ignored 0 failed). Integrated on the cell branch, rebased onto C100 4d2fb2ff; DONE: gated on 0ba2ba9a9 (docs/audit/batches/A106/GATE-A114*.md), landed with cell A106 (D-12002).

### BUG-110 a panic on the curl, verify or tr-signals thread is discarded or leaves waiters polling (A106 D109, OWNER ruling; design sec. 4, rows 2, 3, 7)
- What: three non-session threads are not caught. A panic on the curl thread is discarded at close and leaves every later fetch queued and every post-and-wait caller hung. A panic on the verify thread leaves `verify_thread_id_` set, so `tr_verify_worker::destructor` polls forever and tr_sessionClose hangs with it. A panic in the daemon's `tr-signals` thread leaves SIGTERM/SIGINT/SIGHUP blocked in every other thread, so the daemon stops only on SIGKILL. Upstream, an exception leaving a `std::thread` function calls std::terminate in all three cases.
- Where (lines at c637cc2f):
  - curl thread: `crates/libtransmission/src/web.rs:729` (`Worker::new(..).run()`, run at 606); the join result is discarded at `web.rs:803-808` (`let _ = thread.join()`).
  - verify thread: `crates/libtransmission/src/verify.rs:624` (detached; `verify_thread_func` at 548); the polling loop is `verify.rs:702-706`.
  - tr-signals thread: `crates/daemon/src/daemon_posix.rs:62`; only the `debug_assert!` at line 68 can panic (the thread body is 62-75).
- Upstream: curl thread (web.cc), verify thread (detached `std::thread`) and the session thread are all `std::thread`: terminate. The daemon has no counterpart thread (it uses a libevent signal event on its loop).
- Proposed form: the same abort form as BUG-109 (catch at the closure boundary of the thread, one line naming the thread, then `std::process::abort`).
  - curl: catch at the closure boundary of `web.rs:729`. `web.rs:803-808` stays as is (its Err becomes unreachable).
  - verify: the same form at the spawn closure of `verify.rs:624`.
  - tr-signals: abort on that panic, or make the check at 68 non-panicking (its rc is documented as unable to fail). Either is the unit's choice; the note does not pick one.
- Test scan (to be listed by the unit; the design note does not scan these three threads): tests that panic on the curl, verify or tr-signals thread on purpose, or that rely on today's discard, hang or blocked-signal behaviour. Any such test must become a CHILD test (SIGABRT, Linux only, never on the macOS host: RULEBOOK-OPS "No deliberate crash") or be moved to the container.
- Optional (design sec. 4, row 6): UPnP discovery, `crates/libtransmission/src/port_forwarding_upnp.rs:519`. The promise is dropped unset (Broken), so `finish_discover`'s `get()` on the session thread aborts with "broken promise" instead of the root message. No hang (`close_discover`, 806-813, does not wait). Low priority: the session-thread abort already ends the process. Same form at 519 if taken.
- No change (design sec. 4):
  - DNS lookups for UDP trackers, `shim::async_launch` (`crates/libtransmission/src/shim/conc.rs:533`) started at `announcer_udp.rs:917`: the exception is stored and re-raised by `get()` (conc.rs:545-550) at `announcer_udp.rs:874` on the session thread, so BUG-109 covers it. Dropped unread: discarded (conc.rs:555-559). Matches `std::async`.
  - makemeta checksum worker, `shim::async_launch` at `makemeta.rs:83`: re-raised by `get()` on the caller; matches `std::async`.
  - shim `packaged_task` (`shim/conc.rs:507`): breaks the promise; `get()` panics as in C++; no production caller found.
  - child reaper `subprocess_posix.rs:46`: `child.wait()` only; a panic is not expected. A panic would leave a zombie child, and nothing waits on it. No upstream thread counterpart.
- Status: fixed on branch C115-B110 (C115-F5; tests deccda3da, fix 53ff9fba1; unbuilt and untested at the time of writing: load above 20): curl and verify threads catch at the closure and abort (DEV web.614, verify.008); tr-signals check aborts on Err (DEV daemon_posix.007, D-12150); UPnP skipped. Tests tests::bug110_regress (2 child-process cases, Linux only); scan docs/audit/batches/C115/BUG-110-tests.md. count-unsafe 2450 before and after. Integrated on C115 (not gated, not landed).
- Home: next cell (with RS-18, RS-19, BUG-105).
- Source: docs/audit/batches/A106/BUG-109-design.md section 4 (table rows 2, 3, 6, 7, 4, 5, 9, 8).
- Status: DONE (cell C115, COORD 121): gated on C115 818f4be89 (G0 ci-logs/C120-G0.log 2464/0/27; full ASan ci-logs/C121-asan-full.log rc 0, 244 groups); landed on `port`.

### BUG-113 `RecursiveMutex::release` holds a protected `&self` over the object while its internal unlock and notify run (A106 RV108w, OWNER ruling; same class as BUG-108 part 3)
- What: `RecursiveMutex` keeps bare fields (no `UnsafeCell`), so `release(&self)` holds a strong protector over the frozen padding of `sync::Mutex<Owner>` and the tail after `cv`. That protector spans the internal unlock, so a thread that frees a `RecursiveMutex` right after locking it hits the seed-55 class (a protected `&RecursiveMutex` freed under Miri). The notify itself is under the guard, so native builds are safe.
- Where (lines at A106-D108 924143a7): `crates/libtransmission/src/shim/conc.rs` 278-283 (struct, bare fields) and 351-358 (`RecursiveMutex::release`, notify at 356, drop of the internal guard at 358).
- Reach today: none. Holders of a `RecursiveMutex` (`git grep -n RecursiveMutex refs/heads/A106-D108 -- crates`), by owner kind:
  - production, Arc (3): `session.rs:3395` field `session_mutex_` (built `session.rs:8280`); `session_thread.rs:784` field (Arc; built `session_thread.rs:1029`, accessor `:907`); `webseed.rs:246` field (Arc; built `webseed.rs:867`). The `session_thread.rs:118/742` register signatures are not owners.
  - production, static (1): `log.rs:345` field `message_mutex_` (built `log.rs:354`, the static log_state).
  - tests, Arc (8): `tests/b67_sh_golden.rs:997, 1096`; `tests/bug108_condvar_regress.rs:63`; `tests/bug102b_regress.rs:289`; `session_thread.rs:1094, 1139, 1162` (test register calls); `shim/conc.rs:693`.
  - tests, stack local (1): `tests/b67_sh_golden.rs:1083` (`let rl = RecursiveMutex::new()`, owner is the test frame; not a holder that can outlive the guard, but not Arc or static).
  - Every production owner keeps the object alive through the guard's `Arc` (`RecursiveRawGuard`), so no path frees it while `release` runs.
- Fix form to consider: BUG-108 part 3's one-`UnsafeCell` form (the fields behind one cell, so `release` takes no protector over the padding). Hardening candidate only; no test reaches it today.
- Status: fix committed on C115-B113 (b29e79c74; test 41f7c1abf `tests::bug113_regress`, DEV shim.conc.005); Miri base-fail/head-pass UNRUN (load 28 >= 20 at the time); unsafe in shim +2, count-unsafe total 2451 unchanged. Integrated on C115 (not gated, not landed).
- Home: next cell.
- Source: `git show 5bca0c66:docs/audit/batches/A106/RV108w-review.md` (section "Findings outside the unit", and the notify table rows 6-7).
- Status: DONE (cell C115, COORD 121): gated on C115 818f4be89 (G0 ci-logs/C120-G0.log 2464/0/27; full ASan ci-logs/C121-asan-full.log rc 0, 244 groups); landed on `port`.

### BUG-101 the session constructor's window: D writes and reads session state while the session thread already runs (A106, D-19062; H1 = J3, OWNER ruling)
- What: `tr_session::new_with_rpc_func` spawns the session thread (session.rs 8407), registers it (8485), arms the announcer, peer-manager and now/queue/save timers and posts the RPC start (8502-8523), and the constructing thread keeps writing session fields and reads two more (tail 8545). `tr_sessionInit` then called `bandwidthGroupRead` on that thread (a whole-session `&mut`). Upstream has the same window (session.cc:607-613; `session_thread_` is a member initialiser); it relies on the timer intervals.
- Part 1 (closed, session.619, A106-C102): the constructor returns its own `Box::into_raw` pointer (no Box round trip) and the tail reads by field place.
- Part H1 (this commit, session.639): `bandwidthGroupRead` runs in the init closure on the session thread under the session lock, before initImpl's head. 0 new unsafe (-1 block); `//|` line moved with it, DEV row session.639 (order change, D-695). This is serialization, not "before": a timer can run first (the RPC start is posted after the read through tr_sessionInit; BUG-112). The joint review's M3 holds: this move alone does not close BUG-101.
- Test: `tests::bug101_h1_regress` (hook `session::bwgroup_hooks`, test builds only): base fails, head passes; run plan BUG-101-H1-run-plan.md. RUN (worker 110-R101, container swa, patches BUG-95/S4/RW-19d/HK-46 uncommitted; logs docs/audit/batches/A106/R101-*.log): base 5936a64e fails (`bandwidthGroupRead ran on the constructing thread`, step1); head 3acd1eec passes (step2); filters session:: bug101..104 rw19d bandwidth rpc: base 157 passed + 1 failed (the H1 test), head 158 passed 0 failed, 4 ignored both (step3); unfiltered `--lib --test-threads=1` at head: 2185 passed, 4 failed (subprocess_test SpawnAsync*, helper bin subprocess-test not built by `cargo test --lib` in a fresh target dir), `bug101_h1_regress` passed in it (3b); the 4 pass (7 of 7 subprocess_test) after `cargo build --bin subprocess-test` (3c); ASan groups bug101_h1/102/102b/103, rw19d_model/regress, session_test, rpc_test, session, session_thread: rc 0, all tests passed, harness-only leaks (step4); count-unsafe session.rs 291 at head vs 292 at fdbc0fde (-1, step5).
- Still open (lines at the H1 head, session.rs; list in docs/audit/batches/A106/BUG-101-H1-note.md): 8502 `announcer_` write after its upkeep timer is armed (500 ms), 8503 `peer_mgr_` write after the manager's timers are armed, 8504 `rpc_server_` write after `tr_rpc_server::new` posted start_server (rpc_server.rs:2636; only its registry read at 2250 audited). It posts start_server only when the constructor's dict has rpc-enabled, which no caller passes (tr_sessionInit hands an empty map, session.rs:4660): (latent; closed by BUG-112); 8508-8512 and 8519-8523 the three timer field writes and arms. They are ordered only by the intervals (>= 500 ms) and by what start_server and the RPC listener's requests read. Closing them means building with the session thread not yet running (or holding it behind a start flag released at the end of the constructor), a larger departure from upstream's member-initialiser order: the rest is BUG-111 (OWNER ruling; per-write trace there).
- Corrections: RW-19d-reach.md rows 117/137-140 ("nothing concurrent") corrected; BUG-104's SAFETY at the old call site replaced (DEV CORRECTION session.628).
- Status: BUG-101 closes in this cell for the pointer lineages (Part 1, session.619) and H1 (session.639, branch A106-J3); the rest is BUG-111. Ran: Part 1 by C102 (`C102-bug101-base-fail.log`, `C102-bug101-head.log`, `C102e-mod-bug101.log`, `I5-t-bug101.log`); H1 by worker 110-R101 in the swa container (`R101-step1-base-fail.log` through `R101-step5-unsafe-count.log`: base fails, head passes, filters, unfiltered `--lib`, ASan clean, unsafe 291 vs 292). After integration `tests::bug101_h1_regress` and `bug101_constructor_returns_the_raw_session_pointer` pass in the I7 run (`I7-tests-lib.log`, 148 passed 2 ignored 0 failed) and in the RB1 run (`RB1-tests-lib.log`, 322 selected tests: 309 passed 13 ignored 0 failed). Integrated on the cell branch, rebased onto C100 4d2fb2ff (RB1 logs at 13acf4590: fmt rc 0, line-check OK, devcheck findings 0, count-unsafe total 2417, build rc 0); DONE: gated on 0ba2ba9a9 (docs/audit/batches/A106/GATE-A114*.md), landed with cell A106 (D-12002).

### BUG-111 the session constructor's post-spawn writes: `announcer_`, `peer_mgr_`, `rpc_server_` and the three timer fields are written on D while the session thread can already run (A106, OWNER ruling; split from BUG-101)
- What: the four constructor writes BUG-101 left open (lines at A106-J3 3e724fac = fdbc0fde + H1, `crates/libtransmission/src/session.rs`). D = the tr_sessionInit caller, S = the session thread (spawned 8407, registered 8485). Before 8502, S has only the two ip_cache upkeep timers (30 min, ip_cache.rs:533, armed at 8491) and no queued closure or socket. Torrents are loaded in initImpl, after the constructor, so in the window `torrents_` is empty and the peer listener is not open. The readers of the four fields (grep, J3 head) are torrent.rs:4286/4295/4520/4580/5173/7269, announcer.rs:1926/3419/3563, peer_mgr.rs:3952, session.rs:4437/4733/4766/5145/7390/7631-8048/8569/8593, and the close paths in session.rs 6547-6694.
  - 8502 `announcer_` (store after the upkeep arm at announcer.rs:640, 500 ms, inside `tr_announcer::create`): **borrow-only**. What can run: the upkeep timer (announcer.rs:3680-3700), only if D stalls for >= 500 ms between 640 and the store, plus the ip_cache timers (30 min; the mediator reads settings_, web_ and the timer maker, session.rs:897-905). Upkeep forms a whole `&tr_session` (`session_lock(&self)` 3687, `torrents__2(&self)` 3586). It never reads `announcer_`: the closures that do (3419, 3563) are made only for torrents, and there are none. Nothing is queued and no socket is open.
  - 8503 `peer_mgr_` (store after `tr_peerMgrNew` armed bandwidth 500 ms, peer-info 1 min, rechoke 10 s at peer_mgr.rs:3686/3688/3690): **borrow-only**. What can run: the above plus `bandwidth_pulse` (peer_mgr.rs:6429), if D stalls for >= 500 ms. It takes the lock by registry (session.rs:1724) and `top_bandwidth_` by place; it walks an empty `torrents_`. `reconnect_pulse` (6109) and `make_new_peer_connections` call `peerLimit()` on a whole `&tr_session` (6181, 6909). Neither reads `peer_mgr_`: its readers need a torrent or an incoming peer socket (torrent.rs:4286, peer_mgr.rs:3952, session.rs:8569/8593).
  - 8504 `rpc_server_` (store after `tr_rpc_server::new` posted start_server, rpc_server.rs:2636 -> 2774 -> `run_in_session` 707): **same-field**. No interval protects it. start_server (rpc_server.rs:2237-2350) runs on S at once. It reads the server's own `Inner` and the registry (2250) and binds the listener; it reads no session byte. Once the listener is bound, the socket callbacks run on S. The chain is `on_accept` (rpc_conn.rs:804), then `handle_request` (rpc_server.rs:1810; the 409 path is a whole `&tr_session` via `sessionId()`, 703), then `tr_rpc_request_exec__2` (1575), then `tr_rpc_request_exec` under the session lock (rpcimpl.rs:2378; D holds no lock in the constructor). A `session-get` (rpcimpl.rs:2241) then runs the `anti_brute_force_enabled` getter (rpcimpl.rs:1835) -> `tr_sessionGetAntiBruteForceEnabled` session.rs:8046-8048 `session.rpc_server_.as_deref().unwrap()`. That is a same-field read; before the store it is `None`, so S panics. The `session-set` setter (rpcimpl.rs:1837, `session_mut`) writes through the same field from a whole `&mut tr_session`. Nothing orders the store before such a request: the read is unordered from the post at 2636 until the first S turn after D's next take of the loop's state lock (at the latest the arm at 8519). A client needs one 409 round trip, then the request, and D must be descheduled in that window. Production reach: none (BUG-112 correction): `tr_rpc_server::new` posts start_server only when the constructor's dict has rpc-enabled, which no caller passes (tr_sessionInit and tr_sessionInitWithRPCCallback, the daemon's form at daemon.rs:846, hand an empty map, session.rs:4660; rpc-enabled defaults false, rpc_server.rs:75; the real start is posted by setSettings on S after the store, session.rs:5143-5147). The row is LATENT: it needs a direct call of the public `tr_session::new` / `new_with_rpc_func` with rpc-enabled, and none exists in `crates/` or `tools/`. Upstream has the same order (rpc_server_ member initialiser; load posts start_server) and the same latency. Closed by BUG-112.
  - 8508/8510/8512 `now_timer_`/`queue_timer_`/`save_timer_` writes and 8519/8521/8523 arms through `as_deref_mut`: **borrow-only**. What can run: everything above, including the RPC requests, plus `on_now_timer` from 1 s after 8519 and `on_queue_timer` from 1 s after 8521 (`QueueInterval` 1000 ms, `SaveInterval` 360 s, session.rs:8293/8295). None of them reads the three fields, except each timer's own callback (session.rs:4733/4766 for the now timer). That callback fires after its own store and arm, so the arm's lock orders it. The overlap is the whole `&tr_session` above and the `&mut tr_session` of a `session-set` request.
- Upstream: same window (tr_sessionInit session.cc:607-613; constructor 2275-2289). `session_thread_` starts at 2281, `peer_mgr_` 2285, `rpc_server_` 2286 (its load posts start_server), the timers 2287-2289; `announcer_` is a header default member initialiser (session.h). It relies on the intervals and on RPC latency.
- Proposed form (design note decides): do all post-spawn construction in the posted init closure (S builds announcer_, peer_mgr_, rpc_server_ and the timers under the session lock), or spawn the session thread after it. Either is checked against upstream's member-initialiser order (session.cc:607-613) and recorded as a DEV order change (D-695).
- Medium for the borrow-only rows' class, but the 8504 row is Low (latent: same-field, a None unwrap panics on S, reach none through tr_sessionInit; BUG-112 closes it, the other rows keep their own grading) · test: the design note picks one (8504 can be forced with a test hook that holds D between the post and the store) · y · opus · M
- Status: fixed on branch C115-B111 (cell C115): start gate (DEV session.641, D-12130; design docs/audit/batches/C115/BUG-111-design.md, review 115-R3b applied); test `tests::bug111_regress`; logs ci-logs/C115-F3-*.log (see the DECISIONS line for the base-fail/head-pass figures); not gated, not landed; integrated on C115 (not gated, not landed).
- Home: next cell (with RS-18, RS-19, BUG-105, BUG-110).
- Source: docs/audit/batches/A106/BUG-101-H1-note.md section 2 rows 4-7; this entry's trace (worker 109-P111).
- Status: DONE (cell C115, COORD 121): gated on C115 818f4be89 (G0 ci-logs/C120-G0.log 2464/0/27; full ASan ci-logs/C121-asan-full.log rc 0, 244 groups); landed on `port`.

### BUG-112 the session constructor posts the RPC start before `rpc_server_` is stored (A106, OWNER; LATENT: not reachable in production today)
- What: `tr_rpc_server::new` (rpc_server.rs:2632-2638) posts start_server (2636 -> `start` 2774 -> `run_in_session` 707) before the session constructor stores the field (session.rs:8504; lines at A106-J3 c9b130bb, [8466] at fdbc0fde). A request served in that window goes on_accept rpc_conn.rs:804 -> handle_request rpc_server.rs:1810 -> rpcimpl.rs:2378/2241 -> getter 1835. It panics on S at session.rs:8046-8048 (`rpc_server_.as_deref().unwrap()` on None). The session-set setter (rpcimpl.rs:1837) writes through the same field.
- Reach: **none through tr_sessionInit**. The constructor posts only when its dict has `rpc-enabled` true. Its only caller passes an empty map (session.rs:4660, as session.cc:607), and `is_enabled` defaults to false (rpc_server.rs:75, rpc-server.h:63). The real start is posted on S by setSettings in initImpl (session.rs:5143-5147, session.cc:793), after the store. It is reachable only by a direct call of the public `tr_session::new` / `new_with_rpc_func` with rpc-enabled; there is none in `crates/`. **Correction to BUG-111's 8504 row** (amended in this commit): its "Production reach: the daemon with an RPC client polling at startup" does not hold (the daemon uses tr_sessionInitWithRPCCallback, daemon.rs:846, same empty map; tools/difftest session_modes.rs:143 uses tr_sessionInit); that row is latent. Stale wording elsewhere, not changed here (reported to the COORD): the BUG-89 text says the RPC server is "started inside the constructor" (session.rs:4614-4615, 8400, 8445, DEV session.613, D-10210); BUG-89's ordering still holds, only the wording is off.
- Upstream: the same code shape: the `rpc_server_` member initialiser (session.cc:2286) queues start_server from load (rpc-server.cc:1014) before the member is assigned. It is unreachable for the same reason (session.cc:607). No UPSTREAM_BUGS row.
- Fix (spec r2, review items MUST-1, MUST-2, S1-S9 applied): `tr_rpc_server::new_unstarted` (`#[must_use]`) returns `(Box<Self>, want_start)`; `new` = new_unstarted + start, kept for API shape only (no caller after the fix). `tr_rpc_server::start` takes `&self` (MUST-1). The constructor stores `rpc_server_` and then calls `start()` through `rpc_server_.as_deref()`, so no `&mut tr_rpc_server` is held on the constructing thread once the post lets S serve a request. 0 new unsafe. No `//|` line moves, and the D-side log order is unchanged. The statement order changes (assign before the queued start): DEV session.640 (D-695). Text: docs/audit/batches/A106/BUG-112-design.md sec. 5.
- Other constructors (design sec. 4): 13 sites checked (thread spawn, alt speeds, port forwarding, ip_cache, web, cache, announcer_udp, announcer, peer_mgr, rpc server, the three timers, verifier; lpd/dht/udp_core/utp are built on S). The only hit is `rpc_server_`. announcer_, peer_mgr_ and the timers are BUG-111's borrow-only rows; the ip_cache timers fire after web_ is stored (30 min).
- Test: `tests::bug112_regress` (+1 appended line in tests/mod.rs), hook `rpc_server::start_hooks` (cfg(test), keyed by the RPC port, inside `tr_rpc_server::start` after the post; MUST-2): the base needs no change to the constructor line. The hook does a 409 handshake plus a session-get `fields:["anti-brute-force-enabled"]` on the real RPC port, and the test calls `tr_session::new` directly with rpc-enabled. Base (container only; base = A106-J3 3acd1eec, no BUG-109 code): S panics at session.rs:8051 (8048 at c9b130bb) (`called Option::unwrap() on a None value`), there is no reply, the test's assert `no reply to session-get while the constructor held after the RPC start` fails, and the session is leaked on that path. Head: 200 / false, then tr_sessionClose. Mutation M1 (start before the store, docs/audit/batches/A106/BUG-112-M1.patch) fails it for the base reason, since the hook sits inside `start`.
- Low (latent; a None unwrap on S) · bug112_regress (base fail, head pass, M1, 20 repeats, ASan, container) · y · sonnet · S
- Status: fixed on branch A106-D112 (test, fix, records); RUN by worker 110-R101 in the swa container (logs docs/audit/batches/A106/R112-*.log; uncommitted patches BUG-95, S4, RW-19d, HK-46). Base = head 460910a4 + `session.rs` from A106-J3 3acd1eec (the recipe of the run plan; it compiles, because test commit f1c43851 touches only rpc_server.rs, tests/mod.rs and bug112_regress.rs, so the head's rpc_server.rs = new_unstarted + start with the hook inside `start` builds against the old session.rs): base fails at session.rs:8051:36 (`rpc_server_` None unwrap on S) and bug112_regress.rs:65 (step2); head passes 1 of 1 (step3); M1 mutation fails the same way at session.rs:8052 (step4); module filters rpc_server:: session:: rw31d_web_listener rw18_regress bug101_h1 bug102 bug112: head 97 passed 0 failed, base 96 passed + 1 failed (bug112 only) (step5); repeat 20 of 20 (step6); ASan tests::bug112_regress rc 0 clean (step7); non-test release rlib: `start_hooks::after_post` call and module are cfg(test) in the source, the rlib has 0 hits for after_post and START_HOOKS and one hit for the module NAME in metadata (same single hit for the precedent close_hooks and bwgroup_hooks) (step8); count-unsafe session.rs 291 and rpc_server.rs 5 both unchanged vs fa49184a (step9). DEV session.640. After integration `tests::bug112_regress` passes in the I7 run (`I7-tests-lib.log`) and after the rebase in `RB1-tests-lib.log` (0 failed). Integrated on the cell branch, rebased onto C100 4d2fb2ff; DONE: gated on 0ba2ba9a9 (docs/audit/batches/A106/GATE-A114*.md), landed with cell A106 (D-12002). Code review RC112 (`RC112-review.md`): accept with changes, applied in `8f9ccf5d7`.
- Home: A106.
- Source: docs/audit/batches/A106/BUG-112-design.md (worker 109-D112).

### BUG-102 late done functions ran on the session thread while tr_sessionClose dropped the members (A106 C102/C102c, D-19062; closed flag D102b/RA102)
- What: on the close deadline exit (and for a done function posted just before web went idle) the curl thread's last turn, inside web_'s drop on the closer, posted done functions that the session thread ran while tr_sessionClose dropped the session's members. A **real byte race** on three paths (lines at d0e7acab, at the C102c head in brackets): (1) rpcimpl.rs:1403 -> tr_blocklistSetContent session.rs 7251/7257/7261 [7321/7327/7331] (reads settings_, writes and emits through blocklists_) vs the member drop session.rs:6569 [6610]; (2) rpcimpl.rs:1421 -> tr_torrentNew (writes torrents_) and torrent.rs:5173 (unwraps the reset announcer_) vs the same drop (F-102a, DEV session.622); (3) session.rs:2757 [2757]: a nested fetch read web_ during or after tr_web's drop (heap-use-after-free, T4).
- Where: `crates/libtransmission/src/session.rs` closeImplPart2 (guard 6516, web_ drop 6530, post_final 6541), ClosePromiseGuard 6546, tr_sessionClose 6577 (`# Safety`, member drop 6610), tr_sessionLoadTorrents 6822-6826; `crates/libtransmission/src/session_thread.rs` SessionPoster.closed 787, post 838, post_final 858, run 888. DEV session.621, session.626, session_thread.017; UPSTREAM_BUGS UB-session-554. Record: `docs/audit/batches/A106/BUG-102-note.md`, `BUG-102-closed-flag-addendum.md` (+ review).
- Upstream: same race (~tr_session runs ~tr_web on the closer while late done functions run on the session thread; session.cc:1533, web.cc:227-231).
- Fix: web_ is dropped on the session thread in closeImplPart2; the promise is set by a guard closure that `SessionLoops::post_final` queues behind the done functions the curl join posted and that closes the session's registry entry under the same lock: later posts are refused and dropped unrun on the posting thread. tr_sessionLoadTorrents returns 0 on a refused post instead of waiting (OWNER, review MUST 1). The guard is built before the web_ drop (R-3), so a panic there sets the promise.
- Lock contract (R-5): the tr_sessionClose caller must not hold tr_sessionLock across the call (curl thread waits on it in clamp / webseed on_data_received, session thread on the curl join, caller on the promise): same before the fix and upstream.
- Status of the class: **CLOSED**, except that the promise wait in tr_sessionLoadTorrents is not sound until BUG-108 is in (the setter's set_value may still run after the waiter freed its stack promise; tr_sessionClose's frame keeps `closed_promise` until the session thread has been joined, so its wait was already sound). It rests on: T6 `bug102b_late_callback_post_is_refused_after_close` (container, plain and ASan), T7 `bug102b_post_final_refuses_later_posts`, T8 `bug102b_load_torrents_after_final_guard_returns_empty`, mutations M1 (post_final without the close) and M2 (closed by the guard's body) killed by T6, and the waiter list (addendum sec. 3 as updated; BUG-102-note.md): every run-and-wait API returns on a refused post (mpsc Err, or tr_sessionLoadTorrents' 0); a second concurrent tr_sessionClose is excluded by its `# Safety`. Earlier tests: tests::bug102_regress T3-T5, F-102a.
- Changed lines of an existing test (D-697; RT1 review SHOULD-1/SHOULD-2, `docs/audit/batches/A106/RT1-review.md`): `bug102b_regress.rs`, setup closure of T6 `bug102b_late_callback_post_is_refused_after_close` (the `ptr::read`/`ptr::write` hunk): RS-05 item 1 made `timer_maker_` a non-Option Box (fdbc0fde), then the pair became `mem::replace(tm, Box::new(NoTimerMaker))` + `*tm = Box::new(wrapper)` with a small placeholder maker `NoTimerMaker` (new, linux-only); setup only, no assertion changed.
- Evidence: `docs/audit/batches/A106/C102-*.log` (C102), `docs/audit/batches/A106/C102c-*.log` (closed flag). Production unsafe: C102 +2 (BUG-102) -1 (BUG-101) +1 (F-102a); C102c -2.
- Evidence (C102c code, built and run, worker 107-C102e at ffd2557f): `docs/audit/batches/A106/C102e-*.log` and C102e-asan-base-stub-uaf.txt: T6/T7 fail on the base stub, T6 ASan heap-use-after-free, T8 fails with noB, M1/M2 killed by T6, head green (bug101/bug102/bug102b, modules session/web/rpc/ip_cache/torrent), bug102b 20 of 20, ASan rc 0 (harness leaks only); production unsafe -2 vs 2193e455. devcheck: only the 23 known timer.002 orphans on this branch. Hang row C102-hang-row.txt: ASan passes took 8 s (bug102_regress) and 3 s (bug102b_regress), within 15|8.
- Status: fixed (branch A106-C102) and integrated on A106 (I7 head 6d10e5e13, was 07f4899e5); DONE: gated on 0ba2ba9a9 (docs/audit/batches/A106/GATE-A114*.md), landed with cell A106 (D-12002).

### BUG-100 tr_sessionClose freed the session with `drop(Box::from_raw(session))` (a whole-session retag while other threads held older pointers) (A106 C100, D-19061/D-19062)
- What: the close formed a whole-session Box (protected Unique for the drop) while the session thread (until session_thread_'s join) and, before BUG-102/RW-19c S4, the curl thread could still read the session through older raw pointers.
- Where: `crates/libtransmission/src/session.rs` field list and guard 3425-3461, tr_sessionClose drop block 6687-6707 (DEV session.618; session.357 amended).
- Upstream: `delete session` (session.cc:1533), members destroyed in reverse declaration order; no counterpart to the retag (C++).
- Fix: per-field `drop_in_place(addr_of_mut!((*session).f))` in declaration order, each under catch_unwind, then `dealloc`, then the first panic re-raised; one macro list feeds the drops and an exhaustive guard (E0027/E0025). A second panicking field aborts the process, as the glue does (OWNER ruling after RC100 M2). F-100a removed by RW-19c S4 (web.rs:697/726, session.rs:8324; review A106-RC45), no fallback commit. T2 redesigned for the BUG-102 closed flag (test timer on the session's base): docs/audit/batches/A106/BUG-100-note.md.
- Tests: `crates/libtransmission/src/tests/bug100_regress.rs` T0 (order; fails on base), T1 (glue behaviour), T2 (panicking session-thread join releases config_dir_lock_; mutation C100-M1 fails it), T1b (a plain Box aborts on a second panicking field, child process), T3 (second panicking field aborts, child process; fails with the abort removed); Miri model `tests::bug100_miri_model` (run under Miri SB and TB, see BUG-100-note.md).
- Changed lines of an existing test (D-697; RT1 review SHOULD-1/SHOULD-2, `docs/audit/batches/A106/RT1-review.md`): `bug100_regress.rs`, setup closure of T3 `bug100_second_panicking_field_aborts` (the `ptr::read`/`ptr::write` hunk): RS-05 item 1 made `timer_maker_` a non-Option Box (fdbc0fde), then the pair became `mem::replace(tm, Box::new(NoTimerMaker))` + `*tm = Box::new(wrapper)` with a small placeholder maker `NoTimerMaker` (new, linux-only), so the field holds a valid owned Box at every step; setup only, no assertion changed.
- Evidence: built and run (worker 109-C100), `docs/audit/batches/A106/C100e-*.log`: base: T0 fails, T1 and T2 pass, the earlier catch-version of T3 aborted the process (C100e-base.log, C100e-base-T3.log); mutation C100-M1 fails T2 (lock assertion; C100e-M1.log); C100e head 4 pass and 20/20 repeats, ASan with harness leaks only (C100e-asan*.log); Miri model `tests::bug100_miri_model` (11 cases; C100e-miri-sb.log/-tb.log, same rows in the integration run I5-miri-sb.log/-tb.log): the old forms are meant to show UB, the fixed forms to be clean. Old forms: close_old (`drop(Box::from_raw)`), close_new (`drop_in_place` of the whole object), close_drop_impl (same on a type with a Drop impl), ctor_roundtrip (BUG-101 constructor Box round trip), fa_transmute (F-100a), late_old (BUG-102 late done closure). Fixed forms: close_fields (BUG-100 per-field drop), ctor_raw (BUG-101), fa_owned (RW-19c S4) and fa_raw (fallback), late_drained (BUG-102). Stacked Borrows: 6 UB = close_old, close_new, close_drop_impl, ctor_roundtrip, fa_transmute, late_old; 5 clean = the fixed forms. Tree Borrows: 3 UB = close_old, ctor_roundtrip, late_old; 8 clean = the five fixed forms plus close_new, close_drop_impl, fa_transmute (SB-only UB). Every UB is an expected result of an old form, none is a failure of a fixed form. `C100e-miri-tb.tsv` is a copy of `C100e-miri-sb.tsv` (its rows are the SB rows); the TB result is `C100e-miri-tb.log` (3 UB / 8 clean). C100b (`C100b-*.log`): head 5 pass incl. T1b and the abort-asserting T3, T3 fails with the abort removed. Production unsafe 0.
- Status: fixed (branch A106-C100), built and tested, and integrated on A106 (I7 head 6d10e5e13, was 07f4899e5); DONE: gated on 0ba2ba9a9 (docs/audit/batches/A106/GATE-A114*.md), landed with cell A106 (D-12002).

### BUG-108 a waiter frees its stack promise while `Promise::set_value` still runs on the setter thread (A106, OWNER; design 109-D108)
- What: shim::Promise::set_value took `&mut self`; the waiter (tr_sessionLoadTorrents; tr_sessionClose too in form, but its frame keeps the promise until the join, so only tr_sessionLoadTorrents was exposed) owns the promise in its frame and returns from Future::wait as soon as the setter's unlock publishes the value, before set_value returns, then drops and frees the promise while the setter's protected `&mut` is live (SB/TB UB); both Arc counts of the shared state are the waiter's, so it may also be freed before the setter's futex wake.
- Where: `crates/libtransmission/src/shim/conc.rs` Promise 426 (set_value, Drop), Future::wait; callers session.rs 6887/6909-6926 (tr_sessionLoadTorrents), 6634/6667-6680 (tr_sessionClose). Design: `docs/audit/batches/A106/BUG-108-design.md`; run plan: `BUG-108-run-plan.md`.
- Part 1 (Promise/Future shared state): fix as designed: the promise's fields in one UnsafeCell, `set_value(&self)` clones the Arc before the publish and never touches the promise after (DEV shim.conc.002). No caller edits; class scan: 8 shim Promise/Future users, 2 shared-stack (both covered).
- Part 2 (shim Condvar::notify_all, conc.rs:222-225): the `cv.notify_all()` after the generation unlock could run on a freed Condvar if a notifier holds neither the user lock nor an owning count. Both current users (session_thread is_looping_cv_, verify stop_current_cv_) are covered by their own keep-alive (review `BUG-108-condvar-review.md`), so latent; fixed as the review's A+B: notify under the internal mutex, the two fields in one UnsafeCell (DEV shim.conc.003; shim unsafe +2, counted +0). Test `tests::bug108_condvar_regress` T1 `bug108_condvar_freed_after_wait`, T2 `bug108_condvar_freed_after_wait_any` (Miri SB/TB, needs preemption). Run record (part 2 base): base UB shown under SB (seed 84, rate 0.02; `R108-miri-many-seeds-p2-base-x2-sb-rerun.log`); under TB not shown by a run.
- Part 3 (shim Mutex::release): `notify_one` after the internal unlock touches the Mutex again; a thread that locks, unlocks and frees it in that gap leaves the releaser on freed memory. Reach: verify worker teardown, verify.rs 577-579 against 702/716, by reading, not shown by a run (lines). Fix (OWNER ruling after the first form, notify under the guard with `&Mutex` and no cell, failed Miri at seed 55 rate 0.02 under SB and TB: `R108-miri-p23-head-FAIL-{sb,tb}-seed55.log`): the Mutex fields in one UnsafeCell (as part 2) and the notify under the internal guard; shim unsafe +2 (the cell read in `inner()`, `unsafe impl Sync for Mutex`), counted +0 (DEV shim.conc.004). Test `tests::bug108_mutex_regress` T1 `bug108_mutex_freed_after_release` (Miri SB/TB with preemption). Run results (R108c, head 924143a7 code = 579f9f8c, scripts/miri.sh form, Miri nightly-2026-11-10): `bug108_mutex_freed_after_release` plus part 2's two tests, many seeds 0..63 (`-Zmiri-many-seeds=0..64`) at `-Zmiri-preemption-rate=0.02`: SB clean, TB clean, rc 0 both (seed 55 included; `R108c-miri-many-seeds-p3-head.log`; this run also covers part 2 head, 64 seeds SB and TB). Part 3 base (conc.rs of 60924a3a, Mutex unfixed), same flags: FAILING SEED 0 under SB (not granting access ... strongly protected, argument protector) and under TB (UB, `R108c-miri-many-seeds-p3-base.log`, `R108c-miri-p3-base-tb-seed0.out`): UB shown under SB and TB.
- Upstream: correct (a member function may run while its object is destroyed if it touches nothing after; mutex unlock tolerates destruction after release).
- Tests: `crates/libtransmission/src/tests/bug108_regress.rs` T1 `bug108_stack_promise_freed_after_get`, T2 `bug108_stack_promise_freed_after_poll` (Miri SB and TB; expected to fail on the base and pass after; run, see "What ran" and the Status line; native: both pass in `R108c-p3root-native.log` and in `RB1-tests-lib.log`).
- What ran (logs in `docs/audit/batches/A106/`): `R108-*.log` are COORD 109's R108b runs (part 1 base and head; part 2 base under SB at seed 84 and head at the default seed; part 3 base failure `R108-miri-{sb,tb}-base-mutex.log`; the earlier part 3 form failing at seed 55, `R108-miri-p23-head-FAIL-{sb,tb}-seed55.log`). `R108c-*.log` are this cell's final runs (head, parts 2 and 3 tests, seeds 0..63 at rate 0.02, SB and TB clean, seed 55 included; part 3 base UB at seed 0 under SB and TB; native 5/5; module counts in `R108c-p3root-native.log`). Part 2 base: UB shown under SB (seed 84); under TB not shown by a run.
- Remaining sibling: BUG-113 (RecursiveMutex, next cell) has the same shape and is not part of BUG-108.
- Reliance on std (DEV shim.conc.003, .004): after the internal unlock std's futex mutex still enters wake(&self)/futex_wake on memory a woken thread may already have freed; natively safe (a syscall on an address); Miri could report it inside std (signature: UB report inside std::sys::sync::mutex::futex / futex_wake) at a rare schedule; not seen in the R108c runs (seeds 0..63, SB and TB).
- Evidence: logs as listed above under "What ran" (the planned `BUG-108-miri-*.log` names were never used). count-unsafe.sh (by reading): production 0; tests +1 per test file (bug108_regress.rs, bug108_condvar_regress.rs, bug108_mutex_regress.rs, each with its `// SAFETY:` above); shim/ +2 for part 1, +2 for part 2 and +2 for part 3 (separate figure, D-610; DEV shim.conc.002, .003, .004).
- Run record R108c (logs `docs/audit/batches/A106/R108c-*`): native bug108_regress + condvar + mutex tests 5 passed; module tests passed (shim::conc 19, b67_sh_golden 22, verify 14, session_thread 31, session filter 96, web_test 18, port_forwarding_upnp 7, bug102/bug102b 8; counts not compared with a base run); devcheck rc 0 findings 0; fmt --check not clean only on files outside BUG-108 (bug100_miri_model.rs, bug100_regress.rs) and the order of the three bug108 `pub mod` lines in tests/mod.rs (rustfmt wants them sorted after bug102b_regress; Track B file, not changed); line-check: no `//|` lines in conc.rs or the three tests, good.rs self-test OK; count-unsafe.sh total 2366 at head vs 2363 at c637cc2f (+3, one per test file), missing-SAFETY check rc 0; shim figure `grep -c unsafe shim/conc.rs`: 7 at c637cc2f, 11 at 04451801, 13 at head. Part 1 many-seeds head and base were run by R108b (see handover/worker-109-R108b.md).
- Status: parts 1, 2 and 3 fixed and run (branch A106-D108: part 1 test cf27c03d, fix e21699f7; part 2 test 5d1bf609, fix b9b80d84; part 3 test 60924a3a, first fix 04451801, root fix 579f9f8c). Ran: part 1 base and head, part 2 base (UB under SB at seed 84) and part 3 first form (fails at seed 55) by COORD 109 (`R108-*.log`); final head (root fix) Miri seeds 0..63 at rate 0.02, SB and TB clean, part 3 base UB at seed 0 under SB and TB, native 5 passed (`R108c-*.log`); devcheck rc 0 (`R108c-devcheck.log`), line-check and count-unsafe (`R108c-line-check.log`, `R108c-count-unsafe.log`). `R108c-fmt.log`: fmt not clean only on files outside BUG-108 and the order of the three `pub mod` lines (fixed in the integration, I6 `eeac6d6a4`). Not run: the Miri many-seeds run after the rebase (only the native tests: the three bug108 test files pass in `RB1-tests-lib.log`); the Miri note on std's wake path (DEV shim.conc.003/.004) is by reading. Integrated on the cell branch, rebased onto C100 4d2fb2ff; DONE: gated on 0ba2ba9a9 (docs/audit/batches/A106/GATE-A114*.md), landed with cell A106 (D-12002).

### BUG-107 the daemon's main thread reaches into session state on its own thread: SIGHUP blocklist reload (G1), settings save (G2, with the bandwidth-groups read), config-dir contention check (S1), and the ctor of the watch-dir add and the start-up load (G3) (A106 worker 109-J2)
- What: besides the watch-dir `tr_torrentNew` (BUG-106 form B, worker J1), the daemon thread enters session state in four more places, all while the session thread runs. G1: `daemon.rs` reconfigure -> `tr_sessionReloadBlocklists` (session.rs:7463) replaces `blocklists_` and runs the observers with no lock; the session thread reads the rules for every peer (byte-level race). G2: `SessionRef::save_settings` (start-up save, shutdown save in `SessionGuard::drop`) -> `tr_sessionSaveSettings` (session.rs:4494) reads `settings_` and `bandwidth_groups_` unlocked while RPC session-set and group-set write them on the session thread (H2, the BUG-104 review's finding for daemon.rs 56-59, 80-82, 98, 859). S1: `tr_sessionConfigDirIsContended` (daemon.rs ~851) forms a protected `&tr_session` on the daemon thread (review S1). G3: `tr_ctorNew(&tr_session)` (torrent_ctor.rs:596-605; `downloadDir()` session.rs:1817 read unlocked) from `onFileAdded` and the start-up load (review M1: lock-first would not close it).
- Form (OWNER ruling): no library signature change and no existing test edited (review M2). The daemon marshals each entry to the session thread, posts and waits (`call_on_session_thread`, the daemon.253 pattern). G1, G2, S1: one closure each. G3: ONE closure makes the ctor, runs its setters and `tr_torrentNew` (inline there), frees the ctor and returns a plain value; no `&tr_session` or ctor is held on the daemon thread across the wait. A refused post, or a closure dropped unrun, drops the sender and the wait returns the daemon's existing error form at once: a logged error and the file kept (watch-dir add), a logged error (reload, save, start-up load), StartError::Init (contention check).
- Where: `crates/daemon/src/daemon.rs` (DEV daemon.261, daemon.262; UB-daemon-003). Not touched: torrent.rs `tr_torrentNew` and tr_utp.rs (J1), the constructor window (J3). Unsafe: daemon.rs 20 to 23 (+3).
- Tests: `crates/daemon/tests/bug107_session_thread.rs` (new): g1, g2, s1, g3 park the session thread in a queued closure and require the entry not to finish during the park (base: finishes on the caller's thread, fails) and to finish after the release; `bug107_refused_post_returns_the_error_at_once` (registry miss); `bug107_g1_reload_stress_vs_reader` (ASan companion, probabilistic). Run plan: `docs/audit/batches/A106/BUG-107-run-plan.md`.
- Status: run (worker 110-R107b, branch A106-J2, container, logs `docs/audit/batches/A106/R107-*.log`). The test file did not compile (queries overflow the depth limit: the TR_KEY_* quark constants are a `previous + 1` chain, depth about 258 at TR_KEY_rpc_enabled; the compiler's 256 is too small, `R107-base-limit256-compile-fail.log`); fix `#![recursion_limit = "512"]` with a comment, no assertion changed. Base (daemon.rs, session.rs from f46aae12): g1, g2, g3, s1 park tests FAIL ("finished while the session thread was parked", `R107-base-park.log`); the refused test alone SIGSEGV (deref of 0x10, `R107-base-refused.log`). On the base the test `bug107_refused_post_returns_the_error_at_once` dereferences a bogus session pointer (0x10) and the test process died by SIGSEGV inside the Linux container, as the run plan expected (log `R107-base-refused.log`); no crash signal was sent on the macOS host; the stress test passed on the base (probabilistic, no ASan on the base). Head: all six pass (`R107-head-all.log`), 20 repeats of all six pass (`R107-head-repeat20.log`, committed script scripts/r107-repeat.sh), ASan stress clean (`R107-asan-build.log`, `R107-asan-stress.log`; the ASan build needs the BUG-95, S4, RW-19d and HK-46 patches for the lib tests, `R107-asan-build-nopatch-fail.log`). Daemon targets: base 29 passed in the other targets, head 35 passed (29 plus the 6 new), nothing else changed (`R107-base-daemon-all.log`, `R107-head-daemon-all.log`). `cargo fmt --all --check` in the container: rc 0 (`R107-fmt.log`). Not run: the daemon-loop gate (390), a process-level `--watch-dir` run. After integration the six tests pass again: I7 (`I7-tests-daemon-bug107.log`, `I6-bug107.log`) and after the rebase (`RB1-tests-daemon-bug107.log`, 6 passed 0 failed). Integrated on the cell branch, rebased onto C100 4d2fb2ff; DONE: gated on 0ba2ba9a9 (docs/audit/batches/A106/GATE-A114*.md), landed with cell A106 (D-12002).
