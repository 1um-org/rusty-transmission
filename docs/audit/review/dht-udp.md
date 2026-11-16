# A11 dht-udp review

Modules: tr_dht, tr_udp, tr_lpd, tr_utp, port_forwarding, port_forwarding_natpmp, port_forwarding_upnp, timer, timer_ev, utils_ev, tests/dht_test, tests/lpd_test, tests/timer_test. All paths are relative to `crates/libtransmission/src/`. Target platform is Linux only (PLAN.md:22).

## Summary

- Confirmed bugs: 14. 1 high, 3 medium, 10 low (B14 is in test code). Upstream-inherited: 9. Three more ledger bugs in this area are already confirmed by A16 (`review/ledger-bugs.md`): UB-tr_dht-002, UB-port_forwarding_upnp-002 and UB-port_forwarding_natpmp-001. I re-checked all three at `tr_dht.rs:1297-1324`, `port_forwarding_upnp.rs:299-306` and `port_forwarding_natpmp.rs:410-419` and agree. They are not repeated below. A16 also rejects UB-tr_dht-001 and UB-port_forwarding_upnp-001 (premise wrong), and I agree with both.
- Rejected haiku claims: 28 outright rejections. The rejected list has 36 lines in all: the other 8 are claims merged into B2, B3 or B4, and some others were reclassified as unsafe-removal or rustify items.
- Unsafe blocks in the area: 236 code occurrences (`unsafe {`/`fn`/`extern`/`impl`, comments excluded). Production 201: tr_dht 66, tr_udp 25, tr_lpd 23, tr_utp 10, port_forwarding 15, natpmp 22, upnp 22, timer 0, timer_ev 8, utils_ev 10. Tests 35: dht_test 11, lpd_test 11, timer_test 13.
- Estimated removable: about 127. Production about 98: tr_dht ~38, port_forwarding ~13, tr_udp ~10, tr_lpd ~10, natpmp ~8, upnp ~8, utils_ev ~6, tr_utp ~3, timer_ev ~2. Tests about 29.
- Rewrite candidates: 5. They are the shared owner/self-pointer/mediator pattern (tr_dht, tr_lpd, port_forwarding, timer_ev), EvTimer callback dispatch, natpmp `pulse`, upnp `tr_upnpPulse` with its handle, and utils_ev guards.

## Confirmed bugs

