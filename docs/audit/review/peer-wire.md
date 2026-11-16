# A02 peer-wire review

Modules: `peer_msgs`, `peer_io`, `peer_socket`, `handshake`, `peer_mse`, `bandwidth`, `tests/handshake_test`, `tests/peer_msgs_test`. Paths below are relative to `crates/libtransmission/src/` unless stated otherwise.

## Summary

- **Confirmed bugs: 12.** 1 high, 3 medium, 8 low.
  - New in this review: PW-B1 to PW-B9.
  - Already in the ledger and re-verified here: PW-B10 (UB-handshake-101/102), PW-B11 (UB-bandwidth-001/002), PW-B12 (UB-handshake_test-250). `ledger-bugs.md` also lists the UB-peer_io-001 residual tail (uTP request timeout and queue depth under a limit) for this area. That item is not repeated here.
  - Upstream-inherited: 8 (PW-B1, B2, B5 to B8, B10, B12). Port-specific: PW-B3, B4, B9, B11. B11 has one upstream-inherited part and one port part.
- **Rejected haiku claims: 31.**
- **Unsafe, current count.** Production files have 192 `unsafe {}` blocks and 34 `unsafe fn`, so 226 sites:
  - `peer_msgs`: 87 + 12
  - `peer_io`: 49 + 8
  - `handshake`: 34 + 14
  - `peer_socket`: 14
  - `bandwidth`: 7
  - `peer_mse`: 1

  Tests have 63 blocks: `handshake_test` 56, `peer_msgs_test` 7.
- **Unsafe, estimated removable.** About 170 of the 226 production sites:
  - About 75 go with local refactors.
  - About 95 go with the R1 to R4 rewrites and the ownership changes in A01, A03 and A04.
  - About 30 must stay. They are FFI: libevent `event_*`, the libutp calls and their `extern "C"` trampolines, and the `void*` context for `set_callbacks`.
  - In tests, about 45 of 63 can go.
- **Rewrite candidates: 4.**
  - R1: the `bandwidth` tree.
  - R2: the `peer_socket` handle.
  - R3: the `handshake` state machine.
  - R4: the re-entrancy model in `peer_msgs` (an event queue). R4 is staged.

## Confirmed bugs

