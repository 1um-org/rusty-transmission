# C61 GA base comparison (C61 head ba71edb6 vs base 742688e5)

Logs: asan-C61-smoke.log / asan-C61-test.log (C61, earlier run) vs asan-C61-base-smoke.log / asan-C61-base-test.log (base). Note: the original C61 asan-out dir no longer exists; C61 stacks below come from a re-run of the others group (pkg:daemon) on ba71edb6 in the same copy root.

## Verdict per C61 finding
- smoke LeakSanitizer 184-byte leak tr_ip_cache::new (ip_cache.rs:498) via tr_session::new via DaemonRt::start: ALSO ON BASE (base smoke rc=1, reports=1, same site; stack below).
- peer_io ASAN heap-use-after-free peer_socket.rs:230 (p6_ub_peer_io_001_tcp_try_read_survives_io_freed_in_can_read): ALSO ON BASE (identical SUMMARY line).
- announcer_udp bug25_unspec_request_fails_only_when_no_other_family_is_up panic announcer_udp.rs:2034: ALSO ON BASE (flake, D-685).
- unallowed tr_ip_cache::new leaks in many groups (36 groups): ALSO ON BASE (36 on base, 37 on C61; the extra one is pkg:daemon, below).
- http_announce_data::new leak (announcer_http.rs:173, bitfield_test group): ALSO ON BASE (UNALLOWED line present in both).
- libtransmission:non-lib ASAN-ERROR: ALSO ON BASE.
- Per-group verdict table (142 groups each): identical except pkg:daemon (C61 rc=101 test-failed+LEAK(rust-project); base rc=0 clean).
- pkg:daemon: NEW IN C61 as a group result. Failing tests (reproduced on ba71edb6): rw25_pidfile_and_shutdown_order (rw25_daemon.rs:281), rw25_sigint_exits_zero (:302), rw25_sighup_reloads_settings (:326), rw25_lock_contended_start_exits_1 (:345). These tests are new in C61 (crates/daemon/tests/rw25_daemon.rs does not exist on base; base daemon group had no rw25 tests, so it was clean). They assert daemon exit status; under ASan the daemon exits 1 on SIGTERM/SIGINT because of the same ip_cache.rs:498 leak that smoke shows on base. Root cause is the pre-existing leak, newly exposed by the new tests; plus the unallowed tr_ip_cache::new row in the daemon group.

## Stack: tr_ip_cache::new leak, base smoke (C61-base-asan-out-keep/smoke-asan.8499), first 15 frames
```
Direct leak of 184 byte(s) in 1 object(s) allocated from:
    #0 0xaaaac6c4ff18 in malloc (/w/target/linux-asan/aarch64-unknown-linux-gnu/debug/transmission-daemon+0x24ff18) (BuildId: e2c12b71a174edfd24db73a52180ffbcacd3b174)
    #1 0xaaaac6e9214c in alloc::alloc::alloc /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/alloc.rs:158:9
    #2 0xaaaac6e9214c in <alloc::alloc::Global>::alloc_impl_runtime /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/alloc.rs:335:73
    #3 0xaaaac6e92e4c in <alloc::alloc::Global>::alloc_impl /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/alloc.rs:457:9
    #4 0xaaaac6e92e4c in <alloc::alloc::Global as core::alloc::Allocator>::allocate /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/alloc.rs:575:14
    #5 0xaaaac6ed3af0 in <alloc::boxed::Box<alloc::rcs::rc::RcInner<core::mem::maybe_uninit::MaybeUninit<libtransmission::ip_cache::tr_ip_cache>>>>::try_new_uninit_in /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown
    #6 0xaaaac6ed3a84 in <alloc::boxed::Box<alloc::rcs::rc::RcInner<core::mem::maybe_uninit::MaybeUninit<libtransmission::ip_cache::tr_ip_cache>>>>::new_uninit_in /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-lin
    #7 0xaaaac6ed3b84 in <alloc::boxed::Box<alloc::rcs::rc::RcInner<core::mem::maybe_uninit::MaybeUninit<libtransmission::ip_cache::tr_ip_cache>>>>::new_in /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/
    #8 0xaaaac732b524 in <alloc::rcs::rc::Rc<libtransmission::ip_cache::tr_ip_cache>>::new_cyclic_in::<<libtransmission::ip_cache::tr_ip_cache>::new::{closure#0}> /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-lin
    #9 0xaaaac732ae18 in <alloc::rcs::rc::Rc<libtransmission::ip_cache::tr_ip_cache>>::new_cyclic::<<libtransmission::ip_cache::tr_ip_cache>::new::{closure#0}> /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-
    #10 0xaaaac6ecac3c in <libtransmission::ip_cache::tr_ip_cache>::new /w/crates/libtransmission/src/ip_cache.rs:498:10
    #11 0xaaaac6ecb1cc in <libtransmission::ip_cache::tr_ip_cache>::create /w/crates/libtransmission/src/ip_cache.rs:547:8
    #12 0xaaaac71ac6ec in <libtransmission::session::tr_session>::new /w/crates/libtransmission/src/session.rs:8703:34
    #13 0xaaaac71b3718 in libtransmission::session::tr_sessionInit /w/crates/libtransmission/src/session.rs:4923:33
    #14 0xaaaac6c81ed8 in <daemon::daemon::tr_daemon>::start /w/crates/daemon/src/daemon.rs:1766:23
    #15 0xaaaac6c7daf0 in <daemon::daemon::tr_daemon>::spawn /w/crates/daemon/src/daemon_posix.rs:333:31
```