| id | sev | where | what | fix sketch | regression test | upstream-inherited |
|---|---|---|---|---|---|---|
| DHT-UDP-B1 | high | `timer_ev.rs:330-349` (`onTimer` -> `handleTimer(&mut self)`) | `handleTimer` holds a protected `&mut EvTimer` while it runs the user callback. Callbacks routinely restart the same timer through its owner's `Box<dyn Timer>`, which creates a second live `&mut EvTimer`. Examples: `tr_dht.rs:907` (`periodic_timer_.start_single_shot`), `tr_dht.rs:802`, `tr_utp.rs:309` (`restart_timer`), `port_forwarding.rs:387` (`restartTimer`). This is UB under both Stacked and Tree Borrows. `noalias` on `&mut self` also lets LLVM sink the `is_running_ = is_repeating_` store past the opaque callback. If that happens, `start()` sees a stale `is_running_ == true` and returns early, so the timer silently stops. It has not been observed, and Miri never reached this code (see B2). | Do not form `&mut EvTimer` across the callback. Write `(*p).is_running_ = (*p).is_repeating_` through the raw `vself`. Take `let cb: *mut dyn FnMut() = &mut **(*p).callback_.as_mut().unwrap()` and call `(*cb)()`. The closure box is a separate allocation, so a restart inside the callback touches only `EvTimer` fields. | A Miri test (native-lib, `scripts/miri.sh`) that calls `EvTimer::onTimer` directly with a callback that restarts the same timer through the owning `Box<dyn Timer>`. Also re-enable the two `DISABLED` restart tests in `tests/timer_test.rs:361,417`, if they pass, and run them under Miri. | n |
| DHT-UDP-B2 | medium | Self-pointers captured by timer closures or libevent userdata: `tr_dht.rs:463-505` (`this_ptr` in 3 closures, then `Box::from_raw`), `tr_lpd.rs:600-628` (2 closures), `tr_lpd.rs:950` (event userdata from `&mut self`), `port_forwarding.rs:288-297` (`this__p` from the `&mut self` of `startTimer`), `timer_ev.rs:117-134` and `:312` (`event_assign(..., self as *mut Self)` from a transient `&mut self`) | Each captured pointer carries the tag of the box root or of a short-lived `&mut`. The owner later reaches the object through the `Box`: the session calls `dht_.handle_message`, `port_forwarding_.set_enabled`, `lpd_` methods, and every `timer.start*`. Each such call retags Unique and pops the captured tag (Stacked Borrows), so the next callback dereferences an invalidated pointer. It has not been observed at runtime. Miri never ran these paths: `ci-logs/miri-p4.log` shows every `DhtTest_*` stopped on "calling a function pointer through the FFI boundary", and `LpdTest_HelloWorld` stopped in `variant.rs:195`. | Use one ownership pattern (see Rewrite R1). `Box::into_raw` once. The handle and every closure or userdata hold the same raw root pointer, the handle never turns it back into a `Box` until its `Drop`, and accesses never hold a `&mut` across a callback. | After R1, get `DhtTest_*`, `LpdTest_*` and `timer_test` to run under Miri: make the libevent calls native-lib or mock the timer maker as `dht_test` already does. Add a Miri test that fires each timer after an owner `&mut` call. | n |
| DHT-UDP-B3 | medium | `tr_dht.rs:472,1512`, `tr_lpd.rs:604,1458`, `port_forwarding.rs:145,579`; derefs at `tr_dht.rs:550,558`, `tr_lpd.rs:697-705`, `port_forwarding.rs:462-499` | The safe `create(mediator: &mut dyn Mediator)` erases the mediator's lifetime with `transmute` and stores a `'static` raw pointer. Safe code can drop or move the mediator before the object, and then `Drop` (`tr_dht.rs:550,558`) uses it after free. Production is correct only through field order in `tr_session`: `dht_` (`session.rs:3635`) is declared before `dht_mediator_` (`:3638`), and the same holds for `lpd_` at :3640/:3641 and `port_forwarding_` at :3652/:3653. Nothing enforces that order. The tests write the mediator directly while the object holds the pointer (`tests/dht_test.rs:1005-1011,1066`, `tests/lpd_test.rs:223-226`). | Make the object own its mediator: `create(mediator: Box<dyn Mediator>)`. The session-side mediators are a `*mut tr_session` wrapper (session area) and are trivially owned. Tests share mock state through `Rc<RefCell<_>>`. This removes the 3 `transmute`s and about 25 mediator derefs. | A compile-time check: a doc-test or trybuild test showing that dropping the mediator before the object no longer compiles, or is impossible by construction. The existing `DhtTest_*`, `LpdTest_*` and port-forwarding tests stay green. | n |
| DHT-UDP-B4 | medium | Safe fns that dereference caller raw pointers or free caller-supplied pointers: `tr_udp.rs:578-605` (`pub fn tr_udp_core::sendto(buf: *const c_void, .., to: *const sockaddr, ..)` derefs `to` and builds a slice from `buf`); `tr_dht.rs:119-148` (`tr_dht__API` default methods), `:199` (`tr_dht::handle_message`), `:215` (`add_pex`); `tr_utp.rs:314` (`timer_callback`); `utils_ev.rs:49,58,94,103,139,148` (`*_unique_ptr::new/reset` are safe and their `Drop` frees the pointer: safe double free); `tr_udp.rs:71,76,81` and `tr_lpd.rs:208,213` (`sys_bind`/`sys_recvfrom` trust a caller length larger than `sockaddr_storage`; `tr_udp::sys_sendto` takes a raw `to`) | Safe code can cause UB. No current caller misuses these, but they are unsound public or crate APIs. | `sendto(&self, buf: &[u8], to: &tr_socket_address)`, or `(&sockaddr_storage, socklen_t)` clamped. `handle_message(&[u8], &sockaddr_storage, socklen_t)`. `add_pex(&[tr_pex])`. Mark `tr_dht__API` methods `unsafe fn`, or give them slice/struct signatures (counts struct for `nodes`/`get_nodes`). Delete the C-style timer path so `tr_utp` uses a closure. Make guard `new`/`reset` `unsafe fn`, or take `NonNull` from the FFI constructor in one place. Clamp `sslen`/`*fromlen` to `size_of::<sockaddr_storage>()` inside the wrappers. | `p6_u13_tests`-style unit tests: `sendto` with a v4 and a v6 `tr_socket_address` delivers a datagram; `sys_recvfrom` with an oversized `fromlen` writes at most the storage size. | n |
| DHT-UDP-B5 | low | `tr_dht.rs:1176` | `t + IdTtl` on an `id_timestamp` read from `dht.dat` overflows for a crafted or corrupt file: a panic in debug builds, a wrap in release. Upstream has signed-overflow UB (`tr-dht.cc:491`). | `t.checked_add(IdTtl).is_some_and(\|e\| e > self.id_timestamp_)`. An overflow counts as stale, which matches the release wrap. | `DhtTest` case: a `dht.dat` with `id_timestamp = i64::MAX` loads without panic and the id is regenerated. | y |
| DHT-UDP-B6 | low | `tr_dht.rs:1277` | The bootstrap-line split uses `is_ascii_whitespace`, which excludes `\x0B`. `istream >>` uses `isspace`, which includes it, so a line with a vertical tab parses differently from upstream. | Split on `c.is_ascii_whitespace() \|\| *c == 0x0B`. | `usesBootstrapFile` variant with `"host\x0B6881"`: one node with port 6881. | n |
| DHT-UDP-B7 | low | `tr_dht.rs:1268` | `read_until(..).unwrap_or(0)` turns an I/O error into EOF. The rest of the bootstrap file is dropped with no log. Upstream `getline` fails silently the same way. | On `Err`, log a warning with the filename and stop. | Unit test with a reader that errors after one line: one node is queued and a warning is logged. | y |
| DHT-UDP-B8 | low | `tr_udp.rs:630-645` | After a failed `sendto`, errno is read only after `display_name__2()` (allocates) and `strerror_sv`, and it is read twice. Allocation may clobber it, so the warning can show the wrong errno. | `let err = shim::errno();` right after the failing call (and after `set_errno(EAFNOSUPPORT)`), then use `err` throughout. | Unit test: `sendto` to an AF_UNIX sockaddr logs EAFNOSUPPORT. | y |
| DHT-UDP-B9 | low | `tr_udp.rs:444-446,523-525` | A null `event_new` and a failed `sys_event_add` are ignored. The socket stays bound but is never polled (DHT, uTP and the UDP tracker go dead) with no log. | Check both results. Log a warning and close the socket (`udp4_socket_ = TR_BAD_SOCKET`) so callers see "no socket". | Wrapper-level test already exists (`tr_udp.rs:708`). Extend it to assert the warning and socket reset through an injectable failure. | y |
| DHT-UDP-B10 | low | `timer_ev.rs:132-134`, `:169`, `:201-204` | The `event_new` result is never null-checked, so a later `event_add(NULL)` crashes inside libevent. The `event_del`/`event_add` results are dropped, and `is_running_ = true` is set even when `event_add` failed. | Treat a null `event_new` like allocation failure (`handle_alloc_error`/abort with a message). Set `is_running_` only when `event_add` returns 0, and log otherwise. | `timer_test`: inject a failing `event_add` (null base) and assert `is_running()` stays false. | y |
| DHT-UDP-B11 | low | `tr_utp.rs:169` | The `utp_getpeername` return value is ignored. On failure the zeroed storage gives the misleading "Unknown socket family" warning. | Check the return value: on error log "couldn't get peer name" and `utp_close`. | Covered by code review. An optional unit test with a mocked `utp_getpeername` failure. | y |
| DHT-UDP-B12 | low | `port_forwarding_upnp.rs:523-528`, `Drop` at `:178-185` | Closing the handle while it is `Discovering` drops the promise. The `UPNPDev` list that the detached discover thread later produces is never freed, so it leaks. | In the worker, if the receiver is gone (send fails, or a `closed` flag is set), call `freeUPNPDevlist` itself. | Test: `tr_upnpInit`, start discovery with a stub discover fn, close immediately, and assert the stub devlist's free hook ran. | y |
| DHT-UDP-B13 | low | `port_forwarding_upnp.rs:455-463` | The `UPNP_DeletePortMapping` result is discarded, so unmap failures are silent. | Log at warn level with `strupnperror` on non-success. | Code review, or a stubbed miniupnpc failure that checks the log. | y |
| DHT-UDP-B14 | low (test) | `tests/dht_test.rs:1305-1310` | `let _ = write_all(..)` ignores a failed write of `dht.bootstrap`. The test then fails later with a misleading assertion. | `std::fs::write(path, bytes).unwrap()`. | n/a. This is the test itself, and it is not weakened. | y |

## Unsafe removal

- **Mediator derefs and transmutes (B3)**: `tr_dht.rs` 472, 484-524, 550, 558, 585, 604, 689, 830, 858, 871, 886, 934, 984, 994, 1033; `tr_lpd.rs:604,699,704`; `port_forwarding.rs:145,462,470,493,495,499`. About 30 removable. Enabling refactor: the object owns `Box<dyn Mediator>`. Depends on the session area: the mediator structs in `session.rs` wrap `*mut tr_session`, which stays as their own single unsafe.
- **Self-pointer construction (B2/R1)**: `tr_dht.rs:463-505` (5), `tr_lpd.rs:600-628` (4), `port_forwarding.rs:199,267,293,296,375,437` (6), `timer_ev.rs:139`. These collapse to one `unsafe` per callback trampoline. About 10 removable.
- **Compact node serialisation**: `tr_dht.rs:1048-1122` (18 blocks) and `:1197-1244` (`raw.add`). Iterate `&sins4[..num4 as usize]` and write with `extend_from_slice(&addr.to_ne_bytes())`; read with `tr_variantDictFindRaw` returning `Option<&[u8]>` plus `chunks_exact`. About 20 removable. Depends on A-variant for a slice-returning `FindRaw`.
- **`mem::zeroed` on C structs**: `tr_dht.rs:574,593,1023,1026`, `tr_udp.rs:232`, `tr_utp.rs:150`, `timer_ev.rs:194` (a `timeval` struct literal). Give one shared `CPlain::zeroed()` (already in `tr_lpd.rs:250-262`) a home in `net.rs` and use it everywhere. Each remaining unsafe sits in one audited impl. About 6 removable.
- **getaddrinfo walk**: `tr_dht.rs:1402,1411,1417`. Use an RAII `AddrInfo` iterator whose `Drop` calls `freeaddrinfo`, or `std::net::ToSocketAddrs` (same resolver, no unsafe). About 3 removable.
- **`*mut tr_session` in the UDP and uTP callbacks**: `tr_udp.rs:269,290,295,305,315,357,444,523`, `tr_utp.rs:323`. Reduce to one checked `&mut tr_session` per callback entry. This is only sound once session field borrows across re-entrant calls are resolved. Depends on the session area (D-106(a), D-115(a2)). About 6 removable.
- **`sendto`, `from_sockaddr` and slices (B4)**: `tr_udp.rs:113,585,590,622`, `tr_utp.rs:176`. `tr_socket_address::from_sockaddr` takes `&sockaddr_storage`, which is a net-web (A10) dependency. About 5 removable.
- **natpmp**: `port_forwarding_natpmp.rs:245,261`. `log_val` takes `&'static str`. Decode `natpmpresp_t` once after a successful read (`:345,350,411,494,497,500`, 6 down to 1). About 7 removable.
- **upnp**: `port_forwarding_upnp.rs:432,621,629,636,716,718,781,783`. Use one `cstr(&ptr) -> &[u8]` helper (8 down to 1). Own the handle as `Option<Box<tr_upnp>>` in `port_forwarding.rs:152,491` and `tr_upnpClose` (`:527`). About 9 removable, counting port_forwarding.
- **getNatStateStr**: `port_forwarding.rs:513,515`. Return `&'static str`. 2 removable.
- **utils_ev**: `utils_ev.rs:62,75,107,120,152,165`. One generic `EvOwned<T, D: Deleter>` with the deleter taking `NonNull<T>`. 6 removable (R4).
- **Tests**: `tests/timer_test.rs:181..641,368,424` (12) with `Rc<Cell<_>>` counters; `tests/lpd_test.rs:128,143,226..408` (11) with the owned mediator (B3) and an owned info-hash (next bullet); `tests/dht_test.rs:248,260,332-359` (6) with a counts struct for `nodes()` and `to_compact(&mut Vec<u8>)`. About 29.
- **TorrentInfo.info_hash_str**: `tr_lpd.rs:71,249`, `tests/lpd_test.rs:143,339,419`. `*const [u8]` becomes an owned `[u8; 40]` (the hex string is always 40 bytes, and the struct stays `Copy`). This removes `torrent_info_hash_str`'s unsafe and the test derefs.
- FFI-required and staying: the libdht hook exports (`tr_dht.rs:340-400`), `tr_dht__API` bodies, libevent, libutp, libnatpmp and miniupnpc calls, and the `extern "C"` trampolines.