| id | sev | where | what | fix sketch | regression test | upstream-inherited |
|---|---|---|---|---|---|---|
| PW-B1 | high | `peer_msgs.rs:3368-3384`; `bitfield.rs:843-858`, `608-627` | **Remote memory blow-up on magnet torrents.** The Have handler checks the range only `if has_metainfo()`. Before the metadata arrives, `have_` has `bit_count_ == 0`, so `test()` is false and `set(ui32)` reaches `ensure_bits_alloced(ui32+1)`. A single 9-byte `Have(0xFFFFFFFE)` makes us allocate and zero-fill about 512 MiB, and every peer can do this. The same handler also pushes `true_count_` above `bit_count_`. | When there is no metainfo, ignore a Have whose index is at or above a cap. One option: `MaxPiecesWithoutMetainfo`, or the largest index a Bitfield of the largest accepted size could carry (see PW-B2). The other option: record pending Haves in a small set and replay them once the metainfo arrives. Either way, never grow `have_` without a bound. | A unit test drives `process_peer_message(Have, 0xFFFFFFF0)` on a peer of a `NoFiles`/magnet torrent. Assert that `have_` allocates no more than the cap, that the peer is not disconnected, and that Haves within the cap are still recorded. | y |
| PW-B2 | medium | `peer_msgs.rs:3966-3990` (length read), `4023-4031` (payload buffering); length checked only at `3266` | **Unbounded message buffering.** `can_read` accepts any 32-bit length prefix. It then accumulates the whole payload in `incoming_.payload` (a `StackBuffer` that grows without limit). `is_message_length_correct` runs only once the message is complete. A peer can make us buffer up to 4 GiB per connection, at its own send rate. | As soon as the length and id are known, reject `message_len` above a per-id maximum. Fixed-size ids use `is_message_length_correct`. Piece uses 9 + BlockSize. Bitfield uses `1 + ceil(piece_count/8)` with metainfo, or the cap from PW-B1 without it. LTEP uses a fixed ceiling (for example 1 MiB) and unknown ids use the same ceiling. On violation, publish `GotError(EMSGSIZE)` and return `Err`. | Feed a length prefix of 0x7FFFFFFF followed by 1 MiB of junk. Expect `ReadState::Err` before more than the cap is buffered. Run the swarm differential tests (`ci-logs/swarm-*`) to show that real traffic is unchanged. | y |
| PW-B3 | medium | `bandwidth.rs:504-523`, `764-798` (`set_parent` stores `new_parent as *mut` and `self as *mut`), `836-848`, `1042`, `1090`. Callers: `torrent.rs:4684`, `6495`, `6505`, `session.rs:7146`, `peer_io.rs:904`, `webseed.rs:457`. | **Aliasing UB in the bandwidth tree.** `parent_` and `children_` are raw pointers derived from short-lived `&mut` borrows. The owners later take fresh `&mut` borrows of the same nodes, for example `&mut session.top_bandwidth_` on every pulse, or `&mut tr_torrent`. Under Stacked Borrows those fresh borrows invalidate the stored tags, so the later derefs in `parent_ref`, `parent_mut` and the child loop are UB. `p6_bandwidth_tests` (1144-1194) runs exactly this sequence. Second, latent problem: nothing pins a node. C++ deletes the move constructor (`bandwidth.h:163-169`). In Rust, `*tr_bandwidth::new(..)` moves out of the `Box` (`torrent.rs:392`, `session.rs:8080`). That is harmless today only because those nodes are unparented when they move. | Rewrite R1: an `Arc` node tree with `Weak` links. That removes all raw links and makes a node's address irrelevant. | Run `cargo miri test p6_bandwidth_tests`. It fails today and must pass after the fix. Add a test that moves a parented owner and checks that the links stay valid. | n |
| PW-B4 | medium | `peer_mse.rs:146-150`, `169-173`, `189-212`; `peer_io.rs:1876-1891` (`write_bytes`), `1922-1963` (`read_bytes`), `2131` (`utp_init`); `handshake.rs:161` (`tr_handshake_mediator::pad`) and its implementation at `peer_mgr.rs:1543-1549`; `peer_msgs.rs:1921-1924` and `peer_common.rs:566` (`tr_peer__virtual::request_blocks`) | **Unsound safe API.** These functions are safe `fn`s, yet they take raw pointers plus a length and read or write through them, so safe code can cause out-of-bounds access. In `Filter::process`: `copy_nonoverlapping` is UB if the two buffers partly overlap, and `arc4.process` treats an element count of any `T` as a byte count (`:203`). `read_bytes`/`write_bytes` take `*c_void`. `request_blocks` walks a caller-supplied span pointer. Today every caller passes correct `u8` buffers, so no wrong output was observed, but the type system enforces none of it. | Change the signatures to slices: `Filter::encrypt/decrypt(&mut self, input: &[u8], out: &mut [u8])` plus an in-place variant and `skip(n)`; `write_bytes(&[u8], bool)`; `read_bytes(&mut [u8])` plus `drain(n)` for the null-target case; `pad(&self, &mut [u8]) -> usize`; `request_blocks(&mut self, &[tr_block_span_t])`. Make `utp_init` an `unsafe fn` with a `# Safety` section. Fix `tr_arc4::process` in A12 the same way. | The compiler enforces the new signatures. The existing handshake and peer_msgs tests and the MSE swarm runs (`swarm-*-p6-I1b.log`) show the behaviour is unchanged. | n |
| PW-B5 | low | `peer_msgs.rs:3175` | `piece * MetadataPieceSize` is plain `i64` arithmetic on the peer-supplied `piece`. A Data message with `piece ≥ 2^49` panics in debug builds (overflow check) and wraps in release. Release is harmless today only because `set_metadata_piece` rejects the index (`torrent_magnet.rs:646`). In upstream this is signed-overflow UB. | Check `piece >= 0` first, then `piece.checked_mul(MetadataPieceSize).and_then(\|b\| b.checked_add(piece_len)).is_some_and(\|e\| e <= total_size)`. | Feed a ut_metadata Data dict with `piece = i64::MAX/2` in a debug test and expect no panic and no call to `set_metadata_piece`. | y |
| PW-B6 | low | `peer_msgs.rs:4470` (`is_valid_request`) | `req.offset.wrapping_add(req.length)` wraps in u32. With offset `0xFFFFC001` and length `0x4000`, the check is passed. On torrents more than 4 GiB past the piece, the err-5 check also passes. We then read and send bytes from outside the requested piece, possibly from a piece we do not have (`read_block` at the piece_loc of index and offset). | `u64::from(req.offset) + u64::from(req.length) > u64::from(piece_size)`. | `is_valid_request` with that pair on a torrent of 3 or more pieces returns false. | y |
| PW-B7 | low | `peer_msgs.rs:3060` (`p as u16`); `2915`, `2928` (`as u8`) | **Peer-supplied LTEP integers are narrowed silently.** `p = 65536` becomes `GotPort(0)`, and `p = 65536 + x` becomes the wrong port `x`. `ut_pex = 256` becomes 0, which disables PEX, and `257` becomes id 1, so we send PEX under a wrong extension id. | Accept `p` only in `1..=65535`. Accept an extension id only in `0..=255`, and treat anything else as absent. | An LTEP handshake with `p = 70000` and `ut_pex = 300` gives no GotPort and `ut_pex_id_ == 0`. | y |
| PW-B8 | low | `peer_msgs.rs:3654-3666` (FextReject), `3704-3720` (Piece); `block_info.rs:195-197` | The peer-supplied `index` goes into `piece_loc` without a `< piece_count` check, and `byte_loc` truncates the block number to u32. A forged index can therefore alias a real block. On FextReject, that unsets a block we did request from this peer and publishes `GotRejected` for it. The wishlist then re-requests the block, so the impact is limited. | Check `index < piece_count` (and the offset) before `piece_loc`, as the Have and Request paths do. If the index is out of range, ignore it on FextReject and return `Err` on Piece. | A FextReject whose index aliases an active request leaves that request active. | y |
| PW-B9 | low | `tests/handshake_test.rs:218-221`, `268-274`, `323-333`, `357-367` | The unsafe copies and pointer arithmetic in the test helpers are guarded only by `TR_ASSERT`. If `send` fails, `n = -1`, `len` grows and `walk.add(usize::MAX)` goes out of bounds. A `socketpair` failure is only `EXPECT`ed, so the test continues with fd -1. | Use `assert!`, `copy_from_slice`, slice re-slicing and `ASSERT` on `socketpair`. Better still, use `UnixStream::pair` (see Rustification). | Not needed beyond the existing tests, which must still pass. | y |
| PW-B10 | low | `handshake.rs:833-839`, `1374-1380` | UB-handshake-101/102 (`ledger-bugs.md` rows 30-31), re-verified. `read_buffer_size() as u16` wraps before the PadA/PadB maximum-length check. The size can be reached because `RcvBuf` is 256 KiB. | Compare the `usize` value before narrowing. | As in the ledger. | y |
| PW-B11 | low | `bandwidth.rs:603-604`, `776-779` | UB-bandwidth-001 (`wrapping_sub` window) and UB-bandwidth-002 (the set_parent cycle check only looks one level up), `ledger-bugs.md` rows 55-56, re-verified. The cycle check is debug-only. R1 should keep a full-chain walk. | As in the ledger. | As in the ledger. | y (001), n/a (002 is an assert) |
| PW-B12 | low | `tests/handshake_test.rs:444-446`, `509-520` and similar | UB-handshake_test-250 (`ledger-bugs.md` row 63), re-verified. The callback writes through a raw `res_p` pointer from the session thread while the test thread polls it, and the `waitFor` result is ignored. | `Arc<Mutex<Option<Result>>>`, `ASSERT` the waits, and clear the io callbacks before the handshake drops. | As in the ledger. | y |

