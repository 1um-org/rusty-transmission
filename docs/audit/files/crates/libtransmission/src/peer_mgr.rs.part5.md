# crates/libtransmission/src/peer_mgr.rs lines 5375-6775
lines: 1401 | unsafe: 80

## BUG?
- crates/libtransmission/src/peer_mgr.rs:6223,6250 — `peers` is a `Vec<*mut dyn tr_peerMsgs__virtual>` snapshot taken before the loop that calls `(*peer).pulse()`; a peer freed during an earlier `pulse()` leaves a dangling entry for later iterations (suspected lifetime hazard, same structure as upstream).
- crates/libtransmission/src/peer_mgr.rs:5426 — `base_peer_msgs_mut()` is reached through the `&SharedPtr` yielded by `(*s).peers.iter()`, so mutable access to a peer is taken while the swarm peer list is being iterated (aliasing risk).
- crates/libtransmission/src/peer_mgr.rs:6684 — the handshake callback `Box<dyn Fn>` captures the raw `mgr` pointer with no lifetime tie; it is only sound if the manager outlives every pending handshake.
- crates/libtransmission/src/peer_mgr.rs:6392,6394 — `connection_attempt_time() as u64` sign-extends a negative `time_t`, and `addValToKey` (6365-6370) ORs it into a 32-bit field without masking, corrupting the score high bits (matches upstream `peer-mgr.cc` line for line, so latent only).

## UNSAFE
- crates/libtransmission/src/peer_mgr.rs:5375,5587,5967,6111,6265,6702 — FFI-required? no; removable-with-refactor (take `&mut tr_peerMgr` / `&mut tr_swarm` for the pulse, keeping the recursive lock) — the `unsafe` exists only because the manager is re-entered through callbacks while a pulse runs.
- crates/libtransmission/src/peer_mgr.rs:5390,5393,5396,5506,5601,5605,5611,5618,5622,5624,5674,5676,5863,5884,5929,5983,5986,5991,5994,6011,6015,6018,6027,6120,6123,6126,6193,6202,6281,6287,6290,6343,6637,6645,6659,6683,6717,6762,6766 — removable-with-refactor (pass `&tr_session`, `&tr_torrent`, `&mut tr_swarm` down from the caller instead of re-deriving them from `*mut` at each use) — these are plain raw-pointer dereferences of session, torrent and swarm with no FFI boundary.
- crates/libtransmission/src/peer_mgr.rs:5426,5430,5439,5456,5459,5461,5556,5560,5572,5591,5753,5740,5823,5845,6087,6148,6159,6234,6587,6591,6594,6621,6734,6738,6741,6769,6250 — removable-with-refactor (hold peers as owned/`Rc<RefCell<..>>` handles in the swarm so iteration needs no raw `get_unsized()` / `peer_info.get()`) — raw-pointer access to `shared_ptr`-managed peer objects and their `tr_peer_info` for virtual dispatch.
- crates/libtransmission/src/peer_mgr.rs:6148,6234 — removable-trivially (`shim::transform` over a `Vec` is just `iter().map(...).collect()`; the back-inserter needs no unsafe).
- crates/libtransmission/src/peer_mgr.rs:6159 — removable-trivially (`partition` closure only needs `is_in_use()` through a safe accessor; the `unsafe` is an artifact of `get()` on the shared pointer).