## Stack: same leak in C61 pkg:daemon rw25 run (ba71edb6), first 15 frames
```
Direct leak of 184 byte(s) in 1 object(s) allocated from:
    #0 0xaaaab3732b54 in malloc (/w/target/linux-asan/aarch64-unknown-linux-gnu/debug/transmission-daemon+0x252b54) (BuildId: cb85d909fdc312a0ad0a8d3a05705f32afdeefb4)
    #1 0xaaaab3b91e40 in alloc::alloc::alloc /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/alloc.rs:158:9
    #2 0xaaaab3b91e40 in <alloc::alloc::Global>::alloc_impl_runtime /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/alloc.rs:335:73
    #3 0xaaaab3b921f8 in <alloc::alloc::Global>::alloc_impl /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/alloc.rs:457:9
    #4 0xaaaab3b921f8 in <alloc::alloc::Global as core::alloc::Allocator>::allocate /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/alloc.rs:575:14
    #5 0xaaaab3c4c2ac in <alloc::boxed::Box<alloc::rcs::rc::RcInner<core::mem::maybe_uninit::MaybeUninit<libtransmission::ip_cache::tr_ip_cache>>>>::try_new_uninit_in /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown
    #6 0xaaaab3c4c240 in <alloc::boxed::Box<alloc::rcs::rc::RcInner<core::mem::maybe_uninit::MaybeUninit<libtransmission::ip_cache::tr_ip_cache>>>>::new_uninit_in /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-lin
    #7 0xaaaab3c4c340 in <alloc::boxed::Box<alloc::rcs::rc::RcInner<core::mem::maybe_uninit::MaybeUninit<libtransmission::ip_cache::tr_ip_cache>>>>::new_in /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/
    #8 0xaaaab3e40970 in <alloc::rcs::rc::Rc<libtransmission::ip_cache::tr_ip_cache>>::new_cyclic_in::<<libtransmission::ip_cache::tr_ip_cache>::new::{closure#0}> /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-lin
    #9 0xaaaab3e40264 in <alloc::rcs::rc::Rc<libtransmission::ip_cache::tr_ip_cache>>::new_cyclic::<<libtransmission::ip_cache::tr_ip_cache>::new::{closure#0}> /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-
    #10 0xaaaab3f0b300 in <libtransmission::ip_cache::tr_ip_cache>::new /w/crates/libtransmission/src/ip_cache.rs:498:10
    #11 0xaaaab3f0b890 in <libtransmission::ip_cache::tr_ip_cache>::create /w/crates/libtransmission/src/ip_cache.rs:547:8
    #12 0xaaaab3849880 in <libtransmission::session::tr_session>::new /w/crates/libtransmission/src/session.rs:8703:34
    #13 0xaaaab38508ac in libtransmission::session::tr_sessionInit /w/crates/libtransmission/src/session.rs:4923:33
    #14 0xaaaab3765a68 in <daemon::daemon::DaemonRt>::start /w/crates/daemon/src/daemon.rs:757:34
    #15 0xaaaab37670b0 in <daemon::daemon::DaemonRt>::spawn /w/crates/daemon/src/daemon_posix.rs:149:20
```

