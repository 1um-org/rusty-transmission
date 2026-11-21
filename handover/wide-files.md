# Wide-unit file lists (open units only)

Grep-derived on `port` by A21 (2026-11-18), before BUG-15b, BUG-31, BUG-41 and BUG-44 landed: re-check every list with grep and `cargo check` on current `port` before publishing it in `target/sched/inflight-<track>.txt` (RULEBOOK-OPS "Wide units and file lists"). Paths repo-relative. Other wide units (W in `handover/schedule-3.md` §2) get their list written the same way before they start.

## BUG-50b (rest: SHIM-B10, SHIM-B9 kind)

API change: B10: bformat!/bwrite!/bprint!/beprint! wrap every explicit argument (positional and name = expr; no inline-capture call sites found) in an adapter that bescape()s its Display output, B and types whose Display already escapes pass through. B9: `fmt_runtime(fmt, &[(&str, &dyn FmtArg)])`, `trait FmtArg: Display { fn is_num(&self) -> bool }` for ints/floats/B/str; every `as &dyn Display` cast at a call site goes (tr_dht.rs, tr_lpd.rs compile unchanged).

Files (35):
- crates/libtransmission/src/shim/strings.rs — def: bformat!/bwrite!/bprint!/beprint! wrap each explicit arg in an escaping adapter (B passes through) -> injective (SHIM-B10)
- crates/libtransmission/src/shim/fmt.rs — def: fmt_runtime(fmt, &[(&str, &dyn FmtArg)]), trait FmtArg: Display + kind (Num/Str), align by kind (SHIM-B9)
- crates/libtransmission/src/shim/mod.rs — re-export FmtArg
- crates/libtransmission/src/interned_string.rs — Display already escapes via B: implement the pass-through marker
- crates/libtransmission/src/tests/test_fixtures.rs — tr_error Display already escapes via B: pass-through marker
- crates/daemon/src/daemon.rs — B9: 17 fmt_runtime calls, 17 dyn Display casts
- crates/libtransmission/src/announcer.rs — B9: 4 fmt_runtime calls, 4 dyn Display casts
- crates/libtransmission/src/announcer_http.rs — B9: 2 fmt_runtime calls, 2 dyn Display casts
- crates/libtransmission/src/announcer_udp.rs — B9: 2 fmt_runtime calls, 2 dyn Display casts
- crates/libtransmission/src/blocklist.rs — B9: 9 fmt_runtime calls, 23 dyn Display casts
- crates/libtransmission/src/crypto_utils_openssl.rs — B9: 1 fmt_runtime calls, 3 dyn Display casts
- crates/libtransmission/src/inout.rs — B9: 2 fmt_runtime calls, 2 dyn Display casts
- crates/libtransmission/src/ip_cache.rs — B9: 3 fmt_runtime calls, 3 dyn Display casts
- crates/libtransmission/src/makemeta.rs — B9: 1 fmt_runtime calls, 3 dyn Display casts
- crates/libtransmission/src/net.rs — B9: 4 fmt_runtime calls, 4 dyn Display casts
- crates/libtransmission/src/open_files.rs — B9: 4 fmt_runtime calls, 4 dyn Display casts
- crates/libtransmission/src/peer_io.rs — B9: 1 fmt_runtime calls, 1 dyn Display casts
- crates/libtransmission/src/port_forwarding.rs — B9: 2 fmt_runtime calls, 2 dyn Display casts
- crates/libtransmission/src/port_forwarding_natpmp.rs — B9: 3 fmt_runtime calls, 3 dyn Display casts
- crates/libtransmission/src/port_forwarding_upnp.rs — B9: 6 fmt_runtime calls, 11 dyn Display casts
- crates/libtransmission/src/rpc_server.rs — B9: 15 fmt_runtime calls, 15 dyn Display casts
- crates/libtransmission/src/rpcimpl.rs — B9: 1 fmt_runtime calls, 2 dyn Display casts
- crates/libtransmission/src/session.rs — B9: 3 fmt_runtime calls, 3 dyn Display casts
- crates/libtransmission/src/session_id.rs — B9: 2 fmt_runtime calls, 6 dyn Display casts
- crates/libtransmission/src/torrent.rs — B9: 9 fmt_runtime calls, 11 dyn Display casts
- crates/libtransmission/src/torrent_magnet.rs — B9: 1 fmt_runtime calls, 1 dyn Display casts
- crates/libtransmission/src/torrent_metainfo.rs — B9: 1 fmt_runtime calls, 1 dyn Display casts
- crates/libtransmission/src/tr_udp.rs — B9: 5 fmt_runtime calls, 5 dyn Display casts
- crates/libtransmission/src/utils.rs — B9: 5 fmt_runtime calls, 5 dyn Display casts
- crates/libtransmission/src/variant.rs — B9: 1 fmt_runtime calls, 3 dyn Display casts
- crates/libtransmission/src/variant_json.rs — B9: 1 fmt_runtime calls, 1 dyn Display casts
- crates/libtransmission/src/watchdir.rs — B9: 3 fmt_runtime calls, 7 dyn Display casts
- crates/libtransmission/src/watchdir_inotify.rs — B9: 7 fmt_runtime calls, 17 dyn Display casts
- crates/libtransmission/src/web.rs — B9: 4 fmt_runtime calls, 4 dyn Display casts
- crates/utils/src/create.rs — B9: 2 fmt_runtime calls, 4 dyn Display casts

