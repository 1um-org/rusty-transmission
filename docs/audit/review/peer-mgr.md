# A01 peer-mgr review

Modules: `peer_mgr`, `peer_mgr_wishlist`, `peer_common`, `tests/peer_mgr_wishlist_test`, `tests/tr_peer_info_test`. Paths are relative to `crates/libtransmission/src/` unless stated otherwise. Reviewer A01 (opus, read-only), branch `port`.

## Summary

- **Confirmed bugs: 10 new.** 1 medium (PM-B1) and 9 low (PM-B2 to PM-B10). 5 are upstream-inherited: PM-B1 (in part), B2, B3, B4, B5 and B8. PM-B10 is test-only.
- **Bugs cited, not repeated:**
  - `UB-peer_mgr_wishlist-001`, from `ledger-bugs.md`: the empty-`unreq` unwrap at `peer_mgr_wishlist.rs:516-524`.
  - `A03-B3`: the `*const` to `*mut` cast for `left_until_done` (DEV peer_mgr.656, `peer_mgr.rs:4853-4856`).
  - `PW-B4`: unsound safe raw-pointer APIs. In this area that is `HandshakeMediator::pad` (`peer_mgr.rs:1543-1549`) and `tr_peer__virtual::request_blocks` (`peer_common.rs:495,566`).
  - `NW-B1`: `tr_pex::from_compact_ipv4/6` (`peer_mgr.rs:4311,4350`).
  - `NW-B8`: `rebuild_webseeds` creates `&mut *self.tor` (`peer_mgr.rs:2731-2734`).
- **Rejected haiku claims: 35.** A further 12 BUG? items were absorbed into confirmed or cited bugs.
- **`unsafe` today**, counting tokens and leaving out comment lines:

  | File | `unsafe` tokens | Blocks | `unsafe fn` |
  |---|---|---|---|
  | `peer_mgr.rs` | 272 | 261 | 11 |
  | `peer_mgr_wishlist.rs` | 14 | 14 | 0 |
  | `peer_common.rs` | 0 | 0 | 0 |
  | `tests/peer_mgr_wishlist_test.rs` | 79 | 79 | 0 |
  | `tests/tr_peer_info_test.rs` | 1 | 1 | 0 |

  None of these are truly required by an FFI boundary: the crate exports no `extern "C"` or `#[no_mangle]` from this area. The haiku "FFI-required" labels in part4 are wrong.
- **Estimated removable unsafe:**
  - `peer_mgr.rs`: about 235 of 272. About 65 go with local edits. About 170 more go with the R1 ownership rewrite. About 35 stay until A03 and A04 replace the raw `*mut tr_torrent` and `*mut tr_session` handles; this is the `tr_peerMgr*`/`tr_torrent*` facade that torrent, session, rpcimpl, resume, tr_dht and tr_lpd call.
  - `peer_mgr_wishlist.rs`: all 14, with R2.
  - Tests: about 78 of 80.
- **Rewrite candidates: 3.**
  - R1: the swarm/manager ownership and pulse model.
  - R2: the Wishlist observer wiring.
  - R3: the `peer_mgr_wishlist_test` fixture (test code only).

## Confirmed bugs