## Rewrite candidates

- **R1: owner/self-pointer/mediator pattern (`tr_dht.rs`, `tr_lpd.rs`, `port_forwarding.rs`, `timer_ev.rs`)**. It fixes B1, B2 and B3 together. Patching each site separately keeps three slightly different unsafe idioms (Box round trip, `&mut self` capture, transmuted mediator).
  - Target: `struct Handle { inner: NonNull<Inner> }` built from `Box::into_raw`, with `Drop` running `Box::from_raw`.
  - Closures and libevent userdata copy the same `NonNull` (same root tag).
  - Every method body is `unsafe { (*self.inner.as_ptr()).field ... }` or a short-lived `&mut` that never spans a callback.
  - `Inner` owns `Box<dyn Mediator>`.
  - Risk: low to medium. The edits are mechanical, but the ordering of callbacks must not change.
  - Behaviour kept by: `DhtTest_*` (12), `LpdTest_*`, `timer_test`, the swarm/LPD/DHT G3 scripts (`ci-logs/swarm-*`), and Miri once B2's harness work lands.
- **R2: EvTimer dispatch (`timer_ev.rs`, ~150 code lines)**.
  - Target: `onTimer` works through the raw pointer only (B1 fix).
  - `create` returns `Box<dyn Timer>`, not `Option` (same in `timer.rs:150-158`).
  - Allocate once (R1).
  - Delete the C-style overload (`timer.rs:86,113-117,156-160`) and switch `tr_utp.rs:375` to `create__2(Box::new(move \|\| ...))`.
  - Risk: low. Behaviour kept by: `timer_test` (11 cases) and the uTP swarm runs.
