# Wide-unit file lists (A21, 2026-11-18)

Found by grep on port (read-only, no build). Paths repo-relative. "compiler-driven" = file uses the changed API in a way that compiles today and may or may not be rejected after the change (lifetime/bound inference); a worker edits it only if cargo check rejects it. Blocked-by uses target/sched/inflight-B.txt (TB17 phases T2, F36, F38, T1; session.rs released) and inflight-C.txt (C20 RW-28); (B)/(C) marks the track. Track B's "Never" list (rpcimpl.rs, rpc_server.rs, utils.rs, cache.rs, crypto_utils*, Cargo.toml) is not counted as in flight.

## BUG-15b

API change: SharedPtr/WeakPtr/DeleteGuard Send+Sync only for T: Send+Sync, UnsafeGlobal likewise; AssertSend field private + `pub unsafe fn new` (each site an unsafe block with SAFETY, destructuring via into_inner); TypeMap<V: Send> = Mutex<HashMap> with `with::<T,R>(&self, f)`, serializer converter storage through it. SharedPtr bound fallout found by grep: none (session-thread closures carry no Send bound; with_deleter is internal).

Files (20):
- crates/libtransmission/src/shim/ptr.rs — def: SharedPtr/WeakPtr/DeleteGuard Send+Sync need T: Send+Sync; AssertSend private field + unsafe fn new; compile_fail doctests
- crates/libtransmission/src/shim/global.rs — def: UnsafeGlobal<T> Send/Sync bounded on T: Send+Sync; drop the Rc test
- crates/libtransmission/src/shim/slice.rs — def: TypeMap<V: Send> as Mutex map + with::<T,R>(f); concurrency test
- crates/libtransmission/src/serializer.rs — def: converter storage through TypeMap::with (SER-B9)
- crates/libtransmission/src/rpcimpl.rs — SessionGetter/SessionSetter boxes need + Send + Sync (stored in UnsafeGlobal MAP_STORAGE)
- crates/libtransmission/src/announcer_udp.rs — 1 AssertSend site
- crates/libtransmission/src/peer_io.rs — 8 AssertSend uses (in-file tests)
- crates/libtransmission/src/port_forwarding_upnp.rs — 1 AssertSend site
- crates/libtransmission/src/session_thread.rs — 2 AssertSend uses (construct + destructure)
- crates/libtransmission/src/torrent.rs — 15 AssertSend uses (construct + tuple-destructure of .0)
- crates/libtransmission/src/torrent_magnet.rs — 1 AssertSend site
- crates/libtransmission/src/verify.rs — 1 AssertSend site
- crates/libtransmission/src/web.rs — 1 AssertSend site
- crates/libtransmission/src/webseed.rs — 2 AssertSend uses
- crates/libtransmission/src/tests/cache_session_thread_test.rs — 2 AssertSend uses
- crates/libtransmission/src/tests/cache_test.rs — 2 AssertSend uses
- crates/libtransmission/src/tests/p6_ue_regress.rs — 1 AssertSend use
- crates/libtransmission/src/tests/peer_msgs_test.rs — 12 AssertSend uses
- crates/libtransmission/src/tests/web_test.rs — 1 AssertSend use
- crates/libtransmission/src/tests/serializer_tests.rs — GM 8-thread converter case (new test)

Hot: torrent.rs rpcimpl.rs
Blocked by: torrent.rs(B) verify.rs(B) announcer_udp.rs(B) peer_io.rs(B) port_forwarding_upnp.rs(C)

## BUG-31

API change: `trait ValueIf<'s> { fn value_if(&'s tr_variant) -> Option<Self> }` (str views tied to the borrow, no *const [u8] cast); `unmanaged_string(&'static [u8])` (non-static callers use new__2, benc inplace a no-op); `make_raw`/`tr_variantListAddRaw`/`tr_variantDictAddRaw` take `&[u8]`; reserve = total capacity.