| id | sev | where | what | fix sketch | regression-test idea | upstream-inherited |
|---|---|---|---|---|---|---|
| PM-B1 | medium | `peer_mgr.rs:2221` (doomed observer), `:2840-2857` (`on_torrent_doomed`), `observable.rs:175-186` (`emit` holds `observers_.iter_mut()`), `:102-113`, `:163-165`, `:194-197` (tag drop removes the key), `torrent.rs:4035` (emit site) | **The swarm frees itself inside the `doomed_` emit.** `on_torrent_doomed` runs `drop(Box::from_raw(self))`. That drops `tags_`, and each `ObserverTag` calls `remove(key)` on `tor.doomed_` while `emit` is still iterating `observers_` and still executing the observer being removed. Three faults follow. (a) The BTreeMap is mutated during `iter_mut`. `observable.h` itself says "doesn't support remove-during-emit", so this is UB upstream too. Today it is masked because the swarm is the only `doomed_` observer (`rg doomed_.observe`): add a second observer and the iterator walks a shifted leaf. (b) The running closure's `Box<dyn FnMut>` is freed while it executes (its `&mut` is protected). (c) `Box::from_raw(self)` deallocates memory under a protected `&mut self` (DEV peer_mgr.153). (b) and (c) are UB in Rust's model. M-17 in the ledger covers only the emit-site `&mut`. | Never free the swarm from inside its own observer. `on_torrent_doomed` should only `stop()` and unlink. `freeTorrent` takes the swarm out (`Option<Box<tr_swarm>>`, or `tr_peerMgr::remove_swarm(id)`) and drops it after `doomed_.emit` returns. Separately in A12, make `SimpleObservable::emit` tolerant of removal by iterating a key snapshot and skipping keys that are gone. | Miri unit test in `observable`: an observer drops its own tag during `emit`, and a second observer must still run exactly once. Remove a torrent with peers under ASan, and under Miri once the session can be mocked. | y for (a); n for (b) and (c) |
| PM-B2 | low | `peer_mgr.rs:6111-6192` (`peer_info_pulse`); counters at `:2455-2460`, `:3196-3220`, `:3270-3274`; exposed in `torrent.rs:5378` (`tr_stat.knownPeersFrom`) | **`known_peer_from_count` never goes down on prune.** The pulse clears `connectable_pool` and re-inserts only the kept infos. Upstream (`peer-mgr.cc:2475-2522`) has the same gap. The per-source counters (`u16`) therefore only grow. `knownPeersFrom` overstates, and a long-running torrent with peer churn wraps the counter (wrapping arithmetic). | After pruning, recompute `known_peer_from_count` from the surviving pool (one pass over `from_first()`), or decrement it for each dropped info. | Fill a swarm pool past `get_max_peer_info_count`, run `peer_info_pulse`, then assert `sum(known_peer_from_count) == connectable_pool.len()`. | y |
| PM-B3 | low | `peer_mgr.rs:916-921`; counter at `:671-682` | **Reconnect back-off collapses to zero.** `step` is a `u8`, and `step + 2` wraps when the peer is unreachable and `num_consecutive_fruitless_` is 254 or 255. The result is a 0 s or 10 s interval instead of the 120-minute cap, so a long-dead peer is hammered again. The C++ `uint8_t` wraps the same way. | `step = step.saturating_add(2)`. | `tr_peer_info` with `set_connectable(false)`, call `on_fruitless_connection()` 255 times, then `reconnect_interval_has_passed(now)` must stay false until 7200 s. | y |
| PM-B4 | low | `peer_mgr.rs:4720-4731` (`count() as i8`); callers `rpcimpl.rs:1271` and `tr_peerMgrTorrentAvailability` `:4770` | **Availability count wraps.** With 128 or more peers holding a piece the count goes negative, and 255 becomes `-1`, which is the "we have it" sentinel. `peer-limit` can exceed 127 via RPC. Upstream uses `static_cast<int8_t>`. | `count().min(i8::MAX as usize) as i8`. | A swarm with 200 mock peers holding piece 0: availability is 127, not negative. | y |
| PM-B5 | low | `peer_mgr.rs:981` (`static … UnsafeGlobal<usize>`), `:137`, `:202`, `:216`, `:262`; `shim/global.rs:16` (`unsafe impl Sync`) | **Unsynchronised global counter.** `n_known_connectable` is a process-wide counter with no synchronisation. Production touches it only on the session thread, but the safe `known_connectable_count()` and `tr_peer_info::new`/`Drop` can run on any thread. `cargo test` runs `tr_peer_info_test` and the session tests on parallel threads, which is a data race (UB). Upstream uses a plain `size_t`. | `static N_KNOWN_CONNECTABLE: AtomicUsize` with `Relaxed` `fetch_add`/`fetch_sub`, plus `debug_assert!(prev > 0)`. This removes 4 unsafe. | Spawn 8 threads that each create and drop 1000 port-bearing `tr_peer_info`s, then assert the count returns to its start. Run under TSan or Miri. | y |
| PM-B6 | low | `peer_mgr.rs:2443-2449` (`this_swarm = self as *mut Self` taken from `&mut self`, captured in `advertised_port`); also `:4117-4121`; call site `:1784` (`update_canonical_priority`, reached from `set_listen_port` and `maybe_update_canonical_priority`) | **Stale swarm pointer in the peer_info closure.** The closure's pointer carries the tag of a short-lived `&mut self` reborrow. Every later `&mut tr_swarm` use through `(*tor).swarm` invalidates it under both SB and TB, and the closure runs later, from `on_got_port`, which makes that access UB. It is also a swarm back-pointer held by a `SharedPtr<tr_peer_info>` that may outlive the borrow scope. | Capture the session instead (`let session = (*self.tor).session; move \|\| (*session).advertisedPeerPort()`). The session has root provenance and outlives every peer_info. Better: store the port getter in the swarm as `Rc<dyn Fn() -> tr_port>` and clone it, as upstream copies the `std::function`. The `:2218` and `:4117` sites then share it. | Miri test: `ensure_info_exists`, then a `&mut` swarm call, then `set_listen_port` on the info. Needs the R1 mock context. Until then, ASan swarm runs. | n |
| PM-B7 | low | `peer_mgr.rs:2183-2240` (`tr_swarm::new`: `Box::into_raw`, 8 observers capture `this_ptr`, then `Box::from_raw`) plus `:4707` (`Box::into_raw` again); `:3656-3705` (`tr_peerMgr::new`, timers capture `this_ptr`) plus `:3909`; `peer_mgr_wishlist.rs:1121-1151` (`transmute` erases the mediator lifetime, `Box::from_raw` after the closures capture `this_ptr`); `peer_mgr.rs:4684` (Wishlist stores `&mut self.wishlist_mediator`) | **Box round-trip aliasing (Miri M-03, M-07, M-13, M-14 class).** The re-boxed `Box<Self>` is a Unique child of the raw pointer the closures hold. Any observer or timer write through that pointer pops the Box tag (SB), and later uses through the Box, or through the pointer re-derived by `into_raw`, are UB in the model. This has not been seen at run time: ASan is clean and Wishlist Miri finishes only 6 of 41 tests, with 35 timeouts. | Keep a single provenance: allocate once with `Box::into_raw`, keep only `NonNull<Self>`, and free it in the owner's explicit drop. Never re-box, and do not hand out a second `into_raw`. Final form: R1 and R2 (owned values, with events passed in instead of self-capturing closures). | `MIRI_ONLY=PeerMgrWishlistTest MIRI_TIMEOUT=3000 scripts/miri.sh peer_mgr_wishlist_test` must be clean under SB and TB. After R1, add a Miri swarm-ctor test with a mock torrent. | n |
| PM-B8 | low | `peer_mgr.rs:5104-5112` | **Peer snapshot taken before the lock.** `tr_peerMgrPeerStats` clones `swarm.peers` before `tr_torrent::unique_lock`, the same order as upstream `peer-mgr.cc` (copy, then lock). Today the only caller, RPC, is on the session thread, so this is latent. The function is `pub` and is documented as thread-safe in the C API. | Take the lock first, then iterate `peers` under it with no clone. | A debug-only test calls `tr_torrentPeers` from a non-session thread while peers are added and removed, under TSan. | y |
| PM-B9 | low | Safe `pub fn`s that dereference raw pointer parameters: `peer_mgr.rs:2474`, `2750`, `2818`, `3029`, `3065`, `3138`, `3153`, `3239`, `3942`, `4025`, `4203`, `4266`, `4413`, `4554`, `4701`, `4720`, `4749` (`from_raw_parts_mut(tab, n_tabs)`), `4779`, `4813`, `4885`, `4914`, `5104` (writes `*setme_count`), `5155`, `5194`, `5838`, `5858`, `6220`, `6629`; also `1486`/`1999`/`2183`/`3656` (constructors whose pointers are dereferenced later) | **Unsound safe API.** About 30 functions take raw pointers (and pointer plus length) yet are not `unsafe fn`, so safe code can cause UB with a null or dangling argument. Example: `tr_peerMgrTorrentAvailability(tor, null, 0)` reaches `from_raw_parts_mut(null, 0)`, guarded only by a debug `TR_ASSERT`. The same class as PW-B4 and NW-B1. | Step 1 (mechanical): mark them `unsafe fn` with `# Safety` sections. Callers already sit in `unsafe` blocks. Step 2 (R1): replace them with `&`/`&mut`/slice signatures, for example `tr_peerMgrTorrentAvailability(&tr_torrent, &mut [i8])` and `tr_peerMgrAddPex(&mut tr_torrent, from, &[tr_pex])`. | The compiler enforces the new signatures. The existing `rpc_test`, `torrents_test` and swarm runs show unchanged behaviour. | n |
| PM-B10 | low (tests) | `tests/peer_mgr_wishlist_test.rs:749-753`, `1407/1409`, `1534/1536`, …, `2454/2456`, `2547/2549`, …, `3689/3691`, …, `4722/4724` (every `Wishlist::new(&mut *mediator_ptr)` followed by `let med = unsafe { &*mediator_ptr }`) | **Test aliasing.** The Wishlist stores a pointer derived from the `&mut` reborrow. The next `&*mediator_ptr` is a read through the parent, which disables that Unique child on the mock's non-`UnsafeCell` bytes (`parent_`, `:83`). The Wishlist's later `&self` mediator calls through its stored pointer are then UB under Stacked Borrows. In 11 tests `med` is never used at all. | Create `med` first and derive both from one raw pointer, or (after R2) pass `&mock` per call. Delete the unused `med` bindings. | The same long Miri run as PM-B7 must be clean. | n |