## Unsafe removal

User order applied to every item: (1) std, (2) an established, stable crate, (3) port vs. adopt. Wire compatibility with the C++ reference is kept in every item, because none of them changes bytes on the wire.

1. **`peer_socket.rs:53`, `65`, `91`, `329`, `343`, `355`, `369`, `374`, `398`, `420`, `485`: 11 removable.**
   - Enabling refactor (R2): `enum Handle { None, Tcp(tr_socket_t), Utp(NonNull<UTPSocket>) }` with `Drop`. This removes `zeroed()` and every union read.
   - Choice: (1) std enum. No crate is needed.
   - Kept: `utp_set_userdata`, `utp_close` and `utp_write` (385, 388, 436), which are libutp FFI.
     - On libutp itself: (1) std has no uTP.
     - (2) There is no established, stable Rust crate. `utp` 0.7 is abandoned and has open correctness issues. `librqbit-utp` and the Ethereum `utp-rs` are young, and their congestion behaviour differs.
     - (3) Keep the C libutp, the upstream-tested reference, through `tr-libutp-sys`.
     - That decision belongs to A11/A15. Wire behaviour is libutp's.
2. **`peer_mse.rs:210`: 1 removable**, plus the soundness fix in PW-B4.
   - Refactor: slice-based `Filter`, so `copy_from_slice` replaces the raw copy.
   - Choice: (1) std.
   - Cross-area option for `tr_arc4` (A12): the RustCrypto `rc4` crate. It is (2): stable, `#![forbid(unsafe_code)]`, and widely used. RC4 output is deterministic, so wire compatibility holds.
   - DH big-integer math: `shim::wide` (A13). Option (2) is `crypto-bigint` `U768`, which is constant-time, NCC-audited and widely used. It would also remove any unsafe in the shim and make the private-key exponentiation constant-time. The results are identical by construction.
3. **`bandwidth.rs:518`, `523`, `836`, `848`, `890`, `948`, `1009`: 7 removable.**
   - Refactor: R1.
   - The peer-io derefs at 836, 948 and 1009 also need a safe borrow API on `shim::SharedPtr`, or `tr_peerIo::set_priority` through `Cell`. That depends on A13.
   - Choice: (1) std `Arc`, `Weak` and `Mutex`.
