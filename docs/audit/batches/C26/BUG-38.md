# BUG-38 (deferred hunks): slice APIs for the remaining callers, D-3222

Finding: DISKIO-B13 and BUF callers still used raw pointer/length entries (tr_sys_file_read_at, tr_buffer add(ptr, len), to_buf, data()). Fixer note: docs/audit/batches/C26/BUG-38-fixer-note.md (commit d7bd3dbd).

Changed:
- verify.rs: positioned read through tr_sys_file_read_at_slice; raw tr_sys_file_read_at removed from file_posix.rs and file.rs (DEV file_posix.114).
- peer_io.rs: write takes &mut dyn BufferReader<u8> (DEV peer_io.122); encrypt path uses reserve_slice; inbuf_ callers use add_slice.
- webseed.rs: to_slice and add_slice. announcer_udp.rs: as_slice and add_slice under SAFETY; sendto keeps its signature. peer_socket.rs: as_slice().as_ptr(). handshake.rs: two turbofish dropped (compiler-forced, outside every list).

Rows: DEVIATIONS file_posix.114, peer_io.122; LEDGER file-posix.cc note; DECISIONS D-3222.

Tests: compile_fail doctest file_posix::tr_sys_file_read_at_slice (line 1242) (type-level, before FAILED, after ok); tests::bug38b_regress::bug38b_read_at_slice_is_bounded_by_the_subslice and bug38b_slice_buffer_round_trip_matches_the_raw_paths (pass before and after). tests/bug36_regress.rs bug36_read_at_eof_sets_error moved to the slice form, same assertions. Logs: ci-logs/gr-C26-BUG-38-before.log, ci-logs/gr-C26-BUG-38-after.log. Module tests: bandwidth, peer_io, webseed, announcer_udp, verify, timer, buffer, file (66), bug36, handshake, lpd.

Unsafe (grep -c unsafe, HEAD -> now): peer_io.rs 61 -> 60; file_posix.rs 12 -> 11; announcer_udp.rs 119 -> 121 (two raw entries made explicit, accepted growth, PD-8 style); verify.rs, webseed.rs, peer_socket.rs, handshake.rs unchanged.

Deferred (BUG-31, peer_msgs.rs): BufferWriter::add, reserve_space, BufferReader::data and to_buf stay; make add an unsafe fn and drop the raw API once peer_msgs.rs moves off them (callers at peer_msgs.rs 2288, 2300, 3492, 3895, 3917, 4140-4145). sendto, maybe_send_request and handle_message raw signatures stay. tr_sys_file_open_temp template: the two CString::from_raw pin tests in bug36_regress.rs are untouched.