- **R3: `tr_natpmp::pulse` (`port_forwarding_natpmp.rs:303-554`, ~30 branches)**. It is a cascade of re-checked `state_ ==` conditions with a sentinel `NATPMP_TRYAGAIN`.
  - Target: `#[repr(u8)] enum State` and `match self.state_ { Discover => self.send(..), RecvPub => self.recv(..), .. }`.
  - One `send(f) -> State` and one `recv() -> Result<Reply, Retry>` helper decode the union once.
  - Keep the log strings byte-identical and fix UB-port_forwarding_natpmp-001 as A16 specifies.
  - Risk: medium (no unit tests upstream). Behaviour kept by: new unit tests with a mocked libnatpmp seam (`readnatpmpresponseorretry`/`send*`), driving every state transition and comparing the log lines and `PulseResult` to the current code before the switch.
- **R4: `tr_upnpPulse` and handle (`port_forwarding_upnp.rs:514-800`, ~24 branches)**.
  - Target: a real `enum UpnpState` with exhaustive matches, and `tr_upnp` owned as `Box`.
  - Per-state methods (`discover`, `map`, `unmap`, `check`).
  - A `Proto::{Tcp,Udp}` loop replaces the copy-pasted pairs.
  - One error-log helper for the triplicated "failed: strerror (errno)" (after UB-port_forwarding_upnp-002, the miniupnpc code).
  - Risk: medium. Behaviour kept by: a stubbed miniupnpc seam test before and after, plus the docker port-forwarding smoke.
