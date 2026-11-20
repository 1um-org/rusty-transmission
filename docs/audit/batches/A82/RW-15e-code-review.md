# RW-15e code review (A82, reviewer 82-R3 opus)

Code commit f0b5cd64 (peer_mgr.rs only), records 2811da0f. Diff base ef3b5012 (accepted design r2, code = port).
Inputs: RW-15e-design.md (r2), RW-15e-design-review-r2.md, RW-15e-fixer-note.md, tests/rw15e_regress.rs,
upstream/libtransmission/peer-mgr.cc. Lines below are of f0b5cd64.

## Verdict: FIX (0 BLOCKER, 1 HIGH, 1 LOW)

The code is sound. I traced every callee of the new borrows and found nothing that reaches the manager, a swarm or
the torrent table. The side-effect order matches the base and upstream. Unsafe 204 -> 202 is confirmed. The one HIGH
item is records: design sec. 7 lists DEVIATIONS work that is not done, and one code tag is now false. It must land
on the unit branch before G0 (D-625).

## Check 1: borrows created or kept by the diff
| borrow | live across | callee chain traced | result |
|---|---|---|---|
| `s: &mut tr_swarm` (:5761), passed to rechokeUploads, then updateInterest | rechokeUploads, updateInterest | `session_lock` (:2134 -> `unique_lock` :2127 -> torrent mutex `Arc` clone, guard holds no borrow); `(*s.manager).session` is a raw read; peers by `get_unsized` (separate allocations). `set_choke` (peer_msgs.rs:1371) -> `set_peer_choked`/`set_active` (fields) -> `protocol_send_choke` -> `protocol_send_message` (:2516) -> `tr_peerIo::write` (peer_io.rs:278) -> `write_bytes` (:1881) -> `flush_outbuf_soon` (:1871) -> `start_single_shot(0)` -> `EvTimer::start` (timer_ev.rs:197, evtimer add, deferred); `reject_all_requests` (:1614) sends buffered rejects; `update_active__2`/`calculate_active` only read. `set_interested` (:1434) follows the same pattern. `isPeerInteresting`, `get_rate` -> io `get_piece_speed`, and `is_maxed_out` (bandwidth.rs:299, interior `Mutex`) only read. Sort, salter and `tr_rand_int` touch only the swarm. | No peer event, signal, torrent or session callback, `swarm_ptr`, handshake or peer free. No BLOCKER. |
| aliasing of `s` | - | `swarm` = `(*tor).swarm_ptr()` = `swarms_.get(&id).0.as_ptr()` (:3894, :3920), a copy of the `Box::into_raw` root. The `&tr_torrent`/`&tr_peerMgr` of that call end with the statement. `(*swarm).stats.borrow()` is an `if` condition temporary, dropped before `s` is made. `swarm` is not used after `s` exists. The pulse holds `this: *const Self` and the lock is an `Arc` guard, so no manager reference is live. The peers' stored swarm handles never fire in the P phase. | not aliased |
| `tor: &tr_torrent` (rechokeUploads :5503, updateInterest :5304) | set_choke / set_interested | The peers read the torrent only through `tor_ref()` (shared, peer_msgs.rs:2323), in `is_message_length_correct`, `calculate_active` and logtrace. Bandwidth accounting goes through `band_` `Mutex` (interior mutability) and is deferred anyway. | shared with shared only; ok |
| `ids: Vec<tr_torrent_id_t>` (owned), call-scoped `&tr_torrents` of `iter`/`get` (:5715, :5718, :5739, :6447, :6450, :6462) | the R steps | Each `&tr_torrents` ends with its statement. This also ends the base's live `iter()` borrow across client callbacks. | ok |
| R steps (`stop_if_seed_limit_reached` raw receiver, `do_idle_work_queued(&mut self)`, `emit_pending_signals(tor)`) | - | Unchanged calls. The `&mut self` of `do_idle_work_queued` is the known B3 case, homed in the RW-27 add. | no new borrow |

## Check 2: order and the id re-resolve
- Rechoke (peer-mgr.cc:2204-2223): lock, now, then per torrent in `by_hash_` order (`iter()` = `by_hash_`,
  torrents.rs:258): is_running -> stop_if_seed_limit -> is_running -> `peer_count > 0` -> rechokeUploads -> updateInterest.
  Same as the base. Inside rechokeUploads the order of lock, session, choke_all, is_maxed_out, the scaler and the loops
  is unchanged; only the expressions changed (`bandwidth__2()` is the const overload of the same member).
- Bandwidth (2557-2571): lock -> pumpAllPeers -> allocate -> snapshot, then per torrent idle work and emit -> reconnect.
  The snapshot is taken where the base's `iter()` started, after allocate.
- Re-resolve: `torrents().remove` is called only in freeTorrent (torrent.rs:4144). The torrent is dropped a few lines
  later in the same function, the same as upstream torrent.cc:596-602. So `get(id)` is null exactly when the torrent
  was freed. In upstream, any removal or insertion during the range-for invalidates the `by_hash_` iterators
  (torrents.cc:86-87), and a removed `tor` is read after free (`is_running` :2215; the inline emits and `is_stopping_`
  in do_idle_work). The skips (:5719, :5740, :6451, :6463) are therefore reached only in executions that are UB
  upstream.