4. **`handshake.rs`: about 38 of 48 removable.** The sites are the raw `this` in `read_*` (400, 784, 945, 1023, 1077, 1118, 1271, 1325, 1407, 1464, 1579, 1611), the dispatch in `can_read` (1721-1825), the `on_error` body (1846), the mediator derefs (488, 576, 1212, 1308, 1504, 1955, 1974), the `peer_io_` derefs (414, 752, 1305, 2123), the `outbuf` walk (485-494) and `x_or` (881).
   - Refactor: R3.
   - `shim::cstr_to_sv` at 1298 becomes `CStr::from_bytes_until_nul`, which is (1) std.
   - Kept: `set_callbacks` with the `void*` context (2265, 2275), the timer trampoline (2269) unless it captures a `Weak`, and the `Box::into_raw` at 2306.
5. **`peer_io.rs`: about 28 of 57 removable.**
   - The session derefs (914, 949, 1030, 1072-1118, 1228-1254, 1446): take `&tr_session` once per function. This depends on A04's session ownership.
   - The post-construction `io.get()` derefs (957-993): build the object fully, with `weak_this` set through a `new_cyclic`-style constructor, before sharing it. This depends on `shim::SharedPtr` (A13).
   - The `read_bytes` walk (1942): PW-B4.
   - The libutp name table (2068, 2112): use `utp_error_code_names.get(errcode as usize)`. This is (1) std, with the array typed `[*const c_char; 3]` (`tr-libutp-sys`).
   - The `Box::into_raw` round trip (927, 930).
   - Kept, as FFI: `event_new`/`event_add`/`event_del` (1152, 1155, 1700-1777), the libutp registration calls and their trampolines (2136-2239), `utp_create_socket`/`utp_connect`/`utp_set_userdata` (1046, 1053, 1164) and `utp_read_drained` (1626).
   - The raw `this` receivers (1272, 1332, 1432, 1547, 1827, 2007, 2064) stay until the callbacks are closures that return an outcome. Same approach as R3, done after R4.
6. **`peer_msgs.rs`: about 30 removable locally, about 55 more with R4.**
   - Local:
     - Spans as a slice (1348-1396).
     - `to_compact`/`from_compact` over `&[u8]` and `Vec<u8>` (2589, 2631, 2706-2733, 2780-2783, 3026-3097).
     - `tr_variantDictAddDict`/`FindDict` returning references (2819, 2828, 2905). This depends on A08.
     - `CStr::from_bytes_until_nul` (4671), using std.
     - `&buf[..len]` (4423).
     - The pex timer capturing `weak_this` (2347-2349).
     - The `Rc::new_cyclic`-style constructor (1043, 1073, 3912, 4718).
     - Redundant nested `unsafe` (4149-4152).
   - With R4: the raw receivers and `tor_`/`io_`/`peer_info`/`session` derefs at 1214, 1333, 1757, 2321, 2384-3225, 3704-4234 and so on. Funnel accessors (`tor()`, `io()`) alone only concentrate the unsafe and do not remove it. Real removal needs `tor_` to have an owner-guaranteed lifetime (A01/A03) and `peer_info` behind `RefCell` (A01).
7. **Tests: about 45 of 63 removable.**
   - `handshake_test.rs`: use `UnixStream::pair` for the test's end of the socket (std). Only the fd handed to `tr_peer_socket` needs `into_raw_fd`. Deliver results through `Arc<Mutex<..>>` and use a safe `torrent_hash()` accessor.
   - `peer_msgs_test.rs:41-118`: `UnixStream::pair` plus `read_exact`.
   - All of this is (1) std.

## Rewrite candidates

1. **R1, `bandwidth.rs` (tree).**
   - Why rewrite instead of patching: every unsafe site and PW-B3 come from the raw-pointer back-links. Patching keeps the aliasing model.
   - Target: `struct tr_bandwidth { band: Mutex<[Band; 2]>, parent: Mutex<Weak<tr_bandwidth>>, children: Mutex<Vec<Weak<tr_bandwidth>>>, peer: WeakPtr<tr_peerIo>, priority: AtomicI8 }`. Owners hold `Arc<tr_bandwidth>`. `set_parent(self: &Arc<Self>, Option<&Arc<Self>>)` walks the whole chain for the cycle check (PW-B11). `Drop` removes dead `Weak`s from the parent. `allocate` gathers the live children with `Weak::upgrade`.
   - The `Mutex` is kept because the daemon main thread reads the top speed (DEV bandwidth.006).
   - Risk: low to medium. Owners in session, torrent, peer_io and webseed change their field types.
   - What keeps behaviour identical: `p6_bandwidth_tests`, `SessionTest_p6BandwidthGroupLimitsSurviveRestart`, the u8 speed swarm tests (`swarm-u8-speed-{up,down}`), and Miri on the tree tests.