- **R5: `utils_ev.rs` (242 lines)**. Three copy-pasted guards and three functor deleters.
  - Target: `pub struct EvOwned<T: EvFree>(NonNull<T>)`, where `trait EvFree { unsafe fn free(p: NonNull<T>) }` has 3 impls. Use `Option<EvOwned<T>>` where null was allowed.
  - Drop the unused `release()` (no callers anywhere) and merge the `evhelpers`/`evhelpers__2` split.
  - Risk: low. Behaviour kept by: compile-time checks plus rpc_server, session_thread, announcer_udp_test and timer_test.

## Rustification

- `tr_dht.rs:428-449`, `port_forwarding_natpmp.rs:113-131`, `port_forwarding_upnp.rs:114-139,262`: `u8` newtypes with associated consts become `#[repr(u8)] enum` with derived `Ord`/`Eq`. The upnp match becomes exhaustive.
- `tr_dht.rs:124,128,132` (out-params of `nodes`, `get_nodes`, `periodic`): return a counts struct and a `Duration`. `:664` `setme_node_count` is always `None` (`:744`), so drop it.
- `tr_dht.rs:653` and the test mocks at `tests/dht_test.rs:543-578`: the `TR_BAD_SOCKET` sentinel becomes `Option<tr_socket_t>`. The session API is in the session area.
- `tr_dht.rs:1256-1325`: use `BufRead::split(b'\n')`, a `parse_port(&[u8]) -> Option<u16>` helper (also needed for UB-tr_dht-002), and return `Nodes` instead of the `&mut Nodes` out-param (`:1258`, `:1351`, `:504-506`).
- `tr_dht.rs:798-799`: `let Some(sa) = self.bootstrap_queue_.pop_front()` with no clone. `:1405`: `if let Some(a) = addrport`.
- `tr_udp.rs:286-301`: use `match buf[..n] { [b'd', ..] => .., [0,0,0,a, ..] if n >= 8 && a <= 3 => .. }`. `:290-305,610-635`: `if let Some(..)` instead of `is_some` plus `unwrap`.
- `tr_udp.rs:169,177`: `getsockopt` returns `io::Result<i32>`.
- `tr_lpd.rs:440,489,518,550,567`: `sv_find` returns `Option<usize>`. `:447-498`: replace the `tr_num_parse` out-param pairs with `if let`.
- `tr_lpd.rs:1235-1243`: `sort_unstable_by_key(|t| (t.activity, t.announce_after))`, since both fields are `Ord`. Upstream's comparator is a strict weak order on the same key.
- `tr_lpd.rs:1250-1298`: `for ip_protocol in [TR_AF_INET, TR_AF_INET6]` with `continue` instead of `while` plus `'cont`. `:1373`: compare `res as usize` after `res >= 0`.
- `tr_lpd.rs:1258,1261,1337`, `:339`: `&Vec<&[u8]>` becomes `&[&[u8]]`.
- `tr_utp.rs:225,356,359` (DEV tr_utp.004/006): one typed constant set for the callback ids. `:141-142,278-303`: express intervals as `Duration` and compute the interval once.
- `port_forwarding.rs:394-430`: `getNatStateStr -> &'static str`. `natpmp.rs:230` `log_val(&'static str, i32)`.
- `create` returns `Option` but is always `Some`: `tr_dht.rs:1512`, `tr_lpd.rs:1458`, `port_forwarding.rs:579`, `timer.rs:150-158`, `timer_ev.rs:61,411`. Return a `Box` directly and drop the `.unwrap()`s on timers (`tr_lpd.rs:635,639`, `tr_dht.rs:502,507`).
- `#[repr(C)]` on Rust-only structs: `tr_dht.rs:190,1480`, `tr_lpd.rs:395,1441`, `timer_ev.rs:55,375`, `port_forwarding_upnp.rs:209`, test mocks. Remove them.
- `tr_dht.rs:947-954`: rename `IsBadPex` to `is_bad_pex` and use expression bodies. Trailing `return x;` throughout the area.