## Unsafe removal

Wire format is not touched by any item below: compact pex, LTEP pex and resume `peers2` stay byte-identical. Every replacement uses std, so no crate is needed. Rule order: (1) std is used throughout; (2) no crate is required; (3) not applicable.

| where | count removable | enabling refactor | dependencies |
|---|---|---|---|
| `peer_mgr.rs:137,202,216,262` (`n_known_connectable`) | 4 | `static AtomicUsize` (PM-B5). std: `core::sync::atomic`. | none |
| `peer_mgr.rs:6278` (`static Msec: UnsafeGlobal<i64>`) | 1 | `const BANDWIDTH_MSEC: u64 = 500` (or a `const fn` on the shim duration). std. | `shim::milliseconds` const-ness (A13) is optional |
| `peer_mgr.rs:1790-1793` (`shim::transform` into a raw out-pointer in `update_canonical_priority`) | 1 | `buf.iter_mut().for_each(\|p\| *p = p.to_be())`, then `tr_crc32c` over `bytemuck`-free `u16::to_ne_bytes` concatenation (a `[u8; 4]`). std. | `tr_crc32c` slice signature (A12) |
| `peer_mgr.rs:1093,1104,1110,1140,1150` (`tr_pex::to_compact*`, `to_variant__2`) | 5 + callers `peer_msgs.rs:2589,2631`, `resume.rs:273,283` | `to_compact(&self, out: &mut Vec<u8>)` and `to_variant(pex: &[tr_pex])`. std `Vec`. | `tr_socket_address::to_compact` slice codec (NW-B1 / A10), A02, A07 callers |
| `peer_mgr.rs:4266-4300` (`tr_peerMgrAddPex` pointer walk), `4311-4380` (`from_compact_ipv4/6`), `4413-4470` (`from_variant`) | ~14 | Slice parameters (`&[tr_pex]`, `&[u8]`, `Option<&[u8]>`, `&[tr_variant]`); one generic `from_compact::<N>` helper. std. | NW-B1 (A10) for `tr_socket_address::from_compact(&[u8])`; callers in A02 (`peer_msgs.rs:2430,2456`), A07 (`resume.rs:295`), A11 (`tr_dht`, `tr_lpd`) |
| `peer_mgr.rs:4385-4395` (`to_variant` buf/offset) | 2 | Write into `Vec<u8>` and pass `&v[..]`. std. | same as above |
| `peer_mgr.rs:4989-5089` (13 `*pch = X; pch = pch.add(1)` writes into `flagStr`) | 13 | Build a local `[u8; 32]` with an index (or `ArrayVec`-free `Vec<u8>` then `copy_from_slice`). std. | none |
| `peer_mgr.rs:4004-4016` (`stats.as_ptr()` writes), DEV peer_mgr.502 | 4 | `let mut st = self.stats.borrow_mut(); st.peer_count += 1; …` in one scope, with the asserts after it. std `RefCell`. | none |
| `peer_mgr.rs:1962-1975` (`CompareAtomsByUsefulness__Deref`, `operator_call__2`) | 2 | Delete: there is no caller (`rg operator_call__2`). | none |
| `peer_mgr.rs:3967` (nested `unsafe` inside `unsafe`) | 1 | Delete the inner block. | none |
| `peer_mgr.rs:6148,6234` (`shim::transform` with `back_inserter`) | 2 | `iter().cloned().collect()` / `extend`. std. | none |
| `peer_mgr.rs:2175,2260,2306,2780,2848,2882,3036,4563,4675,4707,5120,5377` (`unique_lock` raw receivers, DEV peer_mgr.601/104) | ~12 | `tr_swarm::unique_lock(&self)` that returns a guard which borrows only the session mutex (`&'s RecursiveMutex`, A04). It needs the session reference stored in the swarm as a shared handle, not via `(*tor).session`. | A04 (`tr_session` mutex accessor), A13 (`RecursiveRawGuard`) |
| `peer_mgr.rs:1463-1536` (`HandshakeMediator` raw `session_`/`torrents_`/`timer_maker_`) | 6 | Store `NonNull`s behind one `fn ctx(&self) -> &SessionCtx` accessor, then replace with a borrowed context passed per call when the handshake mediator trait (A02 R3) takes it. | A02 R3, A04 |
| `peer_mgr.rs:3334-3588` (24 `WishlistMediator` forwarders) and `peer_mgr_wishlist.rs:640-1151` (14) | 38 | R2: the Wishlist takes `&dyn Mediator` per call, and the swarm calls the Wishlist directly instead of through 15 observables. | A03 for the torrent accessors behind the mediator |
| `peer_mgr.rs` remaining back-pointer derefs: swarm `tor`/`manager`, peers via `SharedPtr::get_unsized()`, `peer_info.get()`, pulses `5375-6770`, callbacks `2474-3140`, `on_handshake_done` `4025-4190`, `on_blocklists_changed` `3797-3820` | ~120 | R1 (below): the manager owns its swarms, peers are `Rc` handles, and the pulses take a `&mut Ctx`. | A02 R4 (peer event queue), A03 (torrent table and handles), A04 (session context), A13 (`shim::SharedPtr` replaced by `Rc`) |
| C-API facade (`tr_peerMgr*` entry points with `*mut tr_torrent`/`*mut tr_session`) | ~35 stay for now | Disappear only when A03 and A04 hand out `&tr_torrent`/ids instead of raw pointers. | A03, A04 |
| `tests/peer_mgr_wishlist_test.rs` (79) | ~78 | R2 plus R3: the mock is passed by `&` and the 15 `parent_` derefs go (the observables become plain method calls on the Wishlist). | R2 |
| `tests/tr_peer_info_test.rs:255` | 1 | Move a clone of `client_sockaddr` into the closure. | none |