Hot: session.rs torrent.rs rpcimpl.rs rpc_server.rs tests/test_fixtures.rs

## RW-01

API change: `tr_strbuf<const N: usize> { buf: Vec<u8> }` (Char generic gone; tr_pathbuf/tr_urlbuf aliases kept), Deref<[u8]>/AsRef/From/Extend/fmt::Write, `c_str() -> &CStr`, one `append<A: AsRef<[u8]>>` + `append_all!` replacing new__2(tuple)/assign/append__2..4/operator_*; move = mem::replace; keep grow_to, popdir, sv. Counts below: new__2(tuple) calls, removed-API calls, .c_str() calls (any receiver).

Files (52):
- crates/libtransmission/src/tr_strbuf.rs — def: tr_strbuf<const N> {buf: Vec<u8>}, Deref/AsRef/From/Extend/fmt::Write, c_str() -> &CStr, append<A: AsRef<[u8]>> + append_all!, move = mem::replace; drops __2/__3/__4, operator_*, tuple Args, raw data()
- crates/libtransmission/src/shim/iter.rs — BackInserter/OutputIt impl names tr_strbuf<u8, N>
- crates/daemon/src/daemon.rs — new__2 x2, removed-API x3, c_str x0
- crates/libtransmission/src/announcer_http.rs — new__2 x0, removed-API x5, c_str x0
- crates/libtransmission/src/announcer_udp.rs — new__2 x1, removed-API x0, c_str x1
- crates/libtransmission/src/blocklist.rs — new__2 x5, removed-API x0, c_str x0
- crates/libtransmission/src/config_dir_lock.rs — new__2 x1, removed-API x1, c_str x0
- crates/libtransmission/src/crypto_utils.rs — new__2 x0, removed-API x7, c_str x0
- crates/libtransmission/src/file_posix.rs — new__2 x3, removed-API x7, c_str x0
- crates/libtransmission/src/inout.rs — new__2 x1, removed-API x0, c_str x0
- crates/libtransmission/src/lock_file.rs — new__2 x1, removed-API x1, c_str x0
- crates/libtransmission/src/magnet_metainfo.rs — new__2 x1, removed-API x3, c_str x0
- crates/libtransmission/src/makemeta.rs — new__2 x4, removed-API x0, c_str x0
- crates/libtransmission/src/net.rs — new__2 x0, removed-API x2, c_str x0
- crates/libtransmission/src/open_files.rs — new__2 x2, removed-API x2, c_str x0
- crates/libtransmission/src/platform.rs — new__2 x2, removed-API x0, c_str x0
- crates/libtransmission/src/rpc_server.rs — new__2 x2, removed-API x0, c_str x3
- crates/libtransmission/src/rpcimpl.rs — new__2 x2, removed-API x5, c_str x0
- crates/libtransmission/src/session.rs — new__2 x5, removed-API x0, c_str x0
- crates/libtransmission/src/session_id.rs — new__2 x0, removed-API x3, c_str x0
- crates/libtransmission/src/stats.rs — new__2 x3, removed-API x0, c_str x0
- crates/libtransmission/src/torrent.rs — new__2 x11, removed-API x10, c_str x6
- crates/libtransmission/src/torrent_files.rs — new__2 x11, removed-API x2, c_str x0
- crates/libtransmission/src/torrent_metainfo.rs — new__2 x1, removed-API x11, c_str x0
- crates/libtransmission/src/torrent_queue.rs — new__2 x1, removed-API x0, c_str x0
- crates/libtransmission/src/tr_dht.rs — new__2 x2, removed-API x0, c_str x0
- crates/libtransmission/src/utils.rs — new__2 x6, removed-API x5, c_str x0
- crates/libtransmission/src/watchdir.rs — new__2 x1, removed-API x0, c_str x0
- crates/libtransmission/src/watchdir_inotify.rs — new__2 x1, removed-API x1, c_str x0
- crates/utils/src/show.rs — new__2 x1, removed-API x1, c_str x0
- crates/libtransmission/src/tests/announce_list_test.rs — new__2 x1, removed-API x0, c_str x2
- crates/libtransmission/src/tests/blocklist_test.rs — new__2 x3, removed-API x0, c_str x0
- crates/libtransmission/src/tests/copy_test.rs — new__2 x2, removed-API x0, c_str x1
- crates/libtransmission/src/tests/dht_test.rs — new__2 x2, removed-API x0, c_str x0
- crates/libtransmission/src/tests/file_test.rs — new__2 x30, removed-API x47, c_str x3
- crates/libtransmission/src/tests/makemeta_test.rs — new__2 x1, removed-API x0, c_str x0
- crates/libtransmission/src/tests/move_test.rs — new__2 x3, removed-API x2, c_str x1
- crates/libtransmission/src/tests/open_files_test.rs — new__2 x10, removed-API x1, c_str x0
- crates/libtransmission/src/tests/platform_test.rs — new__2 x3, removed-API x0, c_str x0
- crates/libtransmission/src/tests/remove_test.rs — new__2 x12, removed-API x9, c_str x0
- crates/libtransmission/src/tests/rename_test.rs — new__2 x4, removed-API x5, c_str x0
- crates/libtransmission/src/tests/resume_test.rs — new__2 x1, removed-API x0, c_str x0
- crates/libtransmission/src/tests/session_test.rs — new__2 x2, removed-API x0, c_str x6
- crates/libtransmission/src/tests/strbuf_test.rs — new__2 x17, removed-API x11, c_str x4
- crates/libtransmission/src/tests/test_fixtures.rs — new__2 x8, removed-API x5, c_str x0
- crates/libtransmission/src/tests/torrent_files_test.rs — new__2 x10, removed-API x1, c_str x0
- crates/libtransmission/src/tests/torrent_magnet_test.rs — new__2 x2, removed-API x0, c_str x0
- crates/libtransmission/src/tests/torrent_metainfo_test.rs — new__2 x9, removed-API x0, c_str x0
- crates/libtransmission/src/tests/torrent_queue_test.rs — new__2 x3, removed-API x0, c_str x0
- crates/libtransmission/src/tests/torrents_test.rs — new__2 x2, removed-API x0, c_str x0
- crates/libtransmission/src/tests/utils_test.rs — new__2 x0, removed-API x2, c_str x0
- crates/libtransmission/src/tests/watchdir_test.rs — new__2 x1, removed-API x0, c_str x0

