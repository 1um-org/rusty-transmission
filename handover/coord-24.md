# COORD 24 handover (track C, cell C24) — wave closed

State: cell C24 integrated on `port` by fast-forward ba722b68 -> 98eaef7d (after a rebase onto BUG-41, D-642), plus logs commit e0033ac3 "C24: cell gate logs (D-3006)", under the port lock (released). D- block D-3000..D-3099: used D-3000..D-3006 (next free D-3007). Unit docs and fixer notes: docs/audit/batches/C24/*.md. Toolkit target/sched/c24-toolkit.md; gate brief target/sched/c24-gates.md. target/sched/inflight-C.txt cleared. Branches C24, C24-{BUF,FILE,PF,LRU} and their worktrees left (sources only; build dirs deleted).

Done:
- BUG-38 DISKIO-B13, non-wide part (D-3001 tr_buffer, D-3002 file layer): tr_buffer slice API (as_slice, reserve_slice, to_slice, add_slice, byte traits; to_buf unsafe fn); file_posix read/write over slices, &CStr paths, tr_sys_dir_read_name -> Option<&CStr> tied to the handle; inout threads &mut tr_session (with_session gone). GR type-level: bug38_stackbuffer_slice_api_roundtrip, bug38f_file_io_is_bounded_by_the_slice, bug38f_dir_functions_take_slices_and_borrow.
- BUG-43b B2/B3 port_forwarding.rs (D-3004): one Box::into_raw root, owner handle frees in Drop; create takes Box<dyn Mediator>; session field port_forwarding_mediator_ removed (DEV session.600). GR bug43b_object_owns_its_mediator (type-level); bug43b_timer_fires_after_owner_mut_calls (defect Miri-only).
- UNS-13a (D-3003): file layer on std; rustix NOT adopted (D-3000), remaining libc calls each in one wrapper. DEV file_posix.109-.113, inout.011/.012, makemeta.303.
- UNS-13b (D-3005): lru_cache [Entry; N], open_files; 7 eviction-order tests (tests/lru_cache_test.rs) pass before and after.
- Gates: on b3c984eb G0 ci-logs/ci-C24.log 1048/0/12, GK disk-compat-C24.log = TB17, GPe difftest-peer-C24.log = TB17-r2, GM buffer_test + lru_cache_test clean SB/TB (miri-C24-{sb,tb}.log), GS u8-verify/u8-move/u8-rename/rs-to-ref PASS. After rebase on 98eaef7d: G0 ci-C24b.log 1056/0/12, unsafe 3656 -> 3590; GPe and GK = TB23. Only growth: tests/bug36_regress.rs 1 -> 3 (accepted, D-3006). No docker-ci.

Next (deferred hunks, all in wide-unit files; full lists in docs/audit/batches/C24/BUG-38.md and BUG-38-file.md):
- tr_buffer raw callers: announcer_udp.rs, peer_msgs.rs, peer_socket.rs (now free: BUG-41 closed), peer_io.rs, webseed.rs (BUG-15b, track A). Move them to as_slice/add_slice/to_slice/reserve_slice, then make add/reserve_space/data unsafe or drop them; peer_io.rs:276 write<T> generic.
- verify.rs:437 -> tr_sys_file_read_at_slice, then drop raw tr_sys_file_read_at (and the two CString::from_raw in bug36_regress pin tests).
- inout public tr_ioRead/tr_ioWrite still take raw pointers (callers torrent.rs, cache.rs, cache_test.rs).
- UNS-13a rustix adoption (fallocate/fadvise/statvfs) if wanted later; UNS-13c (cache, watchdir, disk tests) is now unblocked except cache.rs with RW-11.
- UNS-20 (after BUG-41, now closed) still open for track C.

Gotchas:
- Two unit branches built from the same base share commits (C24-LRU was cut from C24-FILE): the assembler must apply shared commits once.
- Rebasing DEVIATIONS.md can resurrect an old row next to its reworded copy (file_posix.102): devcheck catches it; drop the stale one.
- `git status` in MAIN fails on the upstream submodule ("bad object HEAD"); use --ignore-submodules.
- Gate workers in a fresh worktree copied $MAIN/upstream (no .git) into WT/upstream; untracked, leave it.