## Stack: peer_io heap-use-after-free (base), first 15 frames
```
==5635==ERROR: AddressSanitizer: heap-use-after-free on address 0xfd7f8a870140 at pc 0xaaaabc6a4bcc bp 0xfbff83e18730 sp 0xfbff83e18728
READ of size 4 at 0xfd7f8a870140 thread T7
    #0 0xaaaabc6a4bc8 in <libtransmission::peer_socket::tr_peer_socket__handle>::utp /w/crates/libtransmission/src/peer_socket.rs:230:33
    #1 0xaaaabb2f24e8 in <libtransmission::peer_io::tr_peerIo>::try_read /w/crates/libtransmission/src/peer_io.rs:1614:55
    #2 0xaaaabc69a31c in libtransmission::peer_io::p6_utp_drained_tests::SessionTest_p6_ub_peer_io_001_tcp_try_read_survives_io_freed_in_can_read::{closure#0}::{closure#0} /w/crates/libtransmission/src/peer_io.rs:2378:33
    #3 0xaaaabc5884d0 in <() as libtransmission::session_thread::tr_session_thread__Args<libtransmission::peer_io::p6_utp_drained_tests::SessionTest_p6_ub_peer_io_001_tcp_try_read_survives_io_freed_in_can_read::{closure#0}::{closu
    #4 0xaaaabb3a4f20 in <libtransmission::session::tr_session>::run_in_session_thread::<libtransmission::peer_io::p6_utp_drained_tests::SessionTest_p6_ub_peer_io_001_tcp_try_read_survives_io_freed_in_can_read::{closure#0}::{closu
    #5 0xaaaabb04eecc in <<libtransmission::session::tr_session>::run_in_session_thread<libtransmission::peer_io::p6_utp_drained_tests::SessionTest_p6_ub_peer_io_001_tcp_try_read_survives_io_freed_in_can_read::{closure#0}::{closur
    #6 0xaaaabb46f2b0 in <alloc::boxed::Box<dyn core::ops::function::FnOnce<(), Output = ()> + core::marker::Send> as core::ops::function::FnOnce<()>>::call_once /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linu
    #7 0xaaaabb571298 in <libtransmission::session_thread::tr_session_thread_impl>::on_work_available /w/crates/libtransmission/src/session_thread.rs:706:13
    #8 0xaaaabb570ef0 in <libtransmission::session_thread::tr_session_thread_impl>::on_work_available_static /w/crates/libtransmission/src/session_thread.rs:681:9
    #9 0xaaaabcd46bfc in event_process_active_single_queue event.c
    #10 0xaaaabcd48ca8 in event_base_loop (/w/target/linux-asan/aarch64-unknown-linux-gnu/debug/build/libtransmission/00ff949ef0a4d984/out/libtransmission-00ff949ef0a4d984+0x2388ca8) (BuildId: 200fb2612bccec38bc7a0d32f64f47a694178
    #11 0xaaaabb570e04 in <libtransmission::session_thread::tr_session_thread_impl>::session_thread_func /w/crates/libtransmission/src/session_thread.rs:657:18
    #12 0xaaaabc578f28 in <libtransmission::session_thread::tr_session_thread_impl>::new::{closure#0} /w/crates/libtransmission/src/session_thread.rs:475:13
    #13 0xaaaabc4ccebc in std::sys::backtrace::__rust_begin_short_backtrace::<<libtransmission::session_thread::tr_session_thread_impl>::new::{closure#0}, ()> /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-g
```

## Stack: http_announce_data::new leak (base; no stack was kept for bitfield_test's instance, taken from tests::bug40_regress in the base run), first 15 frames
```
Direct leak of 1 byte(s) in 1 object(s) allocated from:
    #0 0xaaaad98922e0 in malloc (/w/target/linux-asan/aarch64-unknown-linux-gnu/debug/build/libtransmission/00ff949ef0a4d984/out/libtransmission-00ff949ef0a4d984+0x4322e0) (BuildId: 200fb2612bccec38bc7a0d32f64f47a694178f20)
    #1 0xaaaada7118e0 in std::sys::alloc::unix::alloc /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/alloc/unix.rs:31:18
    #2 0xaaaada3884b0 in <std::alloc::System>::alloc_impl /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/alloc.rs:169:78
    #3 0xaaaada388d34 in <std::alloc::System as core::alloc::Allocator>::allocate /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/alloc.rs:231:14
    #4 0xaaaadb1d0cf4 in <std::alloc::System as core::alloc::global::GlobalAlloc>::alloc /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/alloc/global.rs:361:20
    #5 0xaaaad9dad418 in <libtransmission::torrent::bug01_doomed_swarm_tests::CountingAlloc as core::alloc::global::GlobalAlloc>::alloc /w/crates/libtransmission/src/torrent.rs:8078:96
    #6 0xaaaad9daab68 in __rustc::__rust_alloc /w/crates/libtransmission/src/torrent.rs:8093:19
    #7 0xaaaadb843174 in <alloc::raw_vec::RawVecInner>::try_allocate_in (/w/target/linux-asan/aarch64-unknown-linux-gnu/debug/build/libtransmission/00ff949ef0a4d984/out/libtransmission-00ff949ef0a4d984+0x23e3174) (BuildId: 200fb26
    #8 0xaaaadb7afcbc in <alloc::raw_vec::RawVecInner>::with_capacity_in /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/raw_vec/mod.rs:453:15
    #9 0xaaaadb7b16c4 in <alloc::raw_vec::RawVec<u8>>::with_capacity_in /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/raw_vec/mod.rs:187:20
    #10 0xaaaadb7b16c4 in <alloc::vec::Vec<u8>>::with_capacity_in /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/vec/mod.rs:939:20
    #11 0xaaaadb7b16c4 in <u8 as <[_]>::to_vec_in::ConvertVec>::to_vec::<alloc::alloc::Global> /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/slice.rs:448:29
    #12 0xaaaadb7b1ad8 in <[u8]>::to_vec_in::<alloc::alloc::Global> /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/slice.rs:400:16
    #13 0xaaaadb7b1ad8 in <[u8]>::to_vec /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/slice.rs:376:14
    #14 0xaaaad9d71088 in <libtransmission::announcer_http::announce_helpers::http_announce_data>::new /w/crates/libtransmission/src/announcer_http.rs:173:35
```