Hot: session.rs torrent.rs rpcimpl.rs rpc_server.rs tests/test_fixtures.rs

## Overlap
- BUG-50b rest and RW-01 share 18 files: never at the same time. Each runs alone on its list; other tracks keep working outside it.
- Order (D-643): rest of BUG-50b (BUG category), then RW-01 (RW category, after the UNS units).

## RW-08

API change:
- **`tr_address` storage.**
  - Parts 2-3: the union `pub addr: tr_address__addr` stays. It is always written as 16 bytes and read once, through private `raw_bytes()`.
  - Part 4: it becomes private `bytes: [u8; 16]`; `tr_address__addr` is deleted and `#[repr(C)]` is dropped.
  - `pub r#type` is unchanged.
- **New constructors and accessors:**
  - `pub const fn from_v4_octets([u8;4])`, `pub const fn from_v6_octets([u8;16])`
  - `pub fn v4_octets() -> Option<[u8;4]>` (was private), `pub fn v6_octets() -> Option<[u8;16]>`
  - `pub(crate) fn from_bin_parts(u8, [u8;16])`
- **Removed or changed accessors:**
  - `v6_in6_addr` is deleted.
  - `v4_in_addr` stays, now safe.
  - `to_compact_ipv4/6` take `&[u8;4]` / `&[u8;16]` instead of `&in_addr` / `&in6_addr`.
  - `unsafe fn to_compact__3` is deleted.
- **Socket address conversions:**
  - New safe `tr_socket_address::from_storage(&sockaddr_storage)`.
  - `unsafe fn from_sockaddr(*const sockaddr)` keeps its signature (thin wrapper).
- **Unchanged signatures:** `to_sockaddr`, `from_string`, `display_name*` and every socket fn (`tr_netBindTCP`, `tr_netAccept`, `tr_net_open_peer_socket`, `tr_net_close_socket`, `tr_netSetDiffServ`, `tr_netSetCongestionControl`, `tr_make_listen_socket_ipv6only`, `to_interface_index`). Their bodies change:
  - std `Ipv4Addr`/`Ipv6Addr` instead of `evutil_parse_sockaddr_port`/`evutil_inet_ntop`
  - libc syscalls and getifaddrs moved into new `sys_net.rs` wrappers
- **No Cargo/vendor change.**

Re-checked on 11b3d7ab:
- grep of crates/ and tools/
- `cargo check --workspace --all-targets` on a throwaway prototype
  - shape removed: union field gone, `v4_in_addr`/`v6_in6_addr` removed, array-typed `to_compact_ipv4/6`, private `to_compact__3`
  - first run: 50 errors, all in the files below
  - second run (sites patched): passes, with daemon, utils and tools/difftest unchanged
  - prototype restored afterwards

Files (9):
- crates/libtransmission/src/net.rs — def:
  - `tr_address` storage
  - new ctors/accessors and `from_storage`
  - std-based `from_string`/`display_name` (glibc compat rules)
  - typed `to_sockaddr`/`from_sockaddr`
  - `to_compact__3` deleted
  - all syscalls (:1530-2110) and getifaddrs (:2380-2450) through sys_net
  - unsafe 58 -> ~3
- crates/libtransmission/src/sys_net.rs — def:
  - new `sys_socket_stream`, `sys_setsockopt_bytes`, `sys_connect`, `sys_listen`, `sys_accept`, `sys_close`, `storage_from_in`/`storage_from_in6`, `SockaddrRef`/`sockaddr_ref`, `IfAddr`/`sys_getifaddrs`, `sys_if_nametoindex`
  - `address_of_storage` (:64-67) forwards to `from_storage`
  - unsafe 10 -> ~24
