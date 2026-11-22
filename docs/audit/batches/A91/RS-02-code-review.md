# RS-02 code review (opus, COORD 102, cell A91)

Scope: `git diff 34b6d4e3..8794af2c -- crates/` (crates/libtransmission/src/peer_mgr.rs only), RS-02-map.md, RS-02-note.md, PLAN-units-rustify-dc.md `### RS-02` and its header rules. Line numbers are at 8794af2c. Upstream compared: upstream/libtransmission/peer-mgr.cc in the main checkout.

Verdict: **changes needed (1 must-fix)**. The Rust changes keep behaviour. One added `//|` line breaks the line-check gate.

## Must-fix

M1. peer_mgr.rs:1890: an extra `//|` (empty) line was added after the new `partial_sort_by` helper. The original `//|` empty line at :1876 is still there, so the peer-mgr.cc section now has 2857 original lines against upstream's 2856. tools/line-check (scripts/ci-inner.sh step [e], D-005/D-015) compares `//|` lines with upstream line by line, so every following line of the section is off by one. Checked by running the same parse on the file (no cargo): baseline 34b6d4e3 has 0 mismatches in both sections; 8794af2c has 0 in peer-mgr.h and its first mismatch in peer-mgr.cc at original line 323 (rs :1890). It also breaks the rule that `//|` lines never move or get added. Fix: delete the `//|` at :1890 (use a blank line or a plain `//` comment as the separator if one is wanted). Every other `//|` line is byte-identical: a diff of all `//|` lines, old against new, shows only this one added line.

## Should-fix

S1. The helper comment at peer_mgr.rs:1877 and RS-02-note.md cite "DEV peer_mgr.300/350/351/401/403" as the governing deviations. All five rows are WITHDRAWN (DEVIATIONS.md:912-916, D-097(e)). The withdrawals describe the current code as "sorts the whole vector with `sort_unstable_by`" (or "full `sort_unstable_by` of a clone" for .350). That text is now stale: the code selects and then sorts only the prefix. Fix: point the comment at `[gap: stl partial_sort]` / D-097(e) rather than the withdrawn DEVs. DEVIATIONS.md is append-only and not a granted file, so record a rest for a CORRECTION line on 912-916 (OWNER/COORD).

S2. RS-02-note.md's behaviour note covers only enforceSessionPeerLimit. Two more effects changed order in the same way:
- peer_info_pulse: the order in which the truncated tail of `infos` is dropped (`Drop for tr_peer_info`, an atomic decrement only).
- enforceSessionPeerLimit: the order of the `peer_disconnect` emits and trace logs inside `remove_peer` (peer_mgr.rs:~2268-2296).

Neither is observable beyond log line order, and both match upstream (see (a)). Add them to the note so the record is complete.

## Notes (no change required)

### (a) The five partial-sort sites

Old code is `sort_unstable_by` plus truncate. New code is `partial_sort_by`: `select_nth_unstable_by(n-1)` and then `sort_unstable_by` on `[..n]`.

- **Selected set.** It is the n smallest under the comparator. Each comparator is a strict 3-way function of fixed state, so it is antisymmetric:
  - CompareAtomsByUsefulness, ComparePeerInfo and ComparePeerByMostActive are built from `tr_compare_3way`, ±1 and integer negation on the values -1/0/1.
  - ChokeData compares rate, then was_choked, then salt.
  - `score` is a u64.

  For ties at the cut: the old sort was already *unstable*, so stability never decided which tied element was kept. At the base commit .403 was also `sort_unstable_by`. The kept tie member was unspecified before and is unspecified now, as it is in C++ (libstdc++ partial_sort is a heap-select). In practice it may now be a different element than the old pdqsort picked. Tests pass and no test depends on this.
- **Prefix order.** It is sorted in both, so the order of the kept elements is identical up to equal elements.
- **tr_peerMgrGetPeers** (:4723). `n = min(len, max)`. The prefix order feeds `pex`, which is then fully re-sorted by address. The pool is keyed by address, so there are no duplicate keys.
- **enforceSwarmPeerLimit** (:6031). `take(n-max)` keeps the sorted prefix, so the close order is unchanged. The comparator rewrite `ComparePeerByMostActive::compare(b, a)` equals `ComparePeerByLeastActive(a, b)`. That holds by upstream's definition (`return ComparePeerByMostActive(b, a)`) and by antisymmetry.
- **enforceSessionPeerLimit** (:6081). The tail `peers[limit..]` was closed in sorted order and is now closed in arbitrary order. Upstream `std::partial_sort` leaves the tail in unspecified order, so the new code matches upstream's guarantee. The old code over-specified it.

  Effects of the close order (`close_peer` → `remove_peer`):
  - per-peer `peer_disconnect.emit` (wishlist observer decrements, which are commutative);
  - stats decrements (commutative);
  - `peers.remove(position)` per swarm (the order of the survivors is unaffected);
  - trace logs (order only).

  DEV .351 (withdrawn) only ever claimed "same first-limit set". Acceptable.