2. **R2, `peer_socket.rs` (handle).**
   - Why: the union plus `u8` tag, `zeroed()` placeholders and hand-written moves account for 11 of the 14 unsafe sites.
   - Target: a `Handle` enum (see Unsafe removal item 1). `Drop` closes the handle. A plain Rust move replaces `operator_move_assign`, and `peer_io.rs:1143` becomes `self.socket_ = socket_in`. `try_read`/`try_write` return `Result<usize, tr_error>`.
   - Risk: low.
   - Kept identical by: `handshake_test`, `peer_msgs_test`, and the tcp and uTP swarm tests.
3. **R3, `handshake.rs` (state machine).**
   - Why: 48 unsafe sites exist only so that no `&mut` is live when `fire_done` may free the handshake (D-075(e)).
   - Target: `fn step(&mut self, io: &mut tr_peerIo, mediator: &dyn Mediator) -> Step`, where `Step` is `Read(ReadState)`, `Done(bool)` or `Retry`. A typed `State` enum replaces the u8 newtype. The `extern` trampoline `can_read` is the only place with a raw pointer: it borrows, steps, drops the borrow, then fires `on_done` once.
   - `on_error` gets the same shape.
   - The DH pool and the mediator become an owned or borrowed handle.
   - Risk: medium, because of callback ordering against peer_mgr.
   - Kept identical by: the 11 `HandshakeTest` cases, the MSE and plaintext swarm runs in both directions, and `tracker-smoke-utp`.
4. **R4, `peer_msgs.rs` (re-entrancy model). Staged.**
   - Why: 99 unsafe sites. Raw `this` receivers run through every handler because `publish` re-enters peer_mgr (D-088/D-089). The 170-line variadic `protocol_send_message` emulation (1993-2232) adds bulk.
   - Target: handlers take `&mut self` and push `tr_peer_event`s into a local `SmallVec`. The trampoline (`can_read`, `did_write`, the timers) publishes them after the borrow ends while holding `keep_alive`. Messages are built as byte vectors by a typed `enum BtMsg` writer. A `#[repr(u8)] enum` with `TryFrom<u8>` replaces the message-id constants.
   - Stage 1: the writer and the ids, with no behaviour change.
   - Stage 2: the event queue, for events whose handlers do not read state the emitting handler mutates afterwards. `GotBitfield` publishes `&have_` and must be re-checked.
   - Risk: medium to high.
   - Kept identical by: the swarm differential suite (`swarm-*`, `swarm-p4-*`), `peer_msgs_test`, the peer_mgr tests, and a trace-log diff of the event order over a recorded session.

## Rustification

- Integer-as-enum newtypes become real enums:
  - `ReadState`, `tr_preferred_transport` (`peer_io.rs:87-121`)
  - `tr_handshake__State`, `crypto_select_` (`handshake.rs:305-355`, `1652`, `2033-2095`)
  - `BtPeerMsgs`, `LtepMessageIds`, `MetadataMsgType` (`peer_msgs.rs:543`, `701-723`)
  - `tr_peer_socket__Type` (`peer_socket.rs:215-228`)
- C callback triples (fn pointer plus `*mut c_void`) between Rust modules become boxed `FnMut` closures: `peer_io.rs:129-134`, `688-694`, `736-739`; `peer_msgs.rs:77`, `1870-1871`. Only libevent and libutp keep `void*`.
- Out-params become return values:
  - `read_uint8/16/32`: return `Option<T>` when the buffer is short, instead of clamping silently (`peer_io.rs:1926`, `1972-1992`).
  - `tr_variantDictFindInt/Raw`: return `Option` (`peer_msgs.rs:2409-2453`, `2884-3112`, `3136-3144`).
  - `try_read`/`try_write`: return `Result` (`peer_socket.rs:406`, `471`).
- Replace `is_some()` followed by `unwrap()` with `if let` / `let else`: `peer_io.rs:608`, `1304`, `1480`, `1929-1956`; `handshake.rs:531-608`, `1505`, `1958`; `peer_msgs.rs:3965`, `4025`, `4125-4355`, `4595`.
- `flush_outbuf_trigger_: Option<Box<dyn Timer>>` (`peer_io.rs:735`) is always `Some`, because `EvTimerMaker::create` never returns `None`. Store `Box<dyn Timer>` and drop the unwraps at 988 and 1868.
- Use the std helpers: `Ord::min`, `saturating_sub` (`bandwidth.rs:808`, `1031`, `1080`; `peer_msgs.rs:4580-4599`), `sort_unstable()` (`peer_msgs.rs:4197`), `iter().position()` + `swap_remove` (`bandwidth.rs:720-727`), and `for` loops instead of `while` with `wrapping_add` (`handshake.rs:877-884`; `peer_msgs.rs:858`, `2494`, `2640`).
- Use `usize::try_from(..).unwrap_or(usize::MAX)` for the u64 to usize narrowing (`bandwidth.rs:822`, `peer_io.rs:873`). This is hardening only; there is no 32-bit target.
- `peer_mse`:
  - Drop `Copy` and `Debug` on `DH` and `Filter` (`peer_mse.rs:118-119`, `242-243`) so key material is never copied or printed implicitly. `zeroize` (2, RustCrypto, stable, widely used) on drop is optional.
  - Tie `export_bits`'s `N` to `BITS/8` with a const assert (`peer_mse.rs:368`).
  - Assert the length in `import_bits` (`peer_mse.rs:343`).