- crates/libtransmission/src/blocklist.rs — 4 sites:
  - `encode_address` :361,:363 -> `v4_octets`/`v6_octets`
  - `decode_address` :372 -> `from_bin_parts`
  - `parseCidrLine` :680 -> `v4_octets`
  - `AddressRangeMirror` (:341-348) -> `const BIN_RECORD_LEN = 40`, used at :413, :1030, :1091
  - new `#[cfg(test)] mod rw08_tests`
- crates/libtransmission/src/tr_buffer.rs — 2 union reads (:628, :634) -> `v4_octets`/`v6_octets` (−2 unsafe)
- crates/libtransmission/src/tr_dht.rs — 2 sites:
  - :619 `v4_octets`
  - :637 transmute -> safe bindgen-union constructor from `v6_octets` (−1 unsafe)
  - `from_sockaddr` at :1434 unchanged
- crates/libtransmission/src/tr_lpd.rs — 1 site: :940 `unsafe { ...addr.addr4 }` -> `bind_address(TR_AF_INET).v4_in_addr().unwrap()` (−1 unsafe); `address_of_storage` calls unchanged
- crates/libtransmission/src/ip_cache.rs — 1 site: :420 `unsafe from_sockaddr(&src_ss ..)` -> `from_storage(&src_ss)` (−1 unsafe; not forced, same track C)
- crates/libtransmission/src/tests/net_test.rs — appended `rw08_*` golden tests (6); :74 `from_sockaddr` call unchanged
- crates/libtransmission/src/tests/announcer_udp_test.rs (call-site lines only) — B57-held, part 4 only:
  - 6 union reads (:1464, :1621, :1841, :1850, :2041, :2245) -> `v4_octets`/`v6_octets`
  - cannot stay unchanged once the union goes
  - parts 1-3 keep the union, so this file is untouched until B57 integrates
  - then part 4, or the D-683 call-site edit at assembly

Not edited (they keep a compatible API, checked by grep and by the cargo prototype):
- announcer_udp.rs (B57): :1605 and :2055 `address_of_storage`, :1961 `from_sockaddr`, `.r#type` reads
- tr_udp.rs, tr_utp.rs: `address_of_storage`
- tests/dht_test.rs:382, tools/difftest/src/lib_dht.rs:47: `from_sockaddr`
- rpc_server.rs:1675: own `evutil_parse_sockaddr_port` call
- tests/lpd_test.rs: `r#type` assignment
- shim/sys.rs: `IN6_IS_ADDR_*` left uncalled, for DC
- torrent.rs, resume.rs, torrent_files.rs, magnet_metainfo.rs, torrent_magnet.rs, tests/rpc_test.rs (A56): none use a changed API
- rpcimpl.rs, api_compat.rs, announcer.rs (B57): none use a changed API

Hot: net.rs (whole unit), sys_net.rs (shared with tr_udp/tr_lpd/tr_utp), tr_dht.rs (BUG-49 in C58 also edits it: sequential on track C)

## RW-17

API change:
- **102 C-API fns of session.rs become safe and take references** (all `tr_session*`/`tr_blocklist*` fns except the 17 kept below):
  - `session: *mut tr_session` -> `&mut tr_session`; `*const tr_session` -> `&tr_session`; `# Safety` docs, `TR_ASSERT!(!session.is_null())` and the body `unsafe` blocks go.
  - null-tolerant upstream getters take `Option<&tr_session>`: `tr_sessionGetPeerPort`, `tr_sessionGetRawSpeed_KBps`.
  - nullable `char const*` inputs -> `Option<&[u8]>` (None = upstream nullptr = ""): SetDownloadDir, SetIncompleteDir, SetScript, SetRPCWhitelist/Password/Username, `tr_blocklistSetURL`, `tr_blocklistSetContent`. `session_c_bytes_or_empty` (unsafe fn) is deleted.
  - `tr_sessionSaveSettings(&tr_session, config_dir: &[u8], &tr_variant)` (was `*const c_char`, unsafe fn).
  - `tr_sessionLock(&tr_session)` uses the safe `session_lock()`.
  - getters keep returning `*const c_char` (the session-owned NUL copies, D-111(b)); no rpc_server.rs change.
  - callers that already pass a reference compile unchanged (`&T` -> `*const T` coercion went the other way before); raw-pointer callers pass `&*p` / `&mut *p` inside the unsafe block they already have.
