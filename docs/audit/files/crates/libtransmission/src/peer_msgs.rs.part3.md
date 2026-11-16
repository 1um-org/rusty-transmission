# crates/libtransmission/src/peer_msgs.rs lines 2379-3697
lines: 1319 | unsafe: 31 (5 unsafe fn + 26 unsafe blocks)

## BUG?
- crates/libtransmission/src/peer_msgs.rs:2915,2928 — `ut_pex as u8` and `ut_metadata as u8` silently wrap peer-supplied ids above 255 (256 becomes 0, which disables the extension); same as the C++ `static_cast<uint8_t>`, but no range check.
- crates/libtransmission/src/peer_msgs.rs:3058,3060 — peer-supplied port `p` is checked only for `p > 0`, then `p as u16` truncates values above 65535 (65536 becomes port 0 in `GotPort`); the C++ narrows implicitly the same way.
- crates/libtransmission/src/peer_msgs.rs:3154-3156 — private-torrent branch logs "rejecting" but has no `return`, so ut_metadata Data and Request messages are still processed; faithfully copied from upstream lines 3150-3157.
- crates/libtransmission/src/peer_msgs.rs:3175 — `piece * 16384 + piece_len <= total_size` is i64 arithmetic on a peer-controlled `piece` (overflows for piece above about 5.6e14, panicking in debug and wrapping in release), and there is no `piece >= 0` lower bound here (the default `piece = -1` passes), unlike the Request branch at 3190; the negative index is only safe if `set_metadata_piece` rejects it.
- crates/libtransmission/src/peer_msgs.rs:3140-3144 — the three `tr_variantDictFindInt` results are discarded with `let _ =`, so a missing `piece` leaves the -1 default that then reaches line 3175.
- crates/libtransmission/src/peer_msgs.rs:3372,3377-3378 — Have range-checks `ui32` only when metainfo is present; without metainfo `have_.test(ui32)` and `have_.set(ui32)` get an unchecked index (bounds behavior of `tr_bitfield` not verified in this range).
- crates/libtransmission/src/peer_msgs.rs:3661-3662 — FextReject passes the peer-supplied `r.index` to `piece_loc` and then `active_requests.test(block)` with no check against piece count, unlike the Have path; possible out-of-range index.

## UNSAFE
- crates/libtransmission/src/peer_msgs.rs:2384,2473,2847,3122,3225 — removable-with-refactor (take `&mut self` and re-read peer state after each re-entrant peer-mgr/torrent call) — raw `*mut Self` receivers are deliberate per D-088/D-089 to avoid holding `&mut self` across re-entry, so this needs a re-entrancy audit before changing.
- crates/libtransmission/src/peer_msgs.rs:2388,2392,2668,3153,3178,3190 — removable-with-refactor (accessor returning `&tr_torrent` tied to the owner, or pass the torrent in) — `tor_` is a raw back-pointer whose lifetime is not expressed in the type.
- crates/libtransmission/src/peer_msgs.rs:2670,3227,3507 — removable-with-refactor (typed accessor for `io_` instead of raw deref of the `UnsafeCell`) — same back-pointer/UnsafeCell pattern.
- crates/libtransmission/src/peer_msgs.rs:2672,3505 — removable-with-refactor (safe session accessor) — session back-pointer deref.
- crates/libtransmission/src/peer_msgs.rs:3381,3404,3591,3622 — removable-with-refactor (`peer_info` accessor or a `set_seed` helper on the peer) — each site re-derives `&mut` from an `UnsafeCell` raw pointer just to call `set_seed`.
- crates/libtransmission/src/peer_msgs.rs:2819,2828 — removable-with-refactor (`tr_variantDictAddDict` returns `&mut tr_variant` rather than a raw pointer) — raw pointer into `val` re-dereferenced immediately.
- crates/libtransmission/src/peer_msgs.rs:2905 — removable-with-refactor (`tr_variantDictFindDict` returns `Option<&mut tr_variant>`) — raw out-param turned into a reference.
- crates/libtransmission/src/peer_msgs.rs:2706,2708,2731,2733 — removable-with-refactor (typed byte-view method on `tr_address`) — `addr_of!` on a union field plus `size_of_val` of the same field; the comments misattribute ownership.
- crates/libtransmission/src/peer_msgs.rs:2780,2783 — removable-with-refactor (`to_compact` returns the written slice or length) — out-pointer write plus `offset_from` to recover a length.
- crates/libtransmission/src/peer_msgs.rs:2589,2631 — removable-with-refactor (safe `to_compact(&[tr_pex], &mut Vec<u8>)` wrapper) — raw pointer plus length fed to a back-inserter.