- `check_request_timeout` (`peer_msgs.rs:4195-4215`): collect the expired blocks first, then cancel them. This avoids index bookkeeping and keeps no `&mut self` live across `publish` through `self as *mut Self` (4209). The same applies to the `tr_peer__virtual` forwarders (1902-1930), which turn `&mut self` into raw receivers while the caller's `&mut` is live. That is acceptable under Stacked Borrows only if peer_mgr never reaches the peer through another path during the publish. It should be checked with Miri on the peer_mgr tests (A01).
- Use `&'static str` for the debug and trace names, and pass `&str` to the log macros instead of `b"..".to_vec()` (`peer_msgs.rs:584`, `4514-4545`; `handshake.rs:798-1058`; `peer_io.rs:1124`).

## Simplification (DRY/YAGNI/KISS, complexity)

- Merge the one-method-per-`impl` blocks into one `impl` per type: `bandwidth.rs` (about 50 blocks), `peer_io.rs:164-556` (about 45), `handshake.rs:201-351` and `1115-2235`, `peer_msgs.rs:107-331` and `1840-1848`, `peer_mse.rs:54-64`.
- `bandwidth.rs`:
  - One `band(dir)` helper for the repeated `self.band_.lock().unwrap()[dir.0 as usize]` (237-382, and four times in one statement at 1031).
  - One `set_if_changed` helper for the three setters (268-275, 326-333, 364-371).
  - `#[derive(Default)]` for `tr_bandwidth_limits`, `RateControl` and `Band` (68-76, 417-462).
  - Remove the `new__2` forwarder (146-150) and the unused private `parent()` (470-474).
  - Collapse `allocate` (922, about 12 branches) to a `match` on the priority enum.
- `peer_mse`:
  - One `process` path parameterised by direction for encrypt and decrypt (`peer_mse.rs:132-174`) and one `init` helper parameterised by label (473-504).
  - Remove the duplicate imports (31, 33-34, 292-296).
- `peer_io`:
  - One `set_event(dir, enabled)` helper for `event_enable` and `event_disable` (`peer_io.rs:1677-1782`).
  - One generic null-userdata wrapper for the four utp trampolines (2150-2229).
  - Look up the error name once (2068 and 2112).
  - One retryable-error helper shared by `try_read` and `try_write` (1366, 1582).
  - Remove the unused `reslen` (1889-1890).
- `peer_msgs`:
  - One helper for the IPv4/IPv6 pairs in `parse_ut_pex` (2404-2461), `send_ltep_handshake` (2692-2737), `parse_ltep_handshake` (3071-3100) and `send_ut_pex` added/dropped (2580-2636).
  - One `read_peer_request` helper (3422-3459, 3655-3658).
  - One `fext_or_err` helper (3536-3667).
  - One `set_seed_from_have` helper (3380-3622).
  - One `send_metadata_msg` helper (4129-4355).
  - One fulfil-loop helper (4262-4291).
  - `#[derive(PartialEq, Default)]` for `peer_request` and `tr_incoming` (765-919).
  - Remove the empty `Reject` arm (3162-3166).
  - The variadic emulation goes in R4 stage 1.
- `peer_msgs.rs:1466-1472`, `update_interest`: it is empty upstream as well (a TODO), and interest is recomputed by peer_mgr's periodic `update_interest` pulse (upstream `peer-mgr.cc:1955-2010`). Keep the hook, but document it as intentional, or implement it as `set_interested(isPeerInteresting(..))` (A01). Do not delete the call.
- Complexity hot spots, each above 10 branches:
  - `process_peer_message` (`peer_msgs.rs:3225`, about 35): split into one handler per message id after R4 stage 1.
  - `parse_ltep_handshake` (2847, about 22): split per key group.
  - `handshake::can_read` (1710, about 14): goes away with R3.
  - `read_handshake` (1118, about 12) and `read_piece_data` (3704, about 12): early-return helpers.
- Dead code, for the final dead-code unit:
  - `tr_peer_socket::new_move` (`peer_socket.rs:63-70`) has no caller anywhere. The other `new_move` hit is `tr_pathbuf`'s.
  - `tr_bandwidth::parent` (`bandwidth.rs:470`) has no caller.

## TEST-ONLY candidates

None among the production functions in this area. I grepped every `fn` in the six modules for references outside its own file and outside the `tests/` paths, plus same-file references before any `#[cfg(test)]`. The only hits were helpers inside `#[cfg(test)]` modules (`peer_io.rs:2258` `pulse_read_with_utp_socket`, `2312` `drop_last_ref_can_read`; `bandwidth.rs:1140` `byps`; `tests/peer_msgs_test.rs:38`). Those are test code themselves, not production functions. The `P6_UTP_READ_DRAINED_AFTER_PULSE` seam (`peer_io.rs:1621-1640`) is called from production `try_read`. The two functions with no caller at all are listed as dead code under Simplification.

