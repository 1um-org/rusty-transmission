# crates/libtransmission/src/tests/handshake_test.rs
lines: 1008 | unsafe: 56

## BUG?
- crates/libtransmission/src/tests/handshake_test.rs:268-274 — when send() fails, n is -1, so `len.wrapping_sub(n as usize)` grows len and `walk.add(n as usize)` is out-of-bounds pointer arithmetic; only the TR_ASSERT at line 269 guards it.
- crates/libtransmission/src/tests/handshake_test.rs:326,329,333 — a failed evutil_socketpair is only a non-fatal EXPECT, so the code continues with -1 descriptors into evutil_make_socket_nonblocking and tr_peer_socket at line 341 (same as upstream line 321).
- crates/libtransmission/src/tests/handshake_test.rs:446,512,517 — the handshake callback writes `*result__p` from the session thread while the test polls it through `res_p` with no synchronisation, and the waitFor result at line 512 is ignored (upstream UB-handshake_test-250).
- crates/libtransmission/src/tests/handshake_test.rs:605 — the mediator maps `UbuntuTorrent.info_hash` to the `TorrentWeAreSeeding` value, whose own info_hash differs; this mirrors upstream line 604, and the test passes only because lookups use the key.
- crates/libtransmission/src/tests/handshake_test.rs:218,221 — the copy length is guarded only by TR_ASSERT at line 218, so with asserts compiled out, copy_n at line 221 can write past private_key_.
- crates/libtransmission/src/tests/handshake_test.rs:902 — `size_of::<tr_sha1_digest_t>()` stands in for std::tuple_size_v, which matches only if the digest type is a bare 20-byte array.

## UNSAFE
- crates/libtransmission/src/tests/handshake_test.rs:267,707,803,884,940 — FFI-required — raw libc send/recv calls on the test socket.
- crates/libtransmission/src/tests/handshake_test.rs:323,357 — FFI-required — evutil_socketpair.
- crates/libtransmission/src/tests/handshake_test.rs:329,333,363,367 — FFI-required — evutil_make_socket_nonblocking on each socket of the pair.
- crates/libtransmission/src/tests/handshake_test.rs:325,359 — removable-with-refactor (std::io::Error::last_os_error() in place of tr_strerror(errno)) — only used to build the failure message.
- crates/libtransmission/src/tests/handshake_test.rs:161,341,343,377,379 — removable-with-refactor (pass a borrowed session, or store `&tr_session` in the mediator, instead of `*mut tr_session`) — the `top_bandwidth_` pointer given to tr_peerIo must stay raw because the peer io keeps it.
- crates/libtransmission/src/tests/handshake_test.rs:446,509,512,517,520,567,570,575,578,623,626,631,634,680,725,730,733,776,821,826,829,865,974,979,982 — removable-with-refactor (share an Arc<Mutex<Option<tr_handshake__Result>>> or a channel with the callback instead of the `res_p` raw pointer) — removes the aliasing described by UB-handshake_test-250.
- crates/libtransmission/src/tests/handshake_test.rs:533,589,647,651,746,750,836,995,999 — removable-with-refactor (a safe torrent_hash() accessor on the peer io wrapper) — each deref only reads the info hash.
- crates/libtransmission/src/tests/handshake_test.rs:186 — FFI-required — the trait's pad() signature takes a raw `*mut c_void` from the C handshake.
- crates/libtransmission/src/tests/handshake_test.rs:221 — removable-trivially (copy_from_slice after the length check at line 218, if private_key_ is a byte array) — the copy is a plain byte copy.
- crates/libtransmission/src/tests/handshake_test.rs:274 — removable-with-refactor (reslice `&bytes[sent..]` instead of raw `walk` pointer arithmetic) — the send call at line 267 stays FFI-required.
- crates/libtransmission/src/tests/handshake_test.rs:947 — removable-with-refactor (a safe readable-bytes accessor on StackBuffer instead of from_raw_parts) — the slice is only read for the needle search.

## RUSTIFY
- crates/libtransmission/src/tests/handshake_test.rs:235 — raw `*mut tr_session` field in the mediator mock; a borrowed session reference with a lifetime is the idiomatic form.
- crates/libtransmission/src/tests/handshake_test.rs:233 — `#[repr(C)]` on the mediator mock is unnecessary because the struct never crosses FFI.
- crates/libtransmission/src/tests/handshake_test.rs:186 — manual `for i in 0..10` byte-fill loop; a slice `fill(b' ')` is the idiomatic form.
- crates/libtransmission/src/tests/handshake_test.rs:256 — sendToClient walks a raw `*const u8` for send(); a slice-based loop over the remaining bytes is clearer.
- crates/libtransmission/src/tests/handshake_test.rs:394 — makePeerId copies bytes with a manual index while loop; `copy_from_slice` or zip is the idiomatic form.
- crates/libtransmission/src/tests/handshake_test.rs:442 — the result is delivered through a raw `*mut Option<..>` into the caller's local; a shared Arc<Mutex<..>> or a channel is the idiomatic form.
- crates/libtransmission/src/tests/handshake_test.rs:938 — StackBuffer reserve_space/commit_space is a C-style protocol around recv; reading into a plain slice is simpler.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/handshake_test.rs:320,354 — createIncomingIo and createOutgoingIo repeat the same socketpair and nonblocking setup (lines 320-334 and 354-368); one helper returning the pair removes the copy.
- crates/libtransmission/src/tests/handshake_test.rs:509,567,623,680,776,865 — startHandshake is called six times with the same unsafe reborrow, and the `handshake` bindings are never read and only keep the box alive; a helper, or an explicit `_handshake` binding, says so.
- crates/libtransmission/src/tests/handshake_test.rs:705,801,882 — three near-identical recv-accumulate wait closures differ only in `>` versus `>=`; one parameterised helper covers them.
- crates/libtransmission/src/tests/handshake_test.rs:518,576,632,731,827,980 — the same has_value/take/ASSERT result-check block is repeated in six tests; a helper would remove the copies.
- crates/libtransmission/src/tests/handshake_test.rs:482,549,605,668,853 — `if !contains_key { insert }` emulates emplace on a map that each test builds fresh, so a plain `insert` suffices.
- crates/libtransmission/src/tests/handshake_test.rs:240,246 — the trait impl methods only forward to same-named inherent methods; the bodies could live directly in the trait impl.
- crates/libtransmission/src/tests/handshake_test.rs:500,608,614 — `&{ this.X.info_hash }` copies a field into a temporary only to take its address; `&this.X.info_hash` is enough.
- crates/libtransmission/src/tests/handshake_test.rs:652,751,1000 — the info hash is compared twice, once as digest and once as string; the string check repeats the digest check just above it (kept for upstream parity).

## COMPLEXITY
- crates/libtransmission/src/tests/handshake_test.rs:934-953 — outgoingEncrypted wait closure: a while loop with two nested ifs and an `any` scan, about 4 branches at nesting depth 3.

## REWRITE?
no — the handshake tests are sound apart from the raw result-slot pointer, which can be replaced in place with a shared Arc<Mutex> without changing the test flow.