- **Kept raw `unsafe fn` (17), with homes:** they hop to the session thread through a `SessionPtr` or call a re-entrant raw receiver, so a `&mut tr_session` parameter would be live (protected) while the session thread or a mediator writes through the root pointer (D-115, SB).
  - `tr_sessionSet` -> RW-18 (setSettings__2).
  - `tr_sessionClose` (consumes the session; the owning handle with `tr_sessionInit`) -> RW-19.
  - `tr_sessionLoadTorrents`, `tr_sessionFetch`, `tr_sessionSetPeerPort`, `tr_sessionSetPeerPortRandom`, `tr_sessionSetPexEnabled`, `tr_sessionSetDHTEnabled`, `tr_sessionSetUTPEnabled`, `tr_sessionSetLPDEnabled`, `tr_sessionSetPortForwardingEnabled`, `tr_sessionSetDefaultTrackers` -> RW-19 (thread-crossing callbacks carry one SessionPtr).
  - alt-speed setters that reach `set_active` -> `AltSpeedMediator::is_active_changed` -> inline session-thread closure: `tr_sessionUseAltSpeed`, `tr_sessionUseAltSpeedTime`, `tr_sessionSetAltSpeedBegin/End/Day` -> RW-19 (notifications queued).
  - **As landed (A63 review fixes): 34 raw.** Phase 2 added `tr_sessionGetPeerPort`, `tr_sessionIsPexEnabled`, `tr_sessionLock` (BUG-15a lock inside). The review of d0598b7b added 14, all -> RW-19: `tr_sessionSetCacheLimit_MB` (cache trim -> tr_ioWrite -> `&mut *tor.session`; setSettings__2 keeps the raw call), `tr_sessionSetRPCEnabled`, `tr_sessionSetRPCPort` (run_in_session; rpc_test thread), `tr_blocklistSetContent`, `tr_sessionReloadBlocklists`, `tr_blocklistSetEnabled` (Blocklists::changed_ -> peer_mgr reads `*torrents_`), `tr_sessionSetRPCCallback`, `tr_sessionGetConfigDir`, `tr_sessionConfigDirIsContended` (daemon main thread), `tr_sessionSetIncompleteDirEnabled`, `tr_sessionIsIncompleteDirEnabled`, `tr_sessionGetPaused`, `tr_sessionIsUTPEnabled` (lock inside, BUG-15a), `tr_blocklistGetRuleCount` (lazy file load; blocklist_test thread). 85 made safe; per-fn table in docs/audit/batches/A63/RW-17-fixer-note.md.
- **Done in session.rs only (no other file):**
  - one `unsafe fn set_in_session_thread(session: *mut tr_session, f: impl FnOnce(&mut tr_session__Settings) + Send + 'static)` replaces the four toggle copies (PeerPort, DHT, UTP, LPD; same compare-then-setSettings__2 order on the session thread).
  - initImpl owned form (D-667 ruling 3): `tr_session__init_data` owns `config_dir: Vec<u8>`, `settings: tr_variant`, `done: mpsc::Sender<()>`; it moves into the session-thread closure; `tr_sessionInit` waits on the channel instead of `done_cv.wait_any` on the session mutex (no raw `*const [u8]`/`*const tr_variant` fields; `initImpl(&mut self, data: tr_session__init_data)`).
  - BUG-55a doctests (compile_fail / no_run at `tr_sessionSetPeerLimit`, `tr_sessionGetPeerLimit`, `tr_sessionGetAllTorrents`) rewritten for the reference form (a raw pointer still does not compile; the `no_run` shows `&mut *p`). Not covered by cargo check: run `cargo test --doc -p libtransmission session::`.
- **rpcimpl.rs:** the 12 `sess_get!` sites and 23 of 34 `sess_set!` sites become plain calls; `sess_get!` is deleted; `sess_set!` stays for the 11 sites of the kept raw fns. `tr_blocklistSetContent(session_mut(session), Some(filename.sv()))`.
- **No Cargo/vendor change. No `//|`/`//@` line touched** (only Rust lines between them).

Re-checked on 742688e5:
- grep of crates/ and tools/ for all 119 `tr_session*`/`tr_blocklist*` names (+ `tr_sessionInit`, `init_data`, `sess_set!`/`sess_get!`, `timer_maker`, `lock_raw`).
- `cargo check --workspace --all-targets` (container, heavyA3) on a throwaway prototype (`target/a63-scratch-RW17/proto.patch`, 2963 lines, applies with `git apply` on 742688e5):
  - first full-typed run: lib 41 errors, lib test 145 errors (112 distinct sites), all in the files below; daemon/utils/difftest not reached.
  - final run: rc 0, whole workspace incl. crates/daemon, crates/utils, tools/difftest, 0 warnings.
  - worktree restored (`git status --short` empty), build dir deleted.
- unsafe count (scripts/count-unsafe.sh) on the prototype: TOTAL 2385 -> 2175; session.rs 460 -> 254, rpcimpl.rs 35 -> 33, tests/session_test.rs 116 -> 114.

Files (11):
- crates/libtransmission/src/session.rs — def (C-API section :4440-8500, + 2 internal callers):
  - 102 fns safe, by reference (see API change); 17 kept raw
  - `session_c_bytes_or_empty` deleted; `tr_sessionGetPeerPort`/`GetRawSpeed_KBps` take Option
  - :5348 setSettings__2 -> `tr_sessionSetCacheLimit_MB(unsafe { &mut *this }, ..)` (1 moved); :6054 AltSpeed mediator `tr_sessionUsesAltSpeed(self)` (plain)
  - `set_in_session_thread`, initImpl channel form, doctests, orphan `// SAFETY:` lines removed
  - test module :8530 `tr_sessionSaveSettings(sess(session), dir.as_bytes(), ..)`
  - prototype: 208+/618-; unsafe 460 -> 254 (phase 2 adds the dedupe and initImpl: ~ -5 more)