## Rejected haiku claims

- `bandwidth.rs.md` BUG 3 (1061, 1090, Mutex held across the recursion): the child's and the parent's `band_` are different mutexes, and no code path locks parent then child. Speculative.
- `bandwidth.rs.md` BUG 4 (822, `as usize`) and `peer_io.rs.part1.md` BUG 1 (873): only 32-bit targets are affected, and no 32-bit target exists (docker and CI build amd64/arm64 only). Kept as Rustification hardening.
- `peer_socket.rs.md` DRY 285 ("the log macros are unused"): `tr_logAddErrorIo!` is used at `peer_io.rs:2045` and `2052`. The macros are exported, not file-local.
- `peer_mse.rs.md` BUG 3 (generic `T` byte count): every caller passes `u8`. Folded into PW-B4, not a separate defect.
- `peer_mse.rs.md` BUG 2 (overlap): no caller passes overlapping buffers (`peer_io.rs:1891`, `1934`, `1962`; `handshake.rs:964`). Folded into PW-B4.
- `peer_mse.rs.md` BUG 4/5 (`import_bits`/`export_bits` sizes): all call sites pass exact sizes (431, 457-458). Kept as Rustification.
- `peer_mse.rs.md` BUG 6 (`Debug`/`Copy` on key material): no `{:?}` formatting of `DH` or `Filter` exists in the code. Kept as Rustification hygiene.
- `peer_mse.rs.md` BUG 7 (no range check on the peer public key): MSE is obfuscation without authentication. A degenerate Y only weakens that peer's own stream, and a third party cannot force it without being the peer. Matches upstream and BEP-less MSE practice.
- `handshake.rs.part1.md` BUG 2 (`pad_len` trusted): the production mediator returns `tr_rand_int(maxlen)`, which is below `PadMax` (`peer_mgr.rs:1545`), and the test mock writes 10. The unsafe signature is part of PW-B4.
- `peer_io.rs.part1.md` BUG 2 (uTP socket leaked on `utp_connect` failure): for a non-null fresh socket, `utp_connect` returns -1 only if `conn` is null (`utp_internal.cpp:2728-2737`; a fresh socket is `CS_UNINITIALIZED`). A null `conn` comes from a null context, and then nothing was allocated (`:2575-2578`).
- `peer_io.rs.part1.md` BUG 3 (`get_socket[transport]` index): `to_preferred_transport` rejects every value at or above `TR_NUM_PREFERRED_TRANSPORT` (`serializer.rs:1536`, `1545`), and the default is `[UTP, TCP]`.
- `peer_io.rs.part1.md` BUG 4 (`write<T>` count vs. bytes): the only instantiations are byte buffers. Folded into PW-B4.
- `peer_io.rs.part1.md` BUG 5 (5x growth dropped): this is a capacity-growth policy, DEV peer_io.115, with no behavioural effect. Not a bug.
- `peer_io.rs.part2.md` BUG 1 (1313/1316 re-read after `did_write_`): the only `did_write_` implementation (`peer_msgs.rs:3909-3931`) publishes `SentPieceData` and updates stats. It never clears `outbuf_info_` (cleared only at 1194, in `clear()`). Not reachable. A `let Some(front) = .. else break` is still listed for robustness.
- `peer_io.rs.part2.md` BUG 2 (1868 unwrap): the timer is always `Some` (`timer_ev.rs:411-413`). See Rustification.
- `peer_io.rs.part2.md` BUG 3 (`read_bytes` clamps): every caller checks `read_buffer_size()` first (handshake `read_*`, `peer_msgs::can_read` 3974, 3985). Upstream has the same contract. An `Option` API is in Rustification.
- `peer_io.rs.part2.md` BUG 4 (1483 `used` wraps): `can_read_` implementations only consume `inbuf_`. Nothing appends to it inside the parser (`try_read` is the only producer). Identical to upstream `peer-io.cc:389`.
- `peer_io.rs.part2.md` BUG 5/6/7 (raw-pointer safe fns): confirmed as PW-B4, not separate items.
- `peer_io.rs.part2.md` BUG 8 (2068 `errcode` index): libutp passes only `UTP_ECONNREFUSED`, `UTP_ECONNRESET` and `UTP_ETIMEDOUT` (0 to 2). `.get()` is listed in Unsafe removal.
- `peer_io.rs.part2.md` BUG 9 (2168 `utp_read_drained` after close): `utp_close` never frees synchronously. Deletion happens later in `utp_check_timeouts`, and we are inside a libutp callback. Upstream does the same at `peer-io.cc:755`.
- `peer_msgs.rs.part1.md` BUG 1 (`myLogMacro!` evaluates its argument several times): every argument is a plain place expression (`self`, `(*this)`, `&*msgs`) with no side effects. Hygiene only.
- `peer_msgs.rs.part2.md` BUG 1 (`null.add(0)`): a zero offset on null is defined in Rust. The unsafe API is part of PW-B4.
- `peer_msgs.rs.part2.md` BUG 2 (wrapping offsets in `request_blocks`): bounded by the torrent geometry from validated metainfo.
- `peer_msgs.rs.part2.md` BUG 3 (`update_interest` empty): identical upstream TODO (`peer-msgs.cc:537-544`). Interest is recomputed by peer_mgr's pulse. See Simplification.
- `peer_msgs.rs.part2.md` BUG 4/6 (`as i32` in logs, `msg_len as u32`): piece, offset and length are all far below 2^31, and the message lengths are bounded.
- `peer_msgs.rs.part2.md` BUG 5 (pex timer raw `this`): the timer is owned by the object (`pex_timer_`) and dropped with it, and the object lives in a `SharedPtr` heap slot that never moves. Kept as an Unsafe removal item.
- `peer_msgs.rs.part3.md` BUG 3 (no `return` for a private torrent): a private torrent always has metainfo, so `metadata_download_` is `None` and Data is a no-op. `can_xfer_metadata()` is false (`peer_msgs.rs:1573`), so Request is answered with Reject, which is the intended outcome. Adding `return` would stop sending that Reject.
- `peer_msgs.rs.part3.md` BUG 5 (`let _ =` leaves `piece = -1`): `set_metadata_piece` rejects `piece < 0` (`torrent_magnet.rs:646`). The real overflow is PW-B5.
- `peer_msgs.rs.part4.md` BUG 1 (cache null path): `session.cache` is `Some` for as long as peers exist. Both paths rely on the same invariant, so this is inconsistent style, not a bug.
- `peer_msgs.rs.part4.md` BUG 2 (`it` reused after `cancel_block_request`): `cancel_block_request` (1214-1226) does not touch `request_timeouts_`, and the `SentCancel` handler does not request blocks.
- `peer_msgs.rs.part4.md` BUG 4 (4025 subtraction): a length of 0 returns at the keep-alive branch first (3980-3983).
- `peer_msgs.rs.part4.md` BUG 5 (partial entry left after `add_span` fails): `ReadState::Err` disconnects the peer and drops `incoming_`.
- `tests/handshake_test.rs.md` BUG 4 (605 hash mapping): copied verbatim from upstream test line 604. Lookups are keyed by hash, and the test asserts the handshake result, not the torrent identity.
- `tests/handshake_test.rs.md` BUG 6 (902 `size_of`): `tr_sha1_digest_t` is `[u8; 20]`, so `size_of` equals `tuple_size`.
- `tests/peer_msgs_test.rs.md` BUG 1/2/3 (frame bounds, EINTR, silent timeout): each case makes the test fail, by panic or by the value mismatch at 130. That is acceptable for a test. The `read_exact` rewrite is in Unsafe removal.

