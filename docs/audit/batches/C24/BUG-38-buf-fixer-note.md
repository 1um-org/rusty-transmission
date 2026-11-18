# BUG-38 (DISKIO-B13), tr_buffer part: fixer note

Changed: `tr_buffer.rs`, `handshake.rs`, `tests/{announcer_udp_test,handshake_test,bug38_regress}.rs`.

- `BufferReader<V>` gains required `as_slice()`; `BufferWriter<V>` gains required `reserve_slice(n)`. `StackBuffer` implements both with checked slice indexing (no `unsafe` in `data`, `end`, `reserve_space`, `AsRef<[u8]>`).
- New blanket extension traits `BufferReaderBytes` (`starts_with`, `to_slice`, `to_uint8/16/32/64`, `to_socket`) and `BufferWriterBytes` (`add_slice`, `add__2`, `push_back(u8)`, `add_uint*`, `add_port`, `add_address`, `add_socket`) for any `u8` reader/writer, `?Sized`. Used instead of `where Self: BufferReader<u8>` because that makes the generic trait dyn-incompatible (callers use `dyn BufferReader<u8>`). Picked up by the existing `use crate::tr_buffer::*`.
- `to_buf` is now `unsafe fn` (all callers were already in unsafe contexts). `to_string_view` stays in the generic trait, asserts `size_of::<V>() == 1`, one `unsafe` with SAFETY.
- `starts_with` no longer reads `n` values of `value_type` from a byte source (safe, u8 only). `push_back` takes `u8` (was any one-byte type, read through a pointer).
- `handshake.rs` and the tests moved to `add_slice`, `to_slice`, `reserve_slice`, `as_slice`.
- Unsafe: tr_buffer.rs 17 -> 8, handshake.rs 45 -> 44 (count-unsafe.sh, TOTAL 3713 -> 3702).
- GR: `bug38_stackbuffer_slice_api_roundtrip` (type-level: does not compile on the parent; before log is that compile error).

DEV-worthy: new API surface (extension traits, `reserve_slice`, `as_slice`), `push_back(u8)`, `to_buf` unsafe. Existing DEV rows tr_buffer.001-.004 and handshake.153 (text mentions raw `add`) may need text/line touch-ups; devcheck reports 0 findings as is.

DEFERRED (wide files, must keep compiling unchanged):
- `BufferWriter::add(*const c_void, len)` is still a safe fn taking a raw pointer: announcer_udp.rs:1267 (`buf.add(payload ...)`), announcer_udp.rs:1512 (`buf.add(msg ...)`), peer_msgs.rs:2288 and :2300 (`buffer.add(self.as_ptr() ...)`) call it outside unsafe; move them to `add_slice`, then make `add` `unsafe fn`.
- `to_buf` raw callers: peer_msgs.rs:3895, :3917; webseed.rs:979 -> `to_slice`.
- `add` raw callers: webseed.rs:1119; peer_io.rs:2180, :2299 -> `add_slice`.
- `reserve_space` raw callers: peer_io.rs:1890; peer_msgs.rs:4140-4145 -> `reserve_slice`.
- `data()` raw callers: announcer_udp.rs:569,576,977,1208,1270; peer_socket.rs:436; peer_msgs.rs:3492 -> `as_slice()`.
- peer_io.rs:276 `write<T>` over `dyn BufferReader<T>` keeps the generic `to_string_view` (asserts one-byte T); make it `u8` when peer_io moves.