Files (27):
- crates/libtransmission/src/variant.rs — def: trait ValueIf<'s>, unmanaged_string(&'static [u8]), make_raw/AddRaw(&[u8]), reserve = total capacity
- crates/libtransmission/src/variant_benc.rs — def: in-place parse copies (inplace() no-op for benc), line 293
- crates/libtransmission/src/variant_json.rs — unmanaged_string(str) with a borrowed parser slice (line 191) -> new__2
- crates/libtransmission/src/makemeta.rs — make_raw(ptr,len) -> &[u8] (line 1159)
- crates/libtransmission/src/tr_dht.rs — 3 tr_variantDictAddRaw(ptr,len) calls
- crates/libtransmission/src/peer_msgs.rs — 3 tr_variantDictAddRaw(ptr,len) calls (+5 str-view getters, compiler-driven)
- crates/libtransmission/src/resume.rs — 6 unmanaged_string on non-static data -> new__2 (357,409,831,882,1955,1963)
- crates/libtransmission/src/rpcimpl.rs — ~14 unmanaged_string on non-static data -> new__2 (+30 str-view getters, compiler-driven)
- crates/utils/src/remote.rs — unmanaged_string(group) non-static at 1291 (+31 str-view getters, compiler-driven)
- crates/daemon/src/daemon.rs — compiler-driven: 6 value_if<&[u8]>/StrView uses
- crates/libtransmission/src/api_compat.rs — compiler-driven: 8 value_if<&[u8]>/StrView uses
- crates/libtransmission/src/peer_mgr.rs — compiler-driven: 1 str-view getter
- crates/libtransmission/src/serializer.rs — compiler-driven: 8 value_if<&[u8]>/StrView uses
- crates/libtransmission/src/torrent_magnet.rs — compiler-driven: 1 str-view getter
- crates/libtransmission/src/torrent_queue.rs — compiler-driven: 1 str-view getter
- crates/utils/src/edit.rs — compiler-driven: 9 str-view getters
- crates/utils/src/show.rs — compiler-driven: 1 str-view getter
- tools/difftest/src/main.rs — compiler-driven: 2 str-view getters
- crates/libtransmission/src/tests/variant_test.rs — new compile_fail/Miri/reserve/AddRaw tests; 31 str-view uses
- crates/libtransmission/src/tests/api_compat_test.rs — compiler-driven: 2 str-view uses
- crates/libtransmission/src/tests/json_test.rs — compiler-driven: 19 str-view uses
- crates/libtransmission/src/tests/makemeta_test.rs — compiler-driven: 2 str-view uses
- crates/libtransmission/src/tests/phase6_regress.rs — compiler-driven: 3 str-view uses
- crates/libtransmission/src/tests/rpc_test.rs — compiler-driven: 27 str-view uses
- crates/libtransmission/src/tests/serializer_tests.rs — compiler-driven: 13 str-view uses
- crates/libtransmission/src/tests/settings_test.rs — compiler-driven: 7 str-view uses
- crates/libtransmission/src/tests/test_fixtures.rs — compiler-driven: 2 str-view uses

Hot: peer_mgr.rs rpcimpl.rs peer_msgs.rs tests/test_fixtures.rs
Blocked by: makemeta.rs(B) peer_msgs.rs(B) peer_mgr.rs(B) torrent_queue.rs(B)

## BUG-44

API change: `tr_strerror(e: i32) -> Vec<u8>` (strerror_r, callers drop cstr_to_sv); `tr_num_parse_range(str, max: usize) -> Vec<i32>` (empty on malformed); tr_truncd/tr_file_save/tr_file_read/tr_strratio keep their signatures (internal fixes).

Files (18):
- crates/libtransmission/src/utils.rs — def: String tr_truncd, tr_file_save create_new/0o666/cleanup, tr_file_read on info, tr_num_parse_range(str, max), tr_strerror -> Vec<u8> via strerror_r, exact tr_strratio sentinels
- crates/libtransmission/src/error.rs — set_from_errno uses the new tr_strerror (166-175)
- crates/daemon/src/daemon.rs — tr_strerror x6 (drop cstr_to_sv)
- crates/daemon/src/daemon_posix.rs — tr_strerror x2
- crates/libtransmission/src/blocklist.rs — tr_strerror x8
- crates/libtransmission/src/inout.rs — tr_strerror x2
- crates/libtransmission/src/net.rs — tr_strerror x4
- crates/libtransmission/src/peer_mgr.rs — tr_strerror x2
- crates/libtransmission/src/port_forwarding_natpmp.rs — tr_strerror x2
- crates/libtransmission/src/rpcimpl.rs — tr_strerror x3
- crates/libtransmission/src/subprocess_posix.rs — tr_strerror x2
- crates/libtransmission/src/tr_lpd.rs — tr_strerror x3
- crates/libtransmission/src/tr_udp.rs — tr_strerror x3
- crates/libtransmission/src/watchdir_inotify.rs — tr_strerror x10
- crates/utils/src/remote.rs — tr_num_parse_range x3 pass max + "Invalid range"; tr_strratio caller (350)
- tools/difftest/src/bin/difftest-lib.rs — tr_num_parse_range call (249) needs max; tr_strratio/truncd oracle rows
- crates/libtransmission/src/tests/handshake_test.rs — tr_strerror x4
- crates/libtransmission/src/tests/utils_test.rs — tr_num_parse_range x5 calls + new truncd/file_save/file_read/strerror/strratio tests