## Rewrite candidates

**R1: `peer_mgr.rs` ownership and pulse model.**
- Why rewrite beats patching. About 200 of the 272 unsafe sites come from one raw graph: torrent→swarm (`Box::into_raw`), swarm→torrent/manager/session, peer→swarm (`peer_common.rs:547-548`), closures holding `this_ptr`, and `unsafe fn` pulses with raw receivers (DEV peer_mgr.604). PM-B1, B6, B7 and B9 are symptoms of that graph. Per-site SAFETY comments only concentrate the unsafe.
- Target design:
  1. `tr_peerMgr` owns `HashMap<tr_torrent_id_t, Swarm>`. A torrent refers to its swarm by id. `remove_swarm(id)` runs after the doomed signal, which fixes PM-B1.
  2. `Swarm` holds `peers: Vec<Rc<RefCell<PeerMsgs>>>`, `pool: BTreeMap<tr_socket_address, Rc<RefCell<PeerInfo>>>`, webseeds, `stats: tr_swarm_stats` (a plain field) and `wishlist: Wishlist`. It holds no back-pointers.
  3. Every entry point and pulse is `fn x(&mut self, ctx: &mut Ctx)`. `Ctx` gives `&mut tr_session` and `&mut tr_torrents` slices (from A04/A03).
  4. Peer events come back as a returned or queued `Vec<PeerEvent>` (A02 R4) and are drained by `Swarm::handle(event, ctx)`, with no re-entrant callback.
  5. Timers call `mgr.pulse_*(ctx)` through the session-owned timer closure, which captures the session handle, not `this`.
- Risk: high. It touches A02, A03 and A04 call shapes, and callback ordering, choke and rechoke timing, and pex/announce counts can shift.
- What keeps behaviour identical:
  - The swarm differential suite (`ci-logs/swarm-*-p6-I1b.log`, `swarm-p4-*`, u8 move/rename/verify/speed/blocklist), `docker-smoke`, `rpc-diff`, `tr_peer_info_test`, `peer_mgr_wishlist_test`, `torrents_test` and `rpc_test`.
  - A trace-log diff of the rechoke, reconnect and pex decisions over a recorded session.
  - Port in stages: first the ownership (manager-owned swarms), then the event queue, then the pulses.