## Simplification (DRY/YAGNI/KISS, complexity)

- **Cross-file duplication**. `tr_udp.rs:55-117` and `tr_lpd.rs:196-262` each define `sys_socket`, `sys_bind`, `sys_recvfrom`, `sys_sendto`, `sys_make_socket_nonblocking`, `sys_event_add`, `strerror_sv` and `address_of_storage` (P6 U13 wrappers). Move one set (with the B4 clamps, and the `CPlain` trait) into `net.rs` or a `sys_net` module, and use it from both files and from `tr_utp`/`tr_dht` (`tr_dht.rs:400` `libc::sendto`).
- **The same constructor pattern three times** (mediator transmute, `Box::into_raw` and timer closures) in `tr_dht.rs:463`, `tr_lpd.rs:600` and `port_forwarding.rs:141-297`. R1 gives one helper.
- **IPv4/IPv6 twins**:
  - `tr_udp.rs:376-451` / `453-530`: an `open_udp_socket(family)` helper removes about 70 lines.
  - `tr_lpd.rs:709-753` (init arms) and `:997-1027` (join setsockopts).
  - `tr_dht.rs:568-608` (ping), `:1048-1122` (compact save), `:1202-1244` (compact load): one generic helper over the address family each.
  - `tr_lpd.rs:965-1032`: the `if constexpr` glue (two traits and four impls, DEV tr_lpd.017) can become a plain `if ip_protocol == TR_AF_INET6` branch. KISS beats keeping the C++ shape.
- **Forwarding layers**: the trait impls in `tr_dht.rs:1496-1503`, `port_forwarding.rs:560-573` and `timer_ev.rs:385-405` (and the test mocks) only forward to same-named inherent methods. Move the bodies into the trait impls. One-const `impl` blocks: `tr_lpd.rs:1387-1439`, `tr_dht.rs:437-445`. The `is_ready`/`is_ready__2`/`is_ready__3` overload names (`tr_dht.rs:731-752`) and the `start__2`/`create__2`/`create__3`/`set_callback__2` suffixes (`timer.rs`) should be named by purpose.
- **YAGNI**:
  - `utils_ev.rs:55,100,145`: `release()` has no caller anywhere.
  - `port_forwarding_upnp.rs:470,474,476`: unused `UPNP_IGD_*` constants. `:274,494`: `msec` is always 2000.
  - `tr_lpd.rs:1436-1438`: `AnnounceScope` is an alias of `TtlSameSubnet`.
  - `tr_lpd.rs:1423`: `MaxIncomingPerUpkeep` hand-copies `DosInterval`. Derive it from the constant.
  - `tr_dht.rs:1015-1019`/`1163-1165`: duplicated `CompactLen` consts, hoist them.
  - `tr_dht.rs:1461-1474`: replace the hand-written `new()` with `#[derive(Default)]`.
  - `utils_ev.rs:33,191`: merge the two modules.