- On defined paths the torrent is stopped but not removed, so `get(id)` returns the same pointer and behaviour is
  unchanged. A torrent added mid-loop is not visited, which is also UB upstream.

## Check 3: design conformance
- Scope matches design sec. 4.1, 4.2 and 7. No `&mut tr_peerMgr` anywhere. reconnect_pulse, pumpAllPeers, allocate,
  make_new_peer_connections and AddIncoming are untouched. No file other than peer_mgr.rs changed.
- LOW 2 of review r2 is applied, and the SAFETY lines are true:
  - The "only reads the torrent" claim is verified above.
  - The non-null swarm claim is verified: on_torrent_doomed is emitted only in freeTorrent, which asserts
    `!is_running`, and `swarm_ptr` is otherwise null only without a manager, as in upstream.
- Missing: the DEVIATIONS records of design sec. 7 (item 1).

## Check 4: unsafe count (independent run)
I ran `scripts/count-unsafe.sh` on `git archive` copies of ef3b5012 and f0b5cd64: peer_mgr.rs 204 -> 202, TOTAL
1833 -> 1831, rc 0 both. The only diff line is peer_mgr.rs. The per-fn split in the note checks out: updateInterest
2 -> 2, rechokeUploads 14 -> 7, rechoke_pulse 7 -> 10, bandwidth upkeep 2 -> 4. No helper or macro was added.
`session_lock` already existed (UNS-02), and `isPeerInteresting` is unchanged (D-685 ok).

## Check 5: tests
- `git diff ef3b5012 f0b5cd64` touches no test file, and every peer_mgr.rs hunk is production code.
- Tests 1-5 are behavioural: they observe wire messages, callback-time peer state and eof through `rechokeSoon` and the
  real timers. They do not depend on the code's shape, so they would still kill these reorders of the new code:
  - a split of the id loop (test 5);
  - stop after choke, or the second `is_running` read before the stop (test 4);
  - emit or idle work moved out of the per-torrent pass (tests 1 and 2).
- Not pinned (unchanged from base, outside this diff): rechokeUploads before updateInterest within one torrent.
- No test exercises the new null skips. They need a torrent-removing callback, which stays a UAF in torrent.rs:3916
  until BUG-86 lands. This is accepted by the design (sec. 6.2).
- Run by this reviewer (worktree, container scripts/dev.sh, heavyA2.lock held):
  - command: `cargo test -p libtransmission --lib -- rw15 peer_mgr --test-threads=4` on HEAD 2811da0f, whose crates/
    are identical to f0b5cd64;
  - result: 63 passed, 0 failed, rc 0, rw15e 5/5;
  - load 51.45 -> 44.88.

## Check 6: records
These are accurate:
- RW-15e status line;
- RW-15f entry, including LOW 3's :5495/:2842 and the freeTorrent rule;
- RW-19 add (LOW 1 text);
- RW-27 add, filed under the RW-27 heading;
- D-8820 and D-8821, both in the COORD 82 range. Their evidence and log names match ci-logs, and D-8821 states that
  the DEVIATIONS rows are owed.

Still owed by the COORD/OWNER, outside the fixer's list:
- the UPSTREAM_BUGS row (text in design sec. 6.2);
- the BUG-86 ruling.

## Items
1. HIGH, records + tag, peer_mgr.rs:5478 and DEVIATIONS.md:926 (design sec. 7, D-625).
   - Problem: `// [deviation: peer_mgr.604]` still sits above `pub fn rechokeUploads(s: &mut tr_swarm, now)`. Row
     peer_mgr.604 says the pulse functions take a raw receiver "instead of ... `&mut tr_swarm`" and lists
     `rechokeUploads` (:2083). Both are now false.
   - Fix:
     - Remove the tag at :5478 (comment-only line).
     - Update row 604 the way design sec. 7 asks: drop `rechokeUploads`, and record the sequencer shape "rechoke_pulse
       raw, P phase by `&mut tr_swarm` built from the SwarmBox root".
     - Add the new peer_mgr.6xx row for the id snapshot + re-resolve. Lines: rechoke :5715-5743 and bandwidth
       :6447-6466. Upstream: peer-mgr.cc:2207, 2565. Behaviour differs only when a callback removes a torrent (UB
       upstream).
     - Put its tag at :5715 and :6447 so devcheck links the row.
   - Write all of this on the unit branch before G0, then re-run devcheck.
2. LOW, SAFETY text, peer_mgr.rs:5664 and :5668. The diff touched line :5669 (`s.optimistic = unsafe { (*c).msgs_ }`).
   Its SAFETY line says "c is a live connection held by the swarm's pool", but `c` points into the local `choked` Vec.
   Suggested reword: "c points into `choked`, a local Vec not resized since rand_pool was built; msgs_ is a stored peer
   pointer". Optional; it can ride with item 1.