**R2: Wishlist wiring (`peer_mgr_wishlist.rs:1064-1160`, `peer_mgr.rs:1999-2100`, `3330-3590`).**
- Why: 14 unsafe sites, a lifetime `transmute`, a Box round-trip (PM-B7), 15 observables and 24 one-line raw forwarders, all to deliver events the swarm already receives itself.
- Target design:
  1. `Wishlist { candidates, salter }` with plain methods: `on_got_have(p)`, `on_got_bitfield(&bf)`, `on_got_block(b)`, `on_peer_disconnect(&has, &active)`, `on_sent_request(span)`, and so on.
  2. `next(&mut self, med: &dyn Mediator, n, has_piece: &dyn Fn(piece) -> bool)` and `upkeep(&mut self, med: &dyn Mediator)`.
  3. The swarm calls these where it now `emit`s. The torrent signals (files wanted, priority, sequential) are forwarded by the swarm's existing observers.
- Risk: medium. Event ordering is the same when the direct calls are placed exactly where the emits are now.
- Behaviour is kept by the 41 wishlist tests with unchanged assertions (the mock calls the methods instead of emitting), plus the swarm runs.

**R3: `tests/peer_mgr_wishlist_test.rs` fixture (4778 lines).**
- Why: the same 3- or 4-piece setup is copied about 40 times, the span-to-bitfield loop about 50 times, `NumRuns` loops are written by hand, and there are 15 raw `parent_` derefs.
- Target design: helpers `make_mediator(pieces, replication)`, `set_spans(&mut bf, &spans)`, `run_n(NUM_RUNS, \|\| …)`, and one `get_spans(setup: impl Fn(&mut Mock, &mut Wishlist))`. The mock holds only `RefCell`s and is passed by `&` (after R2).
- Risk: low (test code).
- Kept identical: every test keeps its name, its inputs and its `EXPECT_*` lines (the `//|` upstream anchors stay on the assertions). Compare test-by-test pass counts before and after, and use a mutation check (flip one `EXPECT`) to show the assertions still bite.

## Rustification

- `peer_common.rs:82-146`: `tr_peer_event__Type(pub u8)` with 15 impl blocks becomes `#[repr(u8)] enum`. `request_blocks(*const tr_block_span_t, n)` becomes `&[tr_block_span_t]` (PW-B4). `tr_peer_event.bitfield: *mut tr_bitfield` becomes `Option<&tr_bitfield>`, or a copy of the bits in the event. `tr_swarm_stats::new` becomes `#[derive(Default)]`.
- `peer_mgr.rs:1414-1418`: the `Ord for tr_socket_address` impl lives in peer_mgr. Move it to `net.rs` next to `PartialOrd`, as `cmp` with `partial_cmp` derived from it, which has no `unwrap_or(Equal)` path.
- `peer_mgr.rs:1413-1416`, `2209`, `3305`: the null `*mut dyn` sentinel (`null_peer_msgs`, DEV peer_mgr.500) becomes `Option<Weak<…>>` or `Option<PeerId>`. `tor.swarm = null_mut()` (`2853`) becomes `Option`.
- `peer_mgr.rs:705-838`: `pex_flags`/`set_pex_flags` do `as i32` round-trips. Use `u8` bit-ops, and one `(flag, getter, setter)` table drives both directions.
- `peer_mgr.rs:677-679`, `918-921`: use `saturating_add` (PM-B3).
- `peer_mgr.rs:757,776,795,814,902,1243,1663,1665,2396,6758-6773`: replace `is_some()`+`unwrap()` with `== Some(true)`, `unwrap_or(false)`, `is_some_and` or `.cloned()`.
- `peer_mgr.rs:1183-1200`, `5289-5336`, `5747-5800`, `6060-6090`: the `compare() -> i32` / `operator_lt` / `operator_call` functors become `Ord` impls or `fn(&a,&b) -> Ordering`. Then `sort_unstable_by(cmp)` replaces the four hand-written bool-to-`Ordering` adapters (`4630-4642`, `5470-5478`, `5885-5893`, `5940-5948`, `6172-6180`).
- `peer_mgr.rs:2285`, `2987`, `3392`, `4899`: `webseeds: Vec<Option<Box<…>>>` is always `Some` (`webseed.rs:1269`), so store `Vec<Box<…>>`.
- `peer_mgr.rs:4554`: `address_type: u8, list_mode: u8` become the typed enums. `5064`/`5071` compare `stats.from` with the typed `tr_peer_from`.
- `peer_mgr.rs:5104-5137`: build a `Vec<tr_peer_stat>` and return it. Only the C shim in `torrent.rs:5730-5750` does `into_raw`, which removes the hidden length contract (DEV torrent.353).
- `peer_mgr.rs:6477`: `get_peer_candidates(&mut OutboundCandidates)` (an out-param) returns a `Vec`. `peer_candidate` (`6502`) stores `(tr_torrent_id_t, tr_socket_address)` instead of raw `tor`/`peer_info`.
- `peer_mgr.rs:6639-6651`: a null `peer_io` failure sentinel becomes `Option`.
- `peer_mgr.rs:1036`, `1232`, `3861`, `5327`, `6096`; `peer_common.rs:586`: drop `#[repr(C)]`, since nothing crosses an FFI boundary.
- `peer_mgr_wishlist.rs:219`: `&Vec<_>` becomes `&[_]`. `232-254` uses `chunk_by`. `284`, `573`, `664`, `693`, `854`, `888`, `916`, `940` become `for … in (a..b).rev()`. `562-569`: `'cont:` with `break` becomes `continue`. `1262-1274`: `impl_: Option<Box<_>>` is always `Some`, so store a `Box`. `1159`: `&mut dyn FnMut` becomes `&dyn Fn`.
- `peer_mgr_wishlist.rs:299-309`, `1214-1249`: give the candidate an `Ord` with `.then_with`/`.reverse()`. The seven `sort_unstable_by(\|a,b\| a.compare(b).cmp(&0))` calls become `sort_unstable()`.
- Manual `while i < n { …; i = i.wrapping_add(1) }` loops become `for` (`peer_mgr.rs:2727`, `4766`, `4864`, `5174`, `5219`, and the wishlist tests throughout).
- `tests/tr_peer_info_test.rs:114-118,124-128,233-252`: use `if let` / `let … else`, and move a clone into the closure instead of a raw `*const`.