- **natpmp**: the three reply-read blocks (`:331-361,399-439,478-512`), the three send blocks (`:316-321,386-390,465-469`) and the four `PulseResult` literals (`:521-552`). R3 folds them.
- **upnp**: the triplicated error log (`:301-306,429-435,644-649`), the TCP/UDP pairs (`:673-675,704-707,761-764`) and the redundant `discover_future = None` after `take()` (`:583`). R4 folds them.
- **Complexity hot spots** (approximate branch count): `tr_natpmp::pulse` ~30 (R3), `tr_upnpPulse` ~24 (R4), `tr_udp_core::new` ~24 (twin helper), `tr_udp::event_callback` ~14, `get_nodes_from_bootstrap_file` ~14 (`parse_port` helper), `tr_lpd::parseAnnounceMsg` ~12 (an `Option` find helper), `onCanRead` ~11, `announceUpkeep` ~10, `init_state` ~10.
- **Tests**: repeated fixture setup (`tests/dht_test.rs`, about 12 copies of mediator plus create; `tests/lpd_test.rs:223-356`, 4 copies; `tests/timer_test.rs`, 11 prologues and 10 counter-callback setups). Use helpers without changing any assertion. Unused `state_file` (`tests/dht_test.rs:1193,1229,1260`) and `id_timestamp_` mock field (`:541`).

## TEST-ONLY candidates

For the final dead-code unit only. Evidence is `grep -rnw` over `crates/` with translation comments (`//|`) excluded.

- **`Timer::interval`** (trait method, `timer.rs:99`), the forwarder in `timer_ev.rs:394` and the inherent `EvTimer::interval` (`timer_ev.rs:220`). Production code never calls `.interval()`: `EvTimer` reads `self.interval_` directly. The only callers are `tests/timer_test.rs:268,318,436,438` and `tests/dht_test.rs:682-684,724` (mock forwarding). Tests that exercise only it: the `interval()` assertions in `TimerTest` single-shot/repeating (the remaining assertions stay), plus the DISABLED restart tests' `test(interval())` closure.
- **`Timer::is_repeating`** (trait method, `timer.rs:100`) and its forwarder `timer_ev.rs:400`. The production uses at `timer_ev.rs:231,295` resolve to the inherent `EvTimer::is_repeating` (`:251`), which stays. Trait-level callers are only `tests/timer_test.rs:266,316` and the mock `tests/dht_test.rs:692-694,727`.
- **Not TEST-ONLY** (haiku claim corrected): `Timer::set_callback__2` and `TimerMaker::create__3` (`timer.rs:113,156`) are used by production code at `tr_utp.rs:375`. R2 replaces that use with `create__2`, after which they become dead code, not test-only.

## Rejected haiku claims

