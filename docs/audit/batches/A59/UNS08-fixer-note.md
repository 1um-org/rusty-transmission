# A59 UNS-08 fixer note (peer_mgr local removals)

Most of the unit was already done by earlier cells (pex `to_compact`/`to_variant` on `Vec`, crc over byte slices, `HandshakeMediator::torrent` caller shapes, resume callers). Done here, by content:

- `get_peer_stats`: `flagStr` is filled through an index (`n_flags`) into `stats.flagStr` instead of a raw pointer: 13 unsafe removed. Same bytes (max 12 flags + terminator in 32).
- BEP-40 same-address path in `tr_peerMgrCalculateCanonicalPriority`-style code (`update_canonical_priority`): `shim::transform` + unsafe replaced by `buf.map(u16::to_be)` (htons on the two ports, same result). DEV peer_mgr.600 tag kept in place; its text (shim::transform on a copy) is now stale: paperwork may re-word it.
- `create_bit_torrent_peer`: one `&mut tr_swarm` (swarm is live, no other reference), `stats` updated in one `borrow_mut()` scope instead of four `RefCell::as_ptr()` writes; the DEV peer_mgr.502 tag stays on the stats statement (the as_ptr reason, a same-statement `borrow()`, no longer applies).
- `tr_peerMgrAddPex`: iterates the slice (`for pex in pex`), one `&mut tr_swarm`, manager kept as raw pointer (ensure_info_exists may re-enter it), no pointer arithmetic: 7 unsafe to 3 plus the unsafe fn itself. Signature unchanged (callers in session.rs, torrent.rs, peer_msgs.rs, resume.rs and tests keep compiling).
- `HandshakeMediator`: fields are `NonNull`, reached through two accessors `session()` / `torrents()`; null is now rejected at construction (`expect`) instead of being UB later.
- `infos.extend(pool.values().cloned())` and `peers.extend(..map(..))` replace two `shim::transform` calls (one unsafe removed).
- tests/tr_peer_info_test.rs: the `*const Option<tr_socket_address>` closure capture is a copied port (the one unsafe removed). Assertions identical.
- New test `PexRoundTrip_to_variant_from_variant_and_compact` (tests/rw27_regress.rs): pex variant and compact round trip.

Left, with reason: all `(*swarm)`/`(*tor)`/`(*this)` derefs, `unique_lock` provenance, `tr_peerMgrGetNextRequests`, wishlist mediator, timer-maker pointer: re-entrancy, RW-14/15. flagStr has no lib test (needs a live peer); covered by GS u7 `flag_str` rounds.

Unsafe (scripts/count-unsafe.sh), before to after: peer_mgr.rs 248 -> 229; tests/tr_peer_info_test.rs 1 -> 0; peer_msgs.rs 72 -> 72 (not touched); resume.rs 2 -> 2 (callers unchanged).

Tests: `cargo test -p libtransmission --lib` filters peer_mgr 43 ok, peer_msgs 17 ok, tr_peer_info 2 ok, PexRoundTrip 1 ok. line-check OK on peer_mgr.rs and tr_peer_info_test.rs. cargo check/clippy/fmt see UNS-07 commit.
