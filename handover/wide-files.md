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