## RUSTIFY
- crates/libtransmission/src/peer_msgs.rs:2409-2425,2441-2451,3068-3075,3089-3091 — raw out-params (`*const u8` plus `usize` filled by `tr_variantDictFindRaw`, with the "reset to null/0 when missing" fallback) should be `Option<&[u8]>`.
- crates/libtransmission/src/peer_msgs.rs:2430,2456,3026-3042,3079-3097 — `from_compact_ipv4`/`ipv6` take a raw pointer plus length; a `&[u8]` parameter removes the length-mismatch hazard (the match on `sv.len()` at 3040 already proves the length).
- crates/libtransmission/src/peer_msgs.rs:2494,2640 — manual `while i < NUM_TR_AF_INET_TYPES.0 { ...; i += 1 }` should be `for i in 0..NUM_TR_AF_INET_TYPES.0`.
- crates/libtransmission/src/peer_msgs.rs:2495,2570,2639 — labeled `'cont:` block with `break 'cont` emulates `continue`; a plain `continue` works in the `for` loop.
- crates/libtransmission/src/peer_msgs.rs:2597-2616 — manual index-walk fill of the `flags` buffer (`begin`/`walk`, with `let begin: usize = 0`) should be `tmpbuf.clear(); tmpbuf.extend(added.iter().map(|p| p.flags))`.
- crates/libtransmission/src/peer_msgs.rs:2796-2798 — `static LTEP_V: OnceLock<Vec<u8>>` built by concatenation; if `TR_NAME` and `USERAGENT_PREFIX` are string literals, `concat!` gives a `&'static str` with no lazy init.
- crates/libtransmission/src/peer_msgs.rs:2774-2787 — out-pointer `to_compact` into `[0u8; N]` plus `offset_from` to get a length; return a slice instead.
- crates/libtransmission/src/peer_msgs.rs:3173-3178 — consumed-byte count via pointer subtraction and `wrapping_add` to pass a raw pointer; `&tmp[consumed..]` is the idiomatic form.
- crates/libtransmission/src/peer_msgs.rs:3277,3374,3536,3564,3668,3695 — `(ReadState, 0)` tuple with a 0 placeholder (C++ `{ReadState::Err, {}}`) should be a `Result`/typed error payload.
- crates/libtransmission/src/peer_msgs.rs:3401 — `(*payload).data() as *const u8` plus size passed to `set_raw`; a slice argument removes the raw pointer.
- crates/libtransmission/src/peer_msgs.rs:3406-3407 — raw pointer `addr_of_mut!((*this).have_)` is carried inside the `GotBitfield` event; passing a reference or a clone would avoid publishing a raw pointer.
- crates/libtransmission/src/peer_msgs.rs:3422-3428,3456-3461,3655-3658 — `peer_request` is zero-initialized and then filled field by field; a struct literal with `to_uint32()` calls is the idiomatic form.
- crates/libtransmission/src/peer_msgs.rs:3464 — `x.operator_eq(&r)` is a C++ operator name; use `==` if `peer_request` implements `PartialEq`.
- crates/libtransmission/src/peer_msgs.rs:3136-3144 — out-param with `Option` plus `let _ =` on the return; use `.unwrap_or(default)` on a returned `Option<i64>`.
- crates/libtransmission/src/peer_msgs.rs:2384,2473,2847,3122,3225 — raw `*mut Self` receivers are a non-idiomatic form; deliberate here (see UNSAFE), so only clean up once the re-entrancy design is settled.

