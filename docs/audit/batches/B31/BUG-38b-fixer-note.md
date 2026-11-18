# BUG-38b (B31-BW): raw tr_buffer API removed

Status: done. Follows C24/C26 BUG-38 (D-3222 deferred the raw entries).

## What changed
- `tr_buffer.rs`: removed `BufferReader::data/begin/end/to_buf` (raw pointer reads and copy-out), `BufferWriter::reserve_space` and the raw `BufferWriter::add(ptr, len)`, and `StackBuffer::data`. `StackBuffer::reserve_space` is now a private grow-only helper behind `reserve_slice` (no pointer returned). Slice API stays: `as_slice`, `add_slice`, `to_slice`, `reserve_slice`, `commit_space`. Mirror `//|` lines untouched (line-check OK). A compile_fail doctest on `BufferWriter` shows each removed entry is rejected, plus a passing positive control.
- Callers: peer_msgs (PM), peer_io.rs, handshake.rs, webseed.rs and announcer_udp.rs were already on the slice API (C26, PM commit a63c815a); the only remaining raw callers were `tests/announcer_udp_test.rs` (3x `buf.data()` -> `buf.as_slice().as_ptr()` for the raw-signature `handle_message`). handshake.rs, peer_io.rs, handshake_test.rs needed no edit.

## GR (type-level)
- Before (ci-logs/gr-B31-BUG-38b-before.log): three compile_fail doctests FAILED ("compiled successfully, but marked compile_fail").
- After (ci-logs/gr-B31-BUG-38b-after.log): 4 doctests ok (3 compile_fail + control); lib tests buffer/announcer_udp/handshake/peer_io/peer_msgs/webseed 58 passed; check, clippy -D warnings, fmt clean; line-check OK.

## Unsafe (grep -c unsafe, before -> after)
tr_buffer.rs 9 -> 5, tests/announcer_udp_test.rs 34 -> 34.

## Records
No behaviour change (API removal). DEV: none needed beyond a LEDGER/DECISIONS note. UPSTREAM_BUGS: no. DEFERRED: none; `to_buf` was removed (no callers left).
