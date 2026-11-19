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
