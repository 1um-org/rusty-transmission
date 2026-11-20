# A85 RS-03 peer-wire: fixer note (worker 83-2)

Base 90ef7f0e. No behaviour change intended. Files: bandwidth, peer_io, peer_msgs, peer_mse, peer_socket (peer_common untouched), tests/rs03_peer_wire_golden.rs (new), tests/mod.rs (one line: `pub mod rs03_peer_wire_golden;`).

## Golden tests first
`src/tests/rs03_peer_wire_golden.rs`, 6 tests, run on the unchanged code (`ci-logs/gr-A85-RS03-before.log`, 6 passed) and after (`-after.log`, 6 passed): bandwidth defaults/setters/limits/speed history/per-pulse budget/cycle refusal, peer_mse DH public key and secret and RC4 stream bytes (hex captured on the unchanged code), peer_io read_uint8/16/32/read_bytes/drain and the four ReadState values through the can_read loop (TCP io over a socket pair). parse_ltep_handshake and read_piece_data are pinned by the existing rw13a/rw13b/bug04/bug38 tests of peer_msgs_test.rs (ltep handshake keys e, m/ut_pex/ut_metadata/ut_holepunch, metadata_size, upload_only, p, yourip, reqq, ipv4/ipv6; piece data errors and blocks), which pass before and after.
Module tests before/after (filters peer_io peer_msgs bandwidth peer_mse peer_socket p6_ rw13 bug04 bug38 rs03_): 110 passed / 110 passed (`rs03-A85-RS03-modules-{before,after}.log`). Also handshake, bug08, serializer filters after: 56 passed. fmt --check rc 0, `clippy --workspace --all-targets -D warnings` rc 0, `cargo check --workspace --all-targets` clean (logs `fmt-`, `clippy-A85-RS03.log`).

## Changes
- bandwidth: `Node::with_band(dir, f)` (one place for the band lock) replaces 9 `band_.lock().unwrap()[dir.0 as usize]` sites; `set_if_changed` for the three setters; `#[derive(Default)]` for `tr_bandwidth_limits` and `RateControl` (`new()` calls it; Band keeps its by-hand Default because honor_parent_limits_ is true); unused private `parent()` removed; std `min` in `clamp` (one band lock read per field instead of three), `allocate_bandwidth` priority and the bytes_left_ decrement; `allocate`'s flag-chain `'sw` block is a `match` returning which of high/normal/low the io joins (fall-through kept; DEV bandwidth.001 tag kept at the assert).
- peer_io: `ReadState` is a `#[repr(u8)]` enum (Now, Later, Break, Err; Default Now), the dead `_ =>` arm of can_read_wrapper removed; `poll_event(event, flag, enable, need_events)` is the one body of the four read/write enable/disable blocks (log text and order unchanged, DEV peer_io.113 kept); `read_u8/read_u16/read_u32 -> Option` (network order, `None` and nothing consumed when too short); `flush_outbuf_trigger_` is a `Box<dyn Timer>` (every TimerMaker, mocks included, returns Some) so the two unwraps are gone.
- peer_msgs: `dict_int` (Option) and `incoming_compact_addr` helpers in parse_ltep_handshake (8 out-param sites and the ipv4/ipv6 pair); `piece_data_out_of_range` and `is_unwanted_block` helpers in read_piece_data; `peer_request` derives PartialEq/Default and `tr_incoming` derives Default (hand impls removed, `operator_eq` kept, now `self == that`); empty ut_metadata Reject branch removed; std `min` for the two speed limits; `update_interest` documented as intentionally empty with the call kept (on_piece_completed); the message-length read uses `read_u32` (size is checked just above).
- peer_mse: `DH` loses Copy and Debug, `Filter` loses Debug (Copy kept, see rests); `init_stream_key` is the shared tail of encrypt_init/decrypt_init (digest, init, discard 1024); `export_bits` has a compile-time check that N is BITS/8, `import_bits` asserts the input is BITS/8 bytes (all callers pass exact sizes); duplicate imports and the unused `c_void` import removed (the explicit `use tr_arc4::tr_arc4` stays: the glob finds the module of the same name).
- peer_socket: `tr_peer_socket__Type` (unused newtype) is a real enum (None, Tcp, Utp; the old consts were TCP/UTP) with `tr_peer_socket__handle::socket_type()`. The handle enum and try_read/try_write Result were already done by UNS-09a.