## Simplification (DRY/YAGNI/KISS, complexity)

- **DRY:**
  - `peer_mgr.rs:108-175`: the two `tr_peer_info` constructors repeat a 22-field literal. Use a private `base(…)` and delegate.
  - `peer_mgr.rs` has about 65 single-method `impl X { … } }` blocks in lines 1-1413 alone (also `peer_mgr_wishlist.rs`, `peer_common.rs`). Merge to one `impl` per type.
  - `peer_mgr.rs:1568-1586`, `2092-2112`, `3330-3590`: trait impls that only forward to same-named inherent methods. Implement the trait directly. R2 deletes the 24 wishlist forwarders.
  - `peer_mgr.rs:2219-2233`: eight observer registrations of the same shape. Use a small table or macro, or none after R2.
  - `peer_mgr.rs:2455-2460`, `3196-3220`, `3270-3274`, `2318-2330`: the stats `borrow()`-then-`borrow_mut()` counter dance repeats. Use one `fn bump(&self, which, delta)`.
  - `peer_mgr.rs:3204-3205` and `3270-3271`: the duplicated pool-erase-and-decrement sequence becomes one helper.
  - `peer_mgr.rs:4311-4341` / `4350-4380`: `from_compact_ipv4`/`ipv6` become one generic. NW-B1 notes the same codec in `net.rs`.
  - `peer_mgr.rs:5601,5983,6011,6120,6287`: the repeated `for tor in (*(*this).torrents_).iter().copied()` header becomes one iterator accessor.
  - `peer_mgr.rs:2537,2547,2555,2565`: `mark_all_upload_only_flag_dirty()` is repeated in four arms. Run it once after the match for those event types.
  - `peer_mgr_wishlist.rs:377-470`: merge the `inc_`/`dec_replication(_bitfield)` pairs into one function with a signed delta. `716-738`: `find_by_piece`/`find_by_block` become one `position` helper.
- **YAGNI and dead code:**
  - `peer_mgr.rs:1197` `tr_pex::operator_lt` has no caller in the crate (`rg`).
  - `peer_mgr.rs:1952-1975` `operator_call__2` and the `CompareAtomsByUsefulness__Deref` trait have no caller.
  - `peer_mgr.rs:2205,2210`: placeholder `wishlist_mediator` and `get_client_advertised_port` values are overwritten at `2217-2218`.
  - `peer_mgr.rs:4245`: a repeated `contains_key` (already checked at `4224`).
  - `peer_mgr.rs:3953,3957`: the assert and the early return test the same condition.
  - `peer_mgr.rs:1795,1818,1876`: `wrapping_mul` on compile-time constants.
  - `peer_mgr_wishlist.rs:222-226`: the empty-input early return is redundant.
  - `tests/peer_mgr_wishlist_test.rs`: about 20 unused `let med = unsafe { &*mediator_ptr }` bindings (`753`, `1409`, `1536`, `1638`, `1761`, `1881`, `2001`, `2124`, `2224`, `2348`, `3691`, `4321`), and `1162-1164`, a redundant `const _: () = assert!(len == 3)`.
- **KISS and efficiency.** These sorts were "full sort then truncate". Use `select_nth_unstable_by` and then sort only the prefix where the order matters, which keeps the DEV peer_mgr.300/350/351/401/403 semantics:
  - `peer_mgr.rs:4624-4643`
  - `5884-5894` (it also clones the peer list)
  - `6157-6181` (double clone `vals` → `infos` at `6146-6148`)
  - `6611-6613`
  - `6727`: the `picks` clone (DEV peer_mgr.404) goes away with R1.
- **Complexity hot spots.** Each can be split by extracting the guard chains into named predicates:
  - `on_handshake_done` (`4025-4190`, about 17 branches): extract the "accept connected peer" checks into `fn admit(&info, swarm) -> bool`.
  - `rechokeUploads` (`5375-5580`, about 14): split the optimistic-unchoke pick into its own fn.
  - `get_peer_stats` (`4914-5100`, about 14): the flag builder becomes a table of `(predicate, char)`.
  - `peer_callback_bt` (`2474-2647`, about 16): after R1, one `match` with per-event fns.
  - `get_peer_candidates` (`6477-6620`, about 10): already `is_peer_candidate`. Hoist the remaining guards.
  - `candidate_list_upkeep` (`peer_mgr_wishlist.rs:807-973`, about 20, depth 6): split into "drop unwanted", "add new" and "refresh existing" passes.

## TEST-ONLY candidates

- None found in this area. Method:
  - Every `fn` name in `peer_mgr.rs`, `peer_mgr_wishlist.rs` and `peer_common.rs` was checked with `rg -w` for references outside `src/tests/`.
  - Names shared with other types (`operator_lt`, `operator_call__2`, `to_variant__2`, `get_canonical_priority`, `is_connectable`) were checked by hand. `get_canonical_priority` is used at `peer_mgr.rs:1918`, `is_connectable` at `6451`, and `tr_pex::to_compact__2`/`to_variant__2`/`from_variant` at `peer_msgs.rs:2589,2631` and `resume.rs:273,283,295`.