- tr_dht.part1 `:363`: `dht_hash` has a single libdht caller (`dht.c:1593`, `TOKEN_SIZE` constant), so a negative `hash_size` cannot happen.
- tr_dht.part1 `:367,370,373`: `shim::slice_from_raw_parts` returns `&[]` when `len == 0` (`shim/slice.rs:20-25`), so a null pointer with zero length is not UB. Libdht passes non-null pointers anyway.
- tr_dht.part1 `:464,472`: real, but reclassified and merged into DHT-UDP-B3. It is not a separate finding.
- tr_dht.part1 `:124..233`: real, merged into DHT-UDP-B4.
- tr_dht.part1 `:389`: `size as i32` for `dht_random_bytes`. Libdht only asks for `sizeof(secret)` (`dht.c:1560`). Not a bug, as the auditor itself notes.
- tr_dht.part1 `:689`: `dht_nodes` always returns `good + dubious` and has no failure path (`dht.c:1614-1645`), so there is no error to ignore.
- tr_dht.part2 `:861-873`: `times` points into a `BTreeMap` node on the heap, outside the `tr_dht_impl` range that `announce_torrent`'s `&mut self` retags. `announce_torrent` never touches `announce_times_`, and `dht_search` does not call back synchronously, so there is no conflicting access. Kept as a rustify item: re-look the entry up by key.
- tr_dht.part2 `:928`: UB-tr_dht-001. A16 already shows the premise is wrong (`tr_udp.rs:256-268` NUL-terminates).
- tr_dht.part2 `:975`: libdht invokes the callback only with `sr->id` (a 20-byte array member), never null.
- tr_dht.part2 `:1052,1090`: `dht_get_nodes` writes at most `*num` entries (it loops on `i < *num`), and the caller passes `MaxNodes`.
- tr_udp `:238`: `from_sa` derives a fresh raw pointer for each call and does not hold it past the call. DEV tr_udp.201 already addressed this.
- tr_udp `:581,590` and `:622`: merged into DHT-UDP-B4.
- tr_utp `:206`: `udp_core_` is `Some` for the whole time `utp_context` is live. It is set in `setSettings` before `tr_utp_init` (`session.rs:5160-5168`), replaced without a `None` window (`:5415`), and cleared only after `tr_utp_close` (`:6556-6557`).
- tr_utp `:314-320`: merged into DHT-UDP-B4.
- tr_utp `:225,356,359`: the `u32`/`i32` casts are documented compile deviations (DEV tr_utp.004/006). The values are small non-negative constants, so the casts are lossless.
- tr_lpd.part1 `:210,215`: merged into DHT-UDP-B4 (clamp hardening). The callers pass `size_of::<sockaddr_storage>()`.
- tr_lpd.part1 `:249`: the slice is used only inside `announceUpkeep`, while the mediator's torrents are alive. Reclassified as an unsafe-removal item (owned `[u8; 40]`).
- tr_lpd.part1 `:635,639`: `create__2` always returns `Some`. Rustify (return `Box`).
- tr_lpd.part1 `:284`: upstream `tr_address_type` is `enum : uint8_t` (`net.h:148`), so `u8` is exact.
- tr_lpd.part2 `:1265`: `size_per_hash` is at least the length of `"Infohash: <40 hex>\r\n"`, and `torrents` is non-empty (`:1185`), so the divisor is never zero.
- tr_lpd.part2 `:1018`: the target is Linux only (PLAN.md:22). glibc defines `IPV6_JOIN_GROUP` as `IPV6_ADD_MEMBERSHIP`, and the libc crate exposes only `ADD_MEMBERSHIP` on Linux (DEV tr_lpd.011).
- port_forwarding `:291,296`: real, merged into DHT-UDP-B2.
- port_forwarding `:329,332`: `MAPPED` can only arise after `natPulse`, which creates `natpmp_` first (`:440-442`). `stopForwarding` clears `natpmp_` and both states together (`:263-268`).
- natpmp `:421-431`: UB-port_forwarding_natpmp-001. A16 owns it, so it is not duplicated here.
- upnp `:588,641-643,183`: no double free. `FreeUPNPUrls` nulls every field after freeing it (`miniupnpc.c:472-486`).
- upnp `:766-767,680-681,697`: with a partial TCP/UDP mapping, the next pulse does not retry. Only the periodic `do_port_check` (set from `restartTimer` when mapped) clears `isMapped` and retries the missing protocol. That is the intended self-healing, not a loop.
- upnp `:305-306`: UB-port_forwarding_upnp-002. A16 owns it.
- timer `:115`: the only caller passes `Some(timer_callback)` (`tr_utp.rs:375`). The path is deleted by R2.
- timer DRY `:86,113,156` "no caller outside this file": wrong, since `tr_utp.rs:375` uses `create__3`.
- timer_ev `:198`: a negative single-shot interval makes libevent schedule the event in the past, so it fires on the next loop iteration. No caller passes a negative value (the `port_forwarding.rs:330` subtraction is guarded by `> now`), and "fire now" is acceptable semantics.
- timer_ev `:348`: every production timer is built through `create__2`/`create__3` or gets `set_callback` before `start`. A `None` callback would abort, like upstream's `bad_function_call` inside a C callback.
- timer_ev `:312`: real, merged into DHT-UDP-B2.
- dht_test `:417`: the mock receives ports that `tr_dht` itself produced from a `u16`. `:395-399`: a panic in a test is the desired failure. `:931`: `event_base_new` fails only on OOM. `:1066…`: ignoring `waitFor` matches upstream, and the following assertion reports the failure. `:1005`: merged into DHT-UDP-B3.
- lpd_test `:127-128`: a fixture raw-session item. Reclassified as unsafe removal (B3/R1), not a bug.
- lpd_test `:204`: `tr_sha1::digest` takes a tuple of byte-likes (variadic emulation, see `tr_dht.rs:375`), so the 1-tuple is correct.
- timer_test `:181…`: the locals declared after `timer` are dropped first, but no event loop iteration runs between their drop and the timer's drop (which runs `event_del`), so the callback cannot fire.

## Coverage

Finding files read, all under `docs/audit/files/crates/libtransmission/src/`:
- `tr_dht.rs.part1.md`, `tr_dht.rs.part2.md`
- `tr_udp.rs.md`
- `tr_lpd.rs.part1.md`, `tr_lpd.rs.part2.md`
- `tr_utp.rs.md`
- `port_forwarding.rs.md`, `port_forwarding_natpmp.rs.md`, `port_forwarding_upnp.rs.md`
- `timer.rs.md`, `timer_ev.rs.md`, `utils_ev.rs.md`
- `tests/dht_test.rs.md`, `tests/lpd_test.rs.md`, `tests/timer_test.rs.md`

Ledgers swept: `UPSTREAM_BUGS.md` (UB-tr_dht-001/002, UB-port_forwarding_upnp-001/002, UB-port_forwarding_natpmp-001), `DEVIATIONS.md` (utils_ev, tr_dht, tr_lpd, tr_utp, port_forwarding*, all by grep), `DECISIONS.md` (platform scope, D-106(a), D-115(a2) via the code comments), and `docs/audit/review/ledger-bugs.md` (A16, cited). Miri evidence: `ci-logs/miri-p4.log`.