- crates/libtransmission/src/rpcimpl.rs (call-site lines only) — B60 also edits it: 36+/53-
  - 12 `sess_get!` + 23 `sess_set!` call lines :3833-4824 -> plain calls; `sess_get!` macro (:598-613) deleted
  - :3024-3028 `tr_blocklistSetContent` call (adjacent to B60's :3037 hunk in onBlocklistFetched_owned: whoever integrates second rebases)
  - more than a forced call-site edit only in the macro deletion (dead code after the change); unsafe 35 -> 33
- crates/libtransmission/src/tests/session_test.rs — 62 call lines (`&*p`/`&mut *p`, `Some(&value[..])`/`None` for the nullptr cases, SaveSettings `&[u8]` dir); same assertions; unsafe 116 -> 114
- crates/libtransmission/src/tests/blocklist_test.rs — 19 call lines (`&*`/`&mut *`)
- crates/libtransmission/src/tests/rpc_test.rs — 9 call lines (RPCPort/RPCEnabled; B60 edits :1785-1799, ours :2011-2079)
- crates/libtransmission/src/tests/bug15a_regress.rs — 7 call lines (IsPexEnabled by ref, GetPeerPort `.as_ref()`); the SetPexEnabled raw calls unchanged
- crates/libtransmission/src/tests/move_test.rs — 5 call lines
- crates/libtransmission/src/tests/rename_test.rs — 1 call line (:815)
- crates/libtransmission/src/tests/c30_tor_regress.rs — 1 call line (:200)
- crates/libtransmission/src/torrent.rs — 1 call line (:3854 `tr_sessionIsScriptEnabled(&*session, ..)`)
- crates/daemon/src/daemon.rs (call-site lines only) — C61-held: 7 lines (:901 GetRawSpeed `.as_ref()`, :1640 GetConfigDir, :1652 ReloadBlocklists, :1776 ConfigDirIsContended, :1796 SetRPCCallback, :1801 and :2080 SaveSettings `&config_dir_`); only forced call-site edits, no new unsafe (all inside existing unsafe blocks/fns). NOTE: C61-RW25 (4e323d57) rewrites daemon.rs; the same 6 calls move to its wrapper (:69-85, :410). If C61 lands first, RW-17 re-applies these 6-7 call forms on its rebase.

Not edited (they keep a compatible API, checked by grep and by the cargo prototype):
- tests/test_fixtures.rs (already passes `&*self.session_`; Close kept raw), tests/c30_ses_regress.rs, tests/bug54_regress.rs, tools/difftest/src/bin/difftest_peer/session_modes.rs (Close/Init only)
- transmission.rs, web.rs: `pub use` only
- crates/utils/*, crates/daemon/tests/*, daemon_posix.rs: no call of a changed fn
- rpc_server.rs (getters keep `*const c_char`), session_thread.rs, timer.rs, timer_ev.rs, utils.rs, web.rs, webseed.rs, announcer.rs, tests/announcer_udp_test.rs: none touched
- peer_msgs.rs, tests/peer_msgs_test.rs (RW-13b): not needed

Cannot go now (homes):
- 17 raw fns above -> RW-18 (`tr_sessionSet`) / RW-19 (Close+Init owning handle, thread-hop toggles, LoadTorrents, Fetch, DefaultTrackers, alt-speed setters). With them: their 11 `sess_set!` sites in rpcimpl.rs.
- SESSION-B13 lock callbacks (`lock_lock`/`lock_unlock` -> `lock_raw`/`unlock_raw`, session_thread.rs:217-250 + shim/conc.rs): not an RW-17 call site; session_thread.rs is C61's (RW-31b) and the evthread hooks go away with the mio bridge -> RW-31c..f (C track), or a small unit after C61 lands. Not done in RW-17.
- Mediator `timer_maker(&self) -> &dyn TimerMaker`: needs `TimerMaker::create(&self)` in timer.rs + timer_ev.rs (C61) and touches ~18 files (handshake, ip_cache (B60), port_forwarding, peer_mgr, peer_msgs (RW-13b), webseed/announcer (B60), tr_lpd/tr_dht/tr_utp, peer_io, rpc_server, 4 mediators' tests, difftest lib_dht/session_modes). Removes ~0 unsafe (mediators deref `session_` either way). Not a last step of RW-17: home = a separate small wide unit after C61, B60 and RW-13b land (proposed RW-17b), or fold into RW-19 (mediators get context per call).
- UNS-18 rest in rpcimpl.rs (`session_ref`/`session_mut`, rpcNotify, getTorrents, idle Box, fetch) -> RW-22.
- BUG-55a's 13 lint-flagged non-`tr_session*` fns and the raw receivers (onIdleLimitHit, rpcNotify, fetch, set_global_address, on_*_timer, closeImpl*, verify_add/remove, addTorrent) -> RW-19.

Unsafe estimate (D-685, grep method): 2385 -> ~2170.
- really removed: session.rs ~206 (102 `unsafe fn` + ~104 body blocks) + ~5 (toggle dedupe 4->1, initImpl data/wait); rpcimpl.rs 2 grep (`sess_get!` macro) and 35 macro-hidden call sites become plain calls (of the ~44 UNS-18 concentrated sites; 11 stay in `sess_set!` for the raw fns); tests 2.
- moved: 1 (setSettings__2 -> `&mut *this` for SetCacheLimit_MB). Test and daemon call sites keep their existing unsafe block (deref of the raw fixture/daemon pointer): not counted as removed.
- PD-8 +284 (D-674): ~211 taken back here; the rest (~34 in the 17 raw fns + their callers) with RW-18/RW-19.

Hot: session.rs (whole C-API section; B60 :8705 and C61-RW31b :915 hunks are outside it), rpcimpl.rs (B60 hunks :2879-3475; ours :3024-3028 adjacent to :3037), daemon.rs (C61-RW25 rewrite: call forms re-applied by whoever integrates second).

## UNS-03 (cell B86, COORD 90; design docs/audit/batches/B86/UNS-03-design.md r2)

API change: shim `format_to_n` takes `&mut [E]` (`FmtByte` for u8/i8 replaces `BytePtr`), safe, {fmt} truncation kept; `tr_urlPercentEncode`/`__2` are safe and write into `&mut impl UrlSink` (Vec<u8>, tr_strbuf); `tr_url_parsed_t<'a>` holds `&'a [u8]` views (stored copies `<'static>` from `sv_static()`); after A88: `OutputIt::put` safe, `SliceCursor` replaces the `*mut T` iterator. Re-checked with `cargo check --workspace --all-targets` on 18dc8d67 (rc 0).

Files (25):
- crates/libtransmission/src/shim/fmt.rs — S1: safe format_to_n over a slice, FmtByte; own test 2 lines (B1, B2)
- crates/libtransmission/src/shim/mod.rs — S1: re-export line :35; S4 (after A88): iter re-export :37
- crates/libtransmission/src/shim/fmt_libtests.rs — S1: lib_format_to_n 6 call lines + 1 SAFETY line (B3)
- crates/utils/src/remote.rs — S0 golden; S1 format_date (B5); S2 rpc_parse_list_str (A3)
- crates/utils/src/show.rs — S2: scrape URL percent-encode (A4)
- crates/libtransmission/src/web_utils.rs — S0 golden + seam; S2 UrlSink, safe tr_urlPercentEncode* (A11); S3 tr_url_parsed_t<'a> (C1, C2)
- crates/libtransmission/src/announcer_http.rs — S0 golden; S2 announce_url_new, helpers deleted (A5-A8)
- crates/libtransmission/src/magnet_metainfo.rs — S0 golden; S2 magnet() (A10); S3 scheme check (C6)
- crates/libtransmission/src/webseed.rs — S0 golden + seam; S2 makeUrl (A9); S3 display_name (C5)
- crates/libtransmission/src/announce_list.rs — S0 golden; S3 field type, url_view identity (C3)
- crates/libtransmission/src/announcer.rs — S0 golden; S3 field type, 4 derefs (C4)
- crates/libtransmission/src/web.rs — S3: lines 747-766 only (C9, OWNER ruling Q1)
- crates/libtransmission/src/tests/web_utils_test.rs — S3: 1 line (C10)
- crates/libtransmission/src/tests/p6_ue_regress.rs — S3: 2 lines (C12)
- crates/libtransmission/src/announcer_udp.rs — no hunk (compiles unchanged through url_view, C7)
- crates/libtransmission/src/tests/announce_list_test.rs — no hunk (C11)
- crates/libtransmission/src/tests/rs07b_sitename_golden.rs — no hunk (C13, runs in S3)
- crates/libtransmission/src/shim/iter.rs — S4 after A88: safe put, SliceCursor (Q2 iii), 2 tests changed
- crates/libtransmission/src/peer_mgr.rs — S4 after A88 (A12)
- crates/libtransmission/src/tr_dht.rs — S4 after A88 (A13)
- crates/libtransmission/src/tests/dht_test.rs — S4 after A88 (A14)
- crates/libtransmission/src/rpcimpl.rs — S4 after A88, optional (C8)
- DECISIONS.md, DEVIATIONS.md — records per stage
- docs/audit/batches/B86/UNS-03-test-changes.md — changed test lines with reasons

Not touched: net.rs, utils.rs, blocklist.rs, session.rs, tests/test_fixtures.rs, clients.rs (Q5), log.rs, crates/daemon/*, tools/.
Hot: announcer.rs web.rs (one hunk)

## RW-29 (cell B89, COORD 91; design docs/audit/batches/B89/RW-29-design.md r2)

Unit: `tests/test_fixtures.rs` helpers plus the UNS-16 rests (depthFirstWalk, rimraf, blockingFileWrite; `sync()` kept, D-9701). Test code only: no production file is edited.
API change (test helpers): `depthFirstWalk(&[u8], &mut dyn FnMut(&[u8]))`, `file_func_t = Box<dyn FnMut(&[u8])>`; `createFileWithContents(path, &[u8], n)`; `createTmpfileWithContents(tmpl, &[u8], n)`; `blockingFileWrite(fd, &[u8], len, error)`; SessionTest private fields (settings_, verify notifier). Re-check: see the line at the end of this section.

Files (11):
- crates/libtransmission/src/tests/test_fixtures.rs — all stages (helpers, private fields)
- crates/libtransmission/src/tests/rw29_regress.rs — new: the rw29 tests
- crates/libtransmission/src/tests/mod.rs — one line `pub mod rw29_regress;`
- crates/libtransmission/src/tests/remove_test.rs — forced lines: P1 390/392/393/398, P2 356/491/529/539/575
- crates/libtransmission/src/tests/session_test.rs — forced lines: P1 817/821/822/832/833/835/836 (snapshotDir only)
- crates/libtransmission/src/tests/file_test.rs — forced line: P2 2279
- crates/libtransmission/src/tests/copy_test.rs — forced line: P2 60
- crates/libtransmission/src/tests/torrent_files_test.rs — forced lines: P2 159/238
- crates/libtransmission/src/tests/makemeta_test.rs — forced line: P3 97
- DEVIATIONS.md — test_fixtures rows (.001 withdrawn, .007-.012, locators, .016-.017)
- docs/audit/batches/B89/RW-29-design.md, docs/audit/batches/B89/RW-29-test-changes.md — design and changed test lines

Not touched: every production file under crates/*/src outside tests/, move_test.rs (settings() keeps `*mut`), rename_test.rs, blocklist_test.rs, timer_test.rs, dht_test.rs, tools/.
Hot: test_fixtures.rs (every test module imports it), session_test.rs (lines 817-836 only; RW-19b may touch other lines).
Re-checked after the signature changes (S1-S3) with `scripts/dev.sh cargo check --workspace --tests`: rc 0, no other file needed a change (the 11 files above are the full list).

## RW-31c (cell B94, COORD 94; design docs/audit/batches/B94/RW-31c-design.md r2)
Stage W1 (watchdir on the mio bridge; inotify on libc; no Cargo or vendor change), line numbers of 2c048030:
- crates/libtransmission/src/watchdir_inotify.rs — imports :9, :39-42; new :94-113; Drop :124-158; init :212-242; onInotifyEvent :246-255; handleInotifyEvent :259-381; fields :383-407 (+ cfg(test) hook InotifyWatchdirTestHandle)
- crates/libtransmission/src/tests/watchdir_test.rs — additions only: ev_base_for_test, timer_maker_for_test (no existing line changed)
- crates/libtransmission/src/tests/rw31c_watchdir.rs — new (5 tests)
- crates/libtransmission/src/tests/mod.rs — one line (`pub mod rw31c_watchdir;`)
- DEVIATIONS.md — watchdir_inotify.011-.014
- docs/audit/batches/B94/* — design, test logs
Not touched in W1: watchdir.rs, watchdir_base.rs, timer_ev.rs (the bridge is used as it is), Cargo.toml, vendor/.
Stage W2 (session.rs BoundSocket on the mio bridge; D-10022), line numbers of 2c048030 (track A holds the rest of session.rs, D-647):
- crates/libtransmission/src/session.rs — onCanRead :199-208, struct :219-225 (+1 line), new :4532-4582, Drop :4584-4602; :3705-3706 and the caller :5385 unchanged
- crates/libtransmission/src/tests/rw31c_listener.rs — new (5 tests)
- crates/libtransmission/src/tests/mod.rs — one line (`pub mod rw31c_listener;`)
- DEVIATIONS.md — session.612, CORRECTION session.563 (locator 4493 -> 4563)
- docs/audit/batches/B94/W2-tests-old-code.log, W2-tests-new-code.log
Not touched in W2: timer_ev.rs, net.rs, peer_io.rs, Cargo.toml, vendor/.
Stage W3 (tr_peerIo read/write readiness on the mio bridge; design r4; D-10030), line numbers of 2c048030 (track A holds the rest of peer_io.rs, D-647; :943-947 untouched):
- crates/libtransmission/src/timer_ev.rs — bridge section :476-865 and the new IoWatch after FdWatch (step 2: SourceKind Fd/Io, add_io, set_armed, sync_io, remove_io, run_io, (token, r, w) readiness, Fd-only re-register, cfg(test) io pause hook); anchors timer_ev.007, timer_ev.008
- crates/libtransmission/src/peer_io.rs — fields :730-731; new :893, :895, :912-913; create :956-957 (OWNER ruling: WeakPtr before set_socket); set_socket :1143-1152 (+ io_closure_call, cfg(test) branch counters and io_watch_for_test after it); close :1181-1185; did_write_wrapper comment :1271; event_write_cb :1400-1403; try_read comment :1602; event_read_cb :1642-1648; event_enable/disable/poll_event :1684-1779
- crates/libtransmission/src/tests/rw31c_peer_io.rs — new (10 goldens, step 1; + 2 new-code-only tests)
- crates/libtransmission/src/tests/rw31c_bridge_io.rs — new (5 tests, step 2)
- crates/libtransmission/src/tests/mod.rs — two lines (`pub mod rw31c_bridge_io;`, `pub mod rw31c_peer_io;`)
- DEVIATIONS.md — peer_io.123-.128, WITHDRAWN peer_io.112, timer_ev.007 (io sources), timer_ev.008 (shared socket-order row), CORRECTION session.612 (points to timer_ev.008)
- UPSTREAM_BUGS.md — UB-peer_io-002
- docs/audit/batches/B94/W3-tests-old-code.log, W3-tests-new-code.log, W3-asan.log
Not touched in W3: peer_io.rs outside the ranges above, session.rs, net.rs, handshake.rs, existing tests, Cargo.toml, vendor/.
Re-checked with `scripts/dev.sh cargo clippy --workspace --all-targets -- -D warnings`: rc 0.