Accepted haiku claims that were merged: `peer_msgs.rs.part3.md` BUG 1 (PW-B7), BUG 2 (PW-B7), BUG 4 (PW-B5), BUG 6 (Have without metainfo, upgraded to high as PW-B1), BUG 7 (PW-B8); `peer_msgs.rs.part4.md` BUG 3 (PW-B6), BUG 6 (`bytes_written as u32`, rejected: one block is at most 16 KiB); `bandwidth.rs.md` BUG 1/2 (PW-B3), BUG 5 (PW-B11); `handshake` BUG items on 834/1375 (PW-B10); `tests/handshake_test.rs.md` BUG 1/2/5 (PW-B9), BUG 3 (PW-B12); `peer_mse.rs.md` BUG 1 (PW-B4). PW-B2 is new.

## Coverage

Finding files read, all under `docs/audit/files/crates/libtransmission/src/`:
- `bandwidth.rs.md`
- `peer_socket.rs.md`
- `peer_mse.rs.md`
- `handshake.rs.part1.md`
- `handshake.rs.part2.md`
- `peer_io.rs.part1.md`
- `peer_io.rs.part2.md`
- `peer_msgs.rs.part1.md`
- `peer_msgs.rs.part2.md`
- `peer_msgs.rs.part3.md`
- `peer_msgs.rs.part4.md`
- `tests/handshake_test.rs.md`
- `tests/peer_msgs_test.rs.md`

Also swept:
- `docs/audit/review/ledger-bugs.md`: area rows.
- `UPSTREAM_BUGS.md`: UB-bandwidth-001/002, UB-handshake-101/102, UB-handshake_test-250, UB-peer_io-001.
- `DEVIATIONS.md`: bandwidth.00x, peer_io.1xx, peer_socket.00x, peer_mse.00x, handshake.*, peer_msgs.*.
