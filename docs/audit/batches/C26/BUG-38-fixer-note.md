# BUG-38 deferred hunks, fixer note (C26-PEER, D-3222)

Done for every caller outside peer_msgs.rs. peer_msgs.rs (BUG-31) is untouched.

## Changed
- verify.rs: positioned read uses `tr_sys_file_read_at_slice(fd, &mut buffer[..bytes_this_pass], ...)`. The raw `tr_sys_file_read_at` is removed from file_posix.rs and from the `file.rs` re-export. `tests/bug36_regress.rs::bug36_read_at_eof_sets_error` calls the slice form (same assertions).
- peer_io.rs: `write` takes `&mut dyn BufferReader<u8>` and reads `as_slice()` (was generic T with `to_string_view`); encrypt path uses `outbuf_.reserve_slice` (one unsafe less); the two `inbuf_.add(ptr, len)` callers use `add_slice`. handshake.rs (outside every list, forced by the compiler): two explicit `write::<u8>` turbofish dropped (4 lines).
- webseed.rs: `to_buf` -> `to_slice(block_buf.as_mut_slice())`, `add` -> `add_slice(body)`.
- announcer_udp.rs: `data()/size()` -> `as_slice()`, the two `add(ptr, len)` -> `add_slice(slice_from_raw_parts(..))` under a SAFETY line (the raw pointer still arrives through `maybe_send_request` and `handle_message`; `sendto` keeps its raw signature).
- peer_socket.rs: `data()` -> `as_slice().as_ptr()` for `utp_write`.

## BUG-31-held remainder (unchanged on purpose)
`BufferWriter::add`, `reserve_space`, `BufferReader::data`, `to_buf` stay as they are (safe `add`/`reserve_space`/`data`, existing `unsafe fn to_buf`): their last callers are in peer_msgs.rs (2288, 2300, 3492, 3895, 3917, 4140-4145). Make `add` an `unsafe fn` and drop the raw API when BUG-31 has moved those. Also deferred: `sendto`/`maybe_send_request`/`handle_message` raw pointer signatures (announcer_udp.rs, BUG-43b track B), and `tr_sys_file_open_temp` template (the two `CString::from_raw` pin tests in bug36_regress.rs are untouched: that API did not change).

## Evidence
- Regression: compile_fail doctest `file_posix::tr_sys_file_read_at_slice (line 1242) - compile fail` (type-level: `use file_posix::tr_sys_file_read_at` must not compile). Before (`ci-logs/gr-C26-BUG-38-before.log`, raw fn present): FAILED. After (`ci-logs/gr-C26-BUG-38-after.log`): ok. Plus behaviour tests `bug38b_regress::bug38b_read_at_slice_is_bounded_by_the_subslice` and `bug38b_slice_buffer_round_trip_matches_the_raw_paths` (pass before and after).
- Module tests pass: bandwidth, peer_io, webseed, announcer_udp, verify, timer, buffer, file (66), bug36, handshake, lpd. fmt, clippy -D warnings, line-check, devcheck (0 findings) clean.

## Unsafe counts (grep -c unsafe, HEAD -> now): peer_io.rs 61 -> 60, file_posix.rs 12 -> 11, announcer_udp.rs 119 -> 121 (+2: the unsafe that `add(ptr, len)` hid is now explicit at the two raw-pointer entry points), verify.rs 6, webseed.rs, peer_socket.rs, handshake.rs unchanged. TOTAL (count-unsafe.sh) 3619 at start of C26-PEER -> 3620 (BUG-43b +2 decl, BUG-38 net).

## Suggested rows
- DEV file_posix.109 note: raw `tr_sys_file_read_at` removed; DEV for peer_io `write` fixed to u8 (peer_io.* family).
- UPSTREAM_BUGS: none new.