- **peer_info_pulse** (:6323). `iter_max - test_begin` is less than the slice length because `max < pool_size`, so the select path is always taken. The prefix is sorted as upstream. The dropped tail goes out of order only in `Drop` (atomic `fetch_sub`). Re-insertion goes into a BTreeMap, which is order-independent.
- **get_peer_candidates** (:6786). The kept prefix is sorted, then iterated `.rev()`, so it is unchanged.
- **Edge cases.** For `n == 0` the helper returns without sorting. The callers then close or truncate the whole vector, which is the same set. Old code sorted first, so for enforceSessionPeerLimit with `global_peer_limit == 0` the close order changes, as above. `n >= len` gives a full sort. `select_nth_unstable_by` cannot get an out-of-range index because of the `n < v.len()` guard. The panic surface for a non-total order is the same as the old `sort_unstable_by`.
- The number of comparator calls changes. All comparators are side-effect free:
  - `get_canonical_priority` is a plain field read;
  - `is_inactive(now_)` is pure;
  - the RefCell `borrow()`s are the same as before.

### (b) rechokeUploads `rand_pool` (:5646-5672)

Exactly one `tr_rand_int(n)` happens, with the same `n` (the count of interested choked entries from `checked_choke_count`, in the same index order). RNG consumption is identical. `choked` is not resized between building the pool and the indexing, and the indices come from the same range, so they cannot be out of bounds. Removing the two `unsafe` derefs is sound, and it also removes the old `*mut` into a Vec that was still read through `choked[i]`.

### (c) Ord/Ordering conversions

`compare(a,b).cmp(&0)` agrees with the old bool adapter (Less if `cmp(a,b)<0`, Greater if `cmp(b,a)<0`, else Equal) whenever `compare` is antisymmetric. All six comparators are (see (a)). There is no subtraction-based compare, so there is no overflow. Negation is applied to -1/0/1 only. `tr_compare_3way` on a PartialOrd type returns Equal both ways for an incomparable pair, which keeps antisymmetry, so a NaN case changes nothing. The sign of `ComparePeerByMostActive::compare(b, a)` at :6031 is correct (least active first).

`tr_pex` `Eq`/`Ord`: `cmp` = `compare().cmp(&0)` is consistent with the existing `PartialEq` (`compare()==0`) and `PartialOrd`. The final `pex.sort_unstable()` is the same as the old `partial_cmp().unwrap()`. Adding `Ord` cannot change method resolution of code that already compiled.

### (d) pex bit-ops and the dropped `#[repr(C)]`

The u8 `&`, `|=` and `&= !` give the same results as the old i32 round-trip truncated to u8. `== Some(true/false)` and `is_some_and` match the old `is_some() && unwrap()` forms.

I grepped all of `crates/` for the seven de-repr'd types (`tr_peer_info`, `tr_pex`, `HandshakeMediator`, `tr_peerMgr`, `ChokeData`, `ComparePeerInfo`, `peer_candidate`): `transmute`, `offset_of`, `size_of`, `extern "C"`/`no_mangle`, and casts to `*const u8` or `c_void`. Nothing found. The only `c_void` casts in peer_mgr.rs pass a `*mut tr_swarm` (not affected) to a Rust callback. `tr_pex` reaches C only as compact bytes built field by field (resume, DHT and UDP use `to_variant`/`from_compact_*`), never as a memory image. Dropping the repr is safe.

### (e) Helpers and unsafe

None of the new helpers contains `unsafe`: `partial_sort_by`, `tr_peer_info::base`, `known_peer_from_count_update`, `erase_pool_entry` and `push_flag`. The diff adds no `unsafe` lines and removes 2 (rechoke).

The counter helpers keep the same arithmetic (`saturating_add(1)`, `wrapping_sub(1)`, `wrapping_sub(erased)`) and the same order of effects: pool erase, then index read, then stats write. They now take one `borrow_mut` instead of a `borrow` followed by a `borrow_mut`. That is the same panic surface: no stats borrow is live at any call site. The `info.borrow()` temporaries are held across the stats borrow, but that is a different RefCell.

`base()` evaluates no field with side effects, so the change in evaluation order is unobservable.

### Other checks

- Loops:
  - The `mismatch_idx` `find(..).unwrap_or(second_minus_first)` equals the old while loop.
  - The `for` ranges match the old `while` bounds, including an empty range when start ≥ end.
  - In `from_variant`, `break 'cont` became `continue`. No inner loop sits between them, because the `match` is not a loop, so `continue` binds to the `for i` loop as intended.
- Cosmetic: `from_variant` keeps a now-empty `{ ... }` block under the `for` loop (:4505), and several `{ for ... { } }` wrappers remain. ComparePeerByLeastActive is now unused (kept with its `//|` block, as the map says).
- Commits 9c0a71d6..8794af2c have no Co-Authored-By or Anthropic line.
- The SKIP and REST decisions in the map are consistent with D-19050. Each skipped item would move or merge `//|` blocks.