## DRY / YAGNI / KISS
- crates/libtransmission/src/peer_msgs.rs:3162-3166 — the `msg_type == Reject` branch is an empty no-op with only a comment (YAGNI); delete it.
- crates/libtransmission/src/peer_msgs.rs:3536,3564,3594,3625,3667 — five copies of `if fext { ... } else { publish EMSGSIZE; return Err }`; one helper covers them.
- crates/libtransmission/src/peer_msgs.rs:3380-3381,3403-3404,3590-3591,3621-3622 — four copies of the raw `peer_info` deref plus `set_seed`; one helper.
- crates/libtransmission/src/peer_msgs.rs:3422-3425,3456-3459,3655-3658 — the three-field `peer_request` parse repeats three times; one `read_peer_request(payload)` helper.
- crates/libtransmission/src/peer_msgs.rs:2404-2436,2440-2461 — ipv4 and ipv6 parse blocks in `parse_ut_pex` are copy-paste differing only in the parser and the key names; one loop over the two families.
- crates/libtransmission/src/peer_msgs.rs:2419-2427,2445-2453 — the "reset `added_f` when missing" fallback is duplicated.
- crates/libtransmission/src/peer_msgs.rs:2692-2712,2717-2737 — the ipv4 and ipv6 `yourip`/address blocks in `send_ltep_handshake` are duplicated, as are their `global_address`/`bind_address` selection expressions at 2693-2697 and 2718-2722.
- crates/libtransmission/src/peer_msgs.rs:3071-3085,3087-3100 — ipv4 and ipv6 pex-from-ltep blocks in `parse_ltep_handshake` are duplicated.
- crates/libtransmission/src/peer_msgs.rs:2580-2617,2622-2636 — the "added" and "dropped" compact-encoding blocks in `send_ut_pex` are duplicated; one helper taking the list and the key pair.
- crates/libtransmission/src/peer_msgs.rs:2884-2893,2909-2919,2922-2932,2935-2943,2989-2997,3054-3065,3104-3112 — at least seven copies of `let mut x = 0; if tr_variantDictFindInt(...) { ... }`; a `dict_find_int(var, key) -> Option<i64>` helper.
- crates/libtransmission/src/peer_msgs.rs:2692,2717,2745,2772,2884,2901,2911,2924,2937,3006,3022,3056 — needless extra `{ }` scope blocks around each `if let` (C++ mimicry, KISS).
- crates/libtransmission/src/peer_msgs.rs:3266 — `size_of::<u8>()` is always 1; the literal `1` (or a named const) is clearer.
- crates/libtransmission/src/peer_msgs.rs:2499,2497,2501 — `AddedMap`/`AddedFMap`/`DroppedMap` are re-declared inside the loop body; hoist them to the function.

## COMPLEXITY
- crates/libtransmission/src/peer_msgs.rs:send_ut_pex (2473) — about 7 branches (while, `'cont` break, two `is_empty` checks, the two `if !..is_empty()` encodings, and the TR_ASSERTs), nesting depth 3.
- crates/libtransmission/src/peer_msgs.rs:send_ltep_handshake (2651) — about 11 branches (early return, two address selections with `is_global_unicast` and `filter`, metadata-size condition, `allow_metadata_xfer || allow_pex`, two inner flags), nesting depth 3.
- crates/libtransmission/src/peer_msgs.rs:parse_ltep_handshake (2847) — about 22 branches (dictionary guard, `e`, `m`/sub, `ut_pex`/`ut_metadata`/`ut_holepunch`, `holepunch`, metadata_size with validity check, `upload_only`, `v`, `yourip` match, `p`, ipv4 and ipv6 with two conditions each, `reqq`), nesting depth 4.
- crates/libtransmission/src/peer_msgs.rs:parse_ut_metadata (3122) — about 10 branches (three `find` results, private check, Reject no-op, Data bounds check, Request with three-clause guard and else-reject), nesting depth 3.
- crates/libtransmission/src/peer_msgs.rs:process_peer_message (3225) — about 35 branches (22-arm `match`, `fext` if/else in nine arms, Have range and membership checks, Bitfield size choice, Cancel `position`/`fext`), nesting depth 3-4.

## REWRITE?
no — this chunk is a faithful, mostly mechanical port of the C++ handlers, with raw receivers and out-params that are deliberate (D-088/D-089) for re-entrancy; the fixes are local (the BUG? items, helper extraction, and `&[u8]`/`Option` signatures), not a rewrite.