- The dead items `tr_pex::operator_lt` (`1197`) and `CompareAtomsByUsefulness__Type::operator_call__2` plus `CompareAtomsByUsefulness__Deref` (`1952-1975`) have no caller in tests either. They are plain dead code (listed under Simplification), not TEST-ONLY.

## Rejected haiku claims

- `peer_common.rs.md` BUG 1 (`:395` wrap/truncation): spans satisfy `begin <= end` by construction (wishlist `make_spans`), and a request span is a few blocks (numwant at most a few hundred × 16 KiB), far below `u32::MAX`.
- `peer_mgr.rs.part1.md` BUG 2 (`:137` zero-port counter skew): the only caller of `tr_peer_info::new` is `ensure_info_exists` (`:2452`), reached only from `tr_peerMgrAddPex` after `is_valid_for_peers` (`:4286`, `net.rs:2561`), which requires a non-empty port. Incoming peers use `new__2` (no counter). PM-B5 covers the real counter fault.
- `part1` BUG 3 (`:202` double decrement): each `tr_peer_info` drops exactly once, and the increments and decrements are paired on the port-non-empty state (`:137`, `:262`, `:200`). No double-decrement path exists.
- `part2` BUG 1 (`:1418` `None`→`Equal`): `tr_socket_address::partial_cmp` (`net.rs:1067-1075`) always returns `Some`. Moving the `Ord` impl is listed under Rustification.
- `part2` BUG 2 (`:1486` `'static` bound): a design restriction, not a bug. The only constructor passes the session's own timer maker.
- `part2` BUG 3 (`:1536` unbounded lifetime): `fn timer_maker(&mut self) -> &mut dyn TimerMaker` has its output lifetime elided to `&mut self`, so it cannot outlive or alias the mediator borrow.
- `part2` BUG 4 (`:2124` observer `*const tr_bitfield`): the pointer is used only during the synchronous emit (wishlist `peer_disconnect`/`inc_replication_bitfield`). This is a style item (Rustification), with no lifetime escape.
- `part2` BUG 5 (`:2285` unwrap): `tr_webseed::create` always returns `Some` (`webseed.rs:1262-1271`). It is Rustification (`Vec<Box>`).
- `part2` BUG 6 (`:2285` `as u16`): it counts webseeds with non-zero current speed (active fetches), bounded by connection limits far below 65535. It matches the upstream `uint16_t` field.
- `part2` BUG 8 (`:2498` `&mut` into the peer): the `&mut … as *mut` temporary ends in the same expression, with no overlapping live reference in this frame. The cross-frame re-entrancy is the A02 R4 issue and is handled by R1 together with A02.
- `part3` BUG 2 (`:2974` strike → ban mutates peers): `ban()` only sets the info's banned flag and calls `disconnect_soon()` (`peer_msgs.rs:1188-1195`). Peers are removed later in `close_bad_peers`.
- `part3` BUG 3 (`:3259` unwrap panic): `info_that.is_connected()` is set only in `create_bit_torrent_peer` right before `peers.push`, and is cleared on removal, so a connected info always has its peer in `peers`.
- `part3` BUG 4 (`:3811` null swarm): `tr_swarm::on_torrent_doomed` nulls `tor.swarm` inside `freeTorrent` (`torrent.rs:4013-4045`). `freeTorrent` removes the torrent from `torrents_` under the same session lock on the same thread, so `on_blocklists_changed` can never see it.
- `part4` BUG 1 (`:4760` null slice): the only caller, `tr_torrentAvailability` (`torrent.rs:5762`), checks `!tab.is_null() && size > 0`. The unsound signature itself is PM-B9.
- `part4` BUG 2 (`:4119` dangling swarm in the incoming info closure): every peer is removed before the swarm is dropped (`stop()` in `on_torrent_doomed`, `TR_ASSERT(peers.is_empty())` in `Drop`), and pool infos die with the swarm. PM-B6 covers the provenance problem.
- `part4` BUG 3 (`:4189` `&mut *(*swarm).tor`): a single-threaded call under the session lock with no other live torrent reference in this frame. It goes away with R1.
- `part4` BUG 4 (`:4401` dangling view): `try_emplace` with `&[u8]` copies (`variant.rs:574-579`, `V::Alt5(self.to_vec())`).
- `part4` BUG 5 (`:4663` `partial_cmp().unwrap()`): `tr_pex::partial_cmp` always returns `Some` (`peer_mgr.rs:1201-1204`).
- `part4` BUG 7, `:4742` half (`*const`→`*mut` for `has_piece`): `get_unsized()` already yields `*mut`, and `has_piece` takes `&self`. The `:4855` half is A03-B3.
- `part4` BUG 9 (`:4936…` upcast offsets): Rust trait-object upcasts carry the data pointer of the same object. `addr_eq` (DEV peer_mgr.501) compares data addresses, so layout offsets do not matter.
- `part4` BUG 11 (`:5137` hidden length): the contract is honoured by its only consumer `tr_torrentFreePeers` (`torrent.rs:5744-5750`, DEV torrent.353). The API shape is listed under Rustification.
- `part5` BUG 1 (`:6223` dangling during pump): `pulse()` never frees a peer synchronously. Errors only set `disconnect_soon`, and peers are freed in `close_bad_peers` from `reconnect_pulse`, which runs after `pumpAllPeers` (`:6266-6295`).
- `part5` BUG 2 (`:5426` `&mut` while iterating): no element is removed during the loop. The aliasing form is part of the R1 ownership change, with no observed or derivable invalid access beyond PM-B7's class.
- `part5` BUG 3 (`:6684` manager pointer in handshake callback): incoming handshakes are cleared in `Drop for tr_peerMgr` (`:3729-3736`). Outgoing handshakes live in swarm infos, which are destroyed when torrents are freed before `peer_mgr_` is reset (`session.rs:6553`).
- `part5` BUG 4 (`:6392` sign extension): `connection_attempt_time` is 0 or a Unix time below 2^32 until 2106, so the 32-bit field is never overflowed and no negative value occurs.
- `peer_mgr_wishlist.rs.md` BUG 6 (`:379…` replication wrap): inc and dec are paired on the same peer bitfield events, and `candidate_list_upkeep` re-reads the true count. Underflow needs a prior accounting error that was not found.
- `peer_mgr_wishlist_test.rs.part1.md` BUG 1 (`:753` unused `med`): dead code, not a bug (Simplification). The aliasing aspect is PM-B10.
- `part1` BUG 2 (`:83` `parent_` raw pointer): the test fixture outlives every mediator, and the `&mut` field accesses are not overlapped by other live borrows in each closure. It is an unsafe-removal item (R3).
- `part1` BUG 3 (`:595…` `borrow()[&k]` panics where upstream default-inserts): every test inserts all queried pieces. A missing key would fail the test loudly and could never make it pass silently.
- `part1` BUG 4 (`:1172` `wrapping_sub`): constant fixture, spans of 100 with missing counts at most 100, so it cannot wrap.
- `part1` BUG 5 (`:165` `len() as u32`): a 3- or 4-entry test map.
- `part4` BUG 2 (`:4212,4217` step undone): a faithful mirror of the upstream test steps (`//|` lines). The assertions are unchanged, so this is not a port bug.
- `tr_peer_info_test.rs.md` BUG 1 (`:120,130` third argument): upstream `set_connected(time_t, bool is_connected = true, bool is_disconnecting = false)` (`peer-mgr.h:247`). Rust has no default arguments, so `false` is the default.
- `tr_peer_info_test.rs.md` BUG 2 (`:133` `&mut`): upstream is `void merge(tr_peer_info& that)` (`peer-mgr.h:512`), a non-const reference.
- `tr_peer_info_test.rs.md` BUG 3 (`:240,255` raw pointer to a local): the local outlives the info within the iteration (DEV tr_peer_info_test.302). It is Rustification (move a clone).