## RUSTIFY
- crates/libtransmission/src/peer_mgr.rs:5534,5543,5553 — `rand_pool: Vec<*mut ChokeData>` built from `&mut choked[i] as *mut`; store indices (`Vec<usize>`) instead of raw pointers into `choked`.
- crates/libtransmission/src/peer_mgr.rs:5538-5547 — manual `while` index loop over `choked[checked_choke_count..]`; use an iterator filter.
- crates/libtransmission/src/peer_mgr.rs:5747-5790 — hand-written `ComparePeerByMostActive` unit struct with `compare` returning `i32` plus `operator_call`; use `Ord` on a wrapper or `sort_by_key`.
- crates/libtransmission/src/peer_mgr.rs:5838,5858 — `close_bad_peers(s: *mut tr_swarm, ...)` and `enforceSwarmPeerLimit(swarm: *mut tr_swarm, ...)` take raw pointers where `&mut tr_swarm` suffices.
- crates/libtransmission/src/peer_mgr.rs:5904 — `enforceSessionPeerLimit` relies on the `tr_peerMsgs::size()` global counter plus an assert; a `len()` of the collected peer list is enough.
- crates/libtransmission/src/peer_mgr.rs:6096-6097 — `#[repr(C)]` on `ComparePeerInfo` is not needed; nothing crosses an FFI boundary.
- crates/libtransmission/src/peer_mgr.rs:6146-6148 — collect `pool.values().cloned()` directly instead of building `vals` and cloning again through `shim::transform`.
- crates/libtransmission/src/peer_mgr.rs:6278 — `static Msec: shim::UnsafeGlobal<i64>` for a compile-time constant; a `const` computed from `BandwidthTimerPeriod` removes the global.
- crates/libtransmission/src/peer_mgr.rs:6238-6244 — thread-local `RefCell` RNG wrapper; a plain RNG handle passed in (or `rand` thread RNG) avoids the global.
- crates/libtransmission/src/peer_mgr.rs:6379-6385 — `let mut i`/`let mut score` initialised to 0 and immediately reassigned; bind with the value directly.
- crates/libtransmission/src/peer_mgr.rs:6397-6431 — `match` that assigns `i` in each arm (with an `assert` default); return the value as the match expression.
- crates/libtransmission/src/peer_mgr.rs:6477 — `get_peer_candidates(..., setme: &mut OutboundCandidates)` is an out-param; return the `Vec` instead.
- crates/libtransmission/src/peer_mgr.rs:6502-6507 — `peer_candidate` stores raw `tor`/`peer_info` pointers; use IDs and socket addresses (already what `setme` stores) or references with a lifetime.
- crates/libtransmission/src/peer_mgr.rs:6629 — `initiate_connection(mgr: *mut tr_peerMgr, ...)` takes a raw manager pointer; `&mut` would do if the re-entrant path allowed it.
- crates/libtransmission/src/peer_mgr.rs:6639-6651 — `peer_io.is_null()` used as the failure sentinel for `new_outgoing`; return `Option`/`Result`.
- crates/libtransmission/src/peer_mgr.rs:6758-6773 — `set_utp_failed` double-nested `if let` chains via `{ let ...; if !is_null() {...} }`; use `Option` from `get`/`get_existing_peer_info`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/peer_mgr.rs:5470-5478,5885-5893,5940-5948,6172-6180 — the same bool-comparator-to-`Ordering` adapter is written four times; one helper (or `Ord` impl) covers all.
- crates/libtransmission/src/peer_mgr.rs:5601,5983,6011,6120,6287 — the same `for tor in unsafe { (*(*this).torrents_).iter().copied() }` loop header is repeated five times; a single accessor returning `&[*mut tr_torrent]` would do.
- crates/libtransmission/src/peer_mgr.rs:6146,6148 — the pool values are cloned into `vals` and then cloned again into `infos` before `pool.clear()`; one clone pass is enough.
- crates/libtransmission/src/peer_mgr.rs:5884-5894 — clones the whole peer list and fully sorts it to keep the `n - max` least active; `select_nth_unstable_by` avoids both the clone and the full sort.
- crates/libtransmission/src/peer_mgr.rs:6611-6613 — full sort of all candidates just to keep `n_keep`; `select_nth_unstable_by` is sufficient.
- crates/libtransmission/src/peer_mgr.rs:6727 — `picks` clones the whole candidate slice to avoid a borrow conflict; iterate indices instead.
- crates/libtransmission/src/peer_mgr.rs:5605,5618 — `is_running()` is checked twice in the same loop body with the `stop_if_seed_limit_reached` call between; kept as upstream but redundant in intent.

## COMPLEXITY
- rechokeUploads (line 5375): about 14 branches (if/else chain, loop with break, ternaries, optimistic-unchoke block with nested loop and if), nesting depth 4 at 5536-5547.
- get_peer_candidates (line 6477): about 10 branches (7 guard `continue`s, two nested loops), nesting depth 4 at 6587-6594.
- getPeerCandidateScore (line 6378): about 10 branches (4-arm match plus six flag-to-score assignments), flat.
- make_new_peer_connections (line 6702): about 6 branches, nesting depth 5 at 6734-6741.
- shouldPeerBeClosed (line 5659): about 6 branches, nesting depth 3 at 5713-5720.
- peer_info_pulse (line 6111): about 5 branches, nesting depth 3 around the partition/partial sort block.
- ComparePeerByMostActive::compare (line 5751): about 3 branches, nesting depth 3 inside the `unsafe` block.
- enforceSessionPeerLimit (line 5904): about 4 branches.
- is_peer_candidate (line 6311): about 5 sequential guard branches.

## REWRITE?
no — this chunk is a line-for-line port with documented intent; the findings are local (raw-pointer lists, out-params, duplicated comparator adapters) and fixable without restructuring the pulse logic.