## Behaviour notes (paths no test or caller reaches)
- read_uintN out-parameter wrappers (kept for handshake.rs) now leave `setme` untouched and consume nothing when the buffer is short; before, u16/u32 consumed the partial bytes and set a zero-padded value. All callers (handshake.rs 504-696, peer_msgs) check read_buffer_size() first.
- `clamp`: band fields read under one lock acquisition instead of up to three (the same value unless another thread changes the limit between the reads).

## Skipped (with reason and proposed home)
- `tr_preferred_transport` enum: serializer.rs uses `.0` (lines ~444, 535, 545) and `TR_NUM_PREFERRED_TRANSPORT.0`; session.rs matches the consts. Needs a ripple in serializer.rs (3 lines) and session.rs; home: the COORD ripple or RS-05 session (after RS-03).
- Boxed closures for the can_read/did_write/got_error triple (`set_callbacks`): callers are handshake.rs (track C) and peer_msgs; the signature change needs handshake.rs. Home: after track C releases handshake.rs (the RW-12/R3 handshake rewrite), as one unit with it.
- `read_handshake` (handshake.rs, held by track C): rest. Also the read_uintN callers in handshake.rs should move to `read_u16/read_u32`, after which the out-parameter wrappers go.
- `Filter` Copy: tests/bug08_regress.rs lines 57 and 70 copy a keyed Filter (`let mut f2 = f1;`); with `f1.clone()` there Copy can be dropped. File not in this unit's list; home: COORD ripple.
- `&'static str` log names / `b"...".to_vec()` in logs: the log macros (`tr_logAddTrace!` and `myLogMacro!`) take `Vec<u8>`; fixing the call sites needs the macro in log.rs to accept `&[u8]`/`&str`. Home: a log.rs unit (RS-xx owning log.rs).
- try_read/try_write retry helper: already one shared `can_retry_from_error`; `reslen` already gone; error-name lookup already one helper (`utp_error_name`).
- `update_interest`: kept as an empty hook by decision (comment added); `new_move` of tr_peer_socket and other dead code: left for the dead-code unit.
- Unchanged by decision: `wrapping_sub` in `is_message_length_correct` (Piece, `len - 9`): a message shorter than 9 bytes relies on the wrap to be rejected; `saturating_sub` would accept it. Not changed.
- Not done (size): per-id handler split of `process_peer_message`, one `impl` per type merge, `send_metadata_msg`/pex IPv4-IPv6 pair helpers, `set_seed_from_have`/`read_peer_request` helpers, UTP trampoline wrapper; homes: RS-03b follow-up (peer_msgs R4 stage 2).

## Existing tests changed
None. No test removed, no assertion touched. `tests/mod.rs` gets one new `pub mod` line.

## Unsafe (scripts/count-unsafe.sh, production, before -> after)
peer_io 45 -> 42 (3 removed: the four event_add/event_del blocks became one `unsafe` in `poll_event`; none moved), peer_msgs 37 -> 37, bandwidth 4 -> 4, peer_socket 2 -> 2, peer_mse 0 -> 0. TOTAL 1755 -> 1752 (script total includes the baseline's test sites); no offenders (`SAFETY` check rc 0). `//|` and `//@` lines: `git diff 90ef7f0e | grep '^[-+] *//[|@]'` is empty.

## Record row proposals
- DEVIATIONS: none new; tags kept: bandwidth.001 (moved to the match default arm), peer_io.113 (now in `poll_event`), peer_msgs.468/469/470/472/474, peer_mse.003/004 (inside `wi`).
- DECISIONS: RS-03 partial: enum ReadState and peer_socket Type done, tr_preferred_transport/closures/log names homed (see Skipped).
- LEDGER: none.