Absorbed into confirmed or cited bugs:
- `part1:920` is PM-B3.
- `part2:2447` and `part2:2449` (UNSAFE) are PM-B6.
- `part3:2731` is NW-B8.
- `part4:4684` and wishlist `:1124`, `:1130-1144` and `:1151` are PM-B7.
- `part4:4742` (`as i8`) is PM-B4.
- `part4:4855` is A03-B3.
- `part4:5113` is PM-B8.
- Wishlist `:517` and `:522` are UB-peer_mgr_wishlist-001.
- Wishlist tests `part3:2456…` and `part4:3689…` are PM-B10.

Dropped UNSAFE/RUSTIFY labels:
- `part4` UNSAFE "FFI-required — exported C-ABI `tr_*` entry points" (`4556`, `4703`, `4722`, `4751`, `4781`, `4815`, `4887`, `5106`): wrong. There is no `extern "C"`/`#[no_mangle]` in the area. These are Rust callers in torrent, session and rpcimpl, and are removable with A03/A04 (PM-B9).
- `part5` RUSTIFY `5904` ("use `len()` instead of `tr_peerMsgs::size()`"): kept as is. The global count spans all swarms, which is the upstream semantics. The replacement would be a sum over swarms, not a `len()`.

## Coverage

- `docs/audit/files/crates/libtransmission/src/peer_common.rs.md`
- `docs/audit/files/crates/libtransmission/src/peer_mgr.rs.part1.md` … `part5.md`
- `docs/audit/files/crates/libtransmission/src/peer_mgr_wishlist.rs.md`
- `docs/audit/files/crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs.part1.md` … `part4.md`
- `docs/audit/files/crates/libtransmission/src/tests/tr_peer_info_test.rs.md`
- Ledger sweep:
  - `UPSTREAM_BUGS.md`: only `UB-peer_mgr_wishlist-001`, already in `ledger-bugs.md`.
  - `DEVIATIONS.md` rows for `peer_mgr.*`, `peer_mgr_wishlist.*`, `peer_common.*`, `tr_peer_info_test.*` and `peer_mgr_wishlist_test.*`. Compile and replaced-library rows were read. DEV peer_mgr.153 is part of PM-B1, peer_mgr.656 is A03-B3, and peer_mgr.300/350/351/401/403 are under KISS.
  - `DECISIONS.md` was grepped; no bug was knowingly left in beyond the above.
  - `docs/phase4/miri-list.md`: M-07 is part of PM-B7, and M-17 is cited in PM-B1.
  - Cross-area reviews cited: `ledger-bugs.md`, `peer-wire.md`, `net-web.md`, `torrent.md`.
- Code read selectively in `peer_mgr.rs` (about 30 ranges around the cited lines), `peer_mgr_wishlist.rs:370-530,1060-1160`, `peer_common.rs:380-400,585-610`, `observable.rs`, `torrent.rs:4010-4045,5730-5770`, `webseed.rs:440-455,1262-1271`, `net.rs:1067-1075,2561`, `variant.rs:574-579`, `shim/global.rs`, and `upstream/libtransmission/peer-mgr.{h,cc}` (peer_info_pulse, merge, set_connected, observable.h).
