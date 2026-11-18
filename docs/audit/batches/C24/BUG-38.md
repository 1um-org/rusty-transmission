# BUG-38 (DISKIO-B13), tr_buffer part

## What changed
- `tr_buffer.rs`: `BufferReader<V>` gains required `as_slice()`; `BufferWriter<V>` gains required `reserve_slice(n)`. `StackBuffer` implements both with checked slice indexing. New blanket extension traits `BufferReaderBytes` (`starts_with`, `to_slice`, `to_uint8/16/32/64`, `to_socket`) and `BufferWriterBytes` (`add_slice`, `add__2`, `push_back(u8)`, `add_uint*`, `add_port`, `add_address`, `add_socket`) for any `u8` reader/writer. `to_buf` is now `unsafe fn`. `to_string_view` asserts one-byte values. `reserve_space` compacts with `copy_within` (DEV tr_buffer.004).
- `handshake.rs`: the four `build_handshake_message` adds and the other buffer calls use `add_slice`, `to_slice`, `reserve_slice`, `as_slice`.
- Tests: `tests/bug38_regress.rs` (new GR), `tests/handshake_test.rs`, `tests/announcer_udp_test.rs` (API adaptation only, same assertions).

## Rows
- DEV tr_buffer.001, .003, .004: line refs moved to the new code (832, 868, 769). Text unchanged.
- DEV tr_buffer.002: line 513; text now names the BufferReaderBytes extension trait.
- DEV handshake.153: lines 1987, 1990, 1993, 1996; text now says the calls use `add_slice` (safe, u8 writers).
- No new DEV row. The API surface change (`push_back(u8)`, `to_buf` unsafe, extension traits) is type-level; runtime behaviour for every existing caller is unchanged. `to_string_view` assert is unreachable for the only instantiation (u8). Logged in D-3001.
- LEDGER.csv: note on the tr_buffer.rs row.

## Tests
- GR `bug38_stackbuffer_slice_api_roundtrip` (tests/bug38_regress.rs): type-level, does not compile before the fix. Logs: `ci-logs/gr-C24-BUG-38-before.log` (compile error), `ci-logs/gr-C24-BUG-38-after.log`.
- `buffer_test`, `handshake_test`, `bug38` filters: see the test result line in the report and `ci-logs/devcheck-C24-BUG-38.log`.

## Unsafe count (scripts/count-unsafe.sh)
- tr_buffer.rs 17 -> 8; handshake.rs 45 -> 44; TOTAL 3713 -> 3702.

## DEFERRED (wide files, must keep compiling unchanged; not touched in this unit)
- `BufferWriter::add(*const c_void, len)` is still a safe fn taking a raw pointer: announcer_udp.rs:1267 (`buf.add(payload ...)`), announcer_udp.rs:1512 (`buf.add(msg ...)`), peer_msgs.rs:2288 and :2300 (`buffer.add(self.as_ptr() ...)`) call it outside unsafe; move them to `add_slice`, then make `add` `unsafe fn`.
- `to_buf` raw callers: peer_msgs.rs:3895, :3917; webseed.rs:979 -> `to_slice`.
- `add` raw callers: webseed.rs:1119; peer_io.rs:2180, :2299 -> `add_slice`.
- `reserve_space` raw callers: peer_io.rs:1890; peer_msgs.rs:4140-4145 -> `reserve_slice`.
- `data()` raw callers: announcer_udp.rs:569,576,977,1208,1270; peer_socket.rs:436; peer_msgs.rs:3492 -> `as_slice()`.
- peer_io.rs:276 `write<T>` over `dyn BufferReader<T>` keeps the generic `to_string_view` (asserts one-byte T); make it `u8` when peer_io moves.