Hot: peer_mgr.rs rpcimpl.rs
Blocked by: inout.rs(B) blocklist.rs(B) watchdir_inotify.rs(B) peer_mgr.rs(B)

## BUG-41

API change: `from_compact*(&[u8]) -> Option<(T, &[u8])>` (tr_address, tr_socket_address, tr_port, tr_pex incl. added_f slice), `to_compact*(&mut Vec<u8>)` (net + tr_pex), `tr_pex::from_variant(&[tr_variant])`, `display_name(&self, out: &mut [u8]) -> &[u8]` tied to out, `tr_netSetCongestionControl(&CStr)`, blocklist `save(&[address_range_t])`; mime table sorted, loaded_ Cell<bool>, if_nametoindex 0 -> None, strip_suffix, getSiteName .get(). tr_peerMgrAddPex stays (out of scope; slicing it would add session.rs, torrent.rs).

Files (17):
- crates/libtransmission/src/net.rs — def: from_compact*(&[u8]) -> Option<(T,&[u8])>, to_compact*(&mut Vec<u8>), display_name(&mut [u8]) tied to out, tr_netSetCongestionControl(&CStr), to_interface_index 0 -> None
- crates/libtransmission/src/peer_mgr.rs — def: tr_pex from_compact_ipv4/6(&[u8],&[u8]), to_compact/__2 (&mut Vec, &[tr_pex]), from_variant(&[tr_variant]); callers 1820, 4399, 4458-4466, display_name buf 4928
- crates/libtransmission/src/blocklist.rs — def: save(&[address_range_t]), loaded_ Cell<bool>, I/O errors logged, strip_suffix; from_compact_ipv4 x2 (681,686)
- crates/libtransmission/src/mime_types.rs — def: table sorted bytewise (2433-2441, mirror 1188-1196)
- crates/libtransmission/src/web_utils.rs — def: bounded .get(..) in getSiteName (711-720)
- crates/libtransmission/src/announcer_http.rs — display_name(buf) x2, from_compact x3
- crates/libtransmission/src/announcer_udp.rs — tr_pex::from_compact_ipv4/6 x2
- crates/libtransmission/src/peer_msgs.rs — from_compact x6, to_compact x3
- crates/libtransmission/src/peer_socket.rs — tr_netSetCongestionControl(&CStr) caller (322)
- crates/libtransmission/src/resume.rs — tr_pex::from_variant(ptr,n) -> slice (295)
- crates/libtransmission/src/tr_dht.rs — from_compact x6 (tr_pex, tr_address, tr_port)
- tools/difftest/src/bin/difftest-lib.rs — tr_socket_address::from_compact x2
- tools/difftest/src/bin/difftest-peer.rs — from_compact x5, to_compact__2 x1
- crates/libtransmission/src/tests/net_test.rs — from_compact x4, to_compact x8 + short-input test
- crates/libtransmission/src/tests/dht_test.rs — to_compact__2(back_inserter) x2
- crates/libtransmission/src/tests/blocklist_test.rs — NW-B5/B6/UB-blocklist-002 tests
- crates/libtransmission/src/tests/utils_test.rs — mime table sortedness + every-suffix test

Hot: peer_mgr.rs peer_msgs.rs
Blocked by: blocklist.rs(B) announcer_udp.rs(B) peer_msgs.rs(B) peer_socket.rs(B) peer_mgr.rs(B)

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
Blocked by: torrent.rs(B) inout.rs(B) open_files.rs(B) makemeta.rs(B) blocklist.rs(B) watchdir.rs(B) watchdir_inotify.rs(B) announcer_udp.rs(B) peer_io.rs(B) port_forwarding_upnp.rs(C) port_forwarding.rs(C)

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
Blocked by: torrent.rs(B) tests/torrent_magnet_test.rs(B) file_posix.rs(B) inout.rs(B) open_files.rs(B) makemeta.rs(B) blocklist.rs(B) tests/file_test.rs(B) watchdir.rs(B) watchdir_inotify.rs(B) announcer_udp.rs(B) tests/watchdir_test.rs(B) torrent_queue.rs(B) tests/torrent_queue_test.rs(B)


## Overlap and grouping (COORD 21, for the OWNER)

Computed from the Files lists above (paths under crates/libtransmission/src/ unless noted). The shared files are listed only where there are 5 or fewer.

### Size per unit
| Unit | Files | Size | Why |
|---|---|---|---|
| BUG-15b | 20 | medium | 3 definition files (ptr, global, slice) plus serializer; the other files are mechanical `AssertSend::new` call sites (PD-8 unsafe growth) |
| BUG-31 | 27 | large | lifetime changes to the variant API; 20 of its files are "compiler-driven", so the real count is only known after `cargo check` |
| BUG-44 | 18 | medium | 6 utils rows; each fix is local, but the call sites ripple |
| BUG-41 | 17 | medium | net codecs, blocklist, mime and interface fixes; peer_mgr/peer_msgs/difftest callers |
| BUG-50b rest | 35 | large | the injective bformat! macro (SHIM-B10) plus 30 files of `as &dyn Display` casts (SHIM-B9) |
| RW-01 | 52 | large | rewrite of tr_strbuf; about 40 c_str() users; RW category (PD-1: after the BUG and UNS units) |

### Pairwise shared files
| Pair | Shared | Files |
|---|---|---|
| BUG-15b / BUG-31 | 4 | rpcimpl.rs serializer.rs tests/serializer_tests.rs torrent_magnet.rs |
| BUG-15b / BUG-44 | 1 | rpcimpl.rs |
| BUG-15b / BUG-41 | 1 | announcer_udp.rs |
| BUG-15b / BUG-50b | 7 | |
| BUG-15b / RW-01 | 3 | announcer_udp.rs rpcimpl.rs torrent.rs |
| BUG-31 / BUG-44 | 4 | crates/daemon/src/daemon.rs crates/utils/src/remote.rs peer_mgr.rs rpcimpl.rs |
| BUG-31 / BUG-41 | 4 | peer_mgr.rs peer_msgs.rs resume.rs tr_dht.rs |
| BUG-31 / BUG-50b | 7 | |
| BUG-31 / RW-01 | 8 | |
| BUG-44 / BUG-41 | 5 | blocklist.rs net.rs peer_mgr.rs tests/utils_test.rs tools/difftest/src/bin/difftest-lib.rs |
| BUG-44 / BUG-50b | 9 | |
| BUG-44 / RW-01 | 8 | |
| BUG-41 / BUG-50b | 4 | announcer_http.rs announcer_udp.rs blocklist.rs net.rs |
| BUG-41 / RW-01 | 8 | |
| BUG-50b / RW-01 | 18 | |

### Which units can run at the same time
- No two lists are fully disjoint.
- Nearly disjoint, if one small named hunk is done first:
  - **BUG-15b with BUG-41.** They share only announcer_udp.rs, where BUG-15b changes one `AssertSend` site. BUG-15b commits that hunk first and hands the file over; then they are disjoint.
  - **BUG-15b with BUG-44.** They share only rpcimpl.rs, where BUG-15b adds `+ Send + Sync` to the SessionGetter/SessionSetter boxes. BUG-15b commits that hunk first; then they are disjoint.
- BUG-41 and BUG-44 share 5 files, including peer_mgr.rs and difftest-lib.rs, so they cannot run together. BUG-15b can therefore pair with only one of them.
- BUG-31, BUG-50b and RW-01 each share 4 or more files with every other unit, so each must run alone (or only next to units that are already integrated).
- RULEBOOK-OPS "Worker models" says wide units run "alone, while all tracks wait". Running a pair at once needs an OWNER ruling on top of that line.

### Recommended order
1. BUG-15b + BUG-41 on two tracks. BUG-15b hands over announcer_udp.rs first. Start when track B releases torrent.rs, verify.rs, announcer_udp.rs, peer_io.rs, blocklist.rs, peer_msgs.rs, peer_socket.rs and peer_mgr.rs, and track C releases port_forwarding_upnp.rs.
2. BUG-31 alone. It shares 4 files with BUG-15b, including serializer.rs, and BUG-34 and BUG-32 hang on it.
3. BUG-44 alone. BUG-47 and BUG-49 hang on it.
4. Rest of BUG-50b alone.
5. RW-01 last. It is RW category and shares 18 files with BUG-50b.

Alternative to step 1: BUG-15b + BUG-44, with BUG-15b's rpcimpl.rs hunk done first, then BUG-41 alone.
