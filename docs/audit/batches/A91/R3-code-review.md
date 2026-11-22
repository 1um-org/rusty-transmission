# A91 R3 (BUG-94): code review of the R3 change (form C, share in the table)

Reviewer: opus code reviewer, COORD 102. Branch A91-R3, `git diff 34b6d4e3..ab892042`. Read-only review (no cargo, no docker).
Code refs are to the worktree at ab892042, `crates/libtransmission/src/`.

**Verdict: accept. No must-fix.** Two should-fix items (evidence for M1/M3, and the mutation log header). The rest are notes.
All three OWNER conditions (D-647) are met. The change is sound under SB and TB for the curl thread's access to the
torrent. The clamp result is identical in every case. Unsafe is -1 production and +2 tests. Every touched line is inside the grant.

## OWNER conditions (D-647)
1. **Serialized as upstream; every field the handle exposes is safe to read under that: MET.**
   - Curl side: `WebMediator::clamp` takes `unique_lock` first (session.rs:4408). Lookup and clone (`bandwidth_share`,
     torrents.rs:466-468) and the clamp all run while `lock` is held. `tor` is moved into the match arm and drops there,
     before `lock` (session.rs:4415). This is upstream's order (session.cc:346-350).
   - Writers: `set_bandwidth_share` runs only in `tr_session::addTorrent` (session.rs:8596). Its one production caller is
     `tr_torrent::init` (torrent.rs:5247), which runs inside `init_dirs_`'s `_lock` (torrent.rs:4972, bound to `_lock`,
     not `_`, so it is held to the end of the block). The clear is inside `tr_torrents::remove` (torrents.rs:446). Its one
     production caller is `freeTorrent` (torrent.rs:4304), under the `lock` from torrent.rs:4271, which is held past the Box
     drop (:4318). `tr_torrent::unique_lock` is the session lock (torrent.rs:467-470). grep: there is no other writer, and
     `torrents_` is never reassigned, cleared or cloned in production.
   - Exposed surface: `tr_bandwidth_share` has a private tuple field (bandwidth.rs:543), and its only non-test method is
     `clamp` (:556). `tr_bandwidth::clamp` (bandwidth.rs:1090-1113) reads `band_` through `with_band` (Mutex, :515) and
     `links_.parent_` through `parent_node` (Mutex, :518), and recurses on the parent the same way. It never reaches
     `peer_`, `allocate`, `set_parent*` or `notify_bandwidth_consumed`. Review MF-1 is done.
2. **Register/clear at the same points as the table entry: MET.** I checked every insertion and removal path:
   - Insert: the share is set in the same `unsafe` block right after `add` (session.rs:8595-8596), before `init_id`,
     with no call in between. The curl thread cannot see `by_id_[id]` without the share.
   - Duplicates: `tr_torrentNew` returns before `tr_torrent::new` when `get__2(info_hash)` finds one (torrent.rs ~5350).
     Nothing is added, so nothing is registered.
   - addTorrent failure paths: there are none. `torrent_queue_.add` and `tr_peerMgrAddTorrent` cannot unregister. A
     torrent that `init` frees later (BUG-86, `init` returns true, torrent.rs:5378) leaves through `freeTorrent`, so
     `remove` clears the share.
   - Remove: the slot is cleared right after `by_id_[tor_id] = null` in the same `&mut` call (torrents.rs:444-446).
     User removal (`tr_torrentRemove` -> `tr_torrentRemoveInSessionThread` -> `tr_torrentFreeInSessionThread`,
     torrent.rs:4666/4746) and session close (`closeImplPart1`, session.rs:6746-6753, `tr_torrentFreeInSessionThread` per
     torrent) both end in `freeTorrent`. The other `freeTorrent` call (torrent.rs:8527) is a test.
   - The window is the same as `get(id)` non-null. Ids are never reused (`add` uses `by_id_.len()`), so a stale slot
     cannot be revived.
3. **Deviation row present and accurate: MET.** DEVIATIONS.md:2383 `DEV torrents.003`. The id is free (.001 withdrawn,
   .002 used). The upstream refs check out: torrents.h:139 is `by_id_`, session.cc:346-350 is `WebMediator::clamp`,
   session.cc:2315-2317 is `addTorrent`. The row names the Rust-only addTorrent line, the new type, the lock argument, the
   None->0 equivalence and the last-owner argument. Every `[deviation: torrents.003]` anchor (session.rs:4414, 8596;
   torrents.rs:241, 445, 455; bandwidth.rs:539) is covered. Nit (N-5): the bandwidth.rs range is 539-570, not 539-571.

## Must-fix
None.

## Should-fix
- **SF-1: M1 and M3 have no run evidence.** The design (section 4) and the note (item 6) plan M1 (`remove` keeps the
  share) and M3 (`share()` builds a fresh node). The note records them as "not run (not requested)". From reading the
  tests I expect both to be killed. M1 by T1's `bandwidth_share(1).is_none()` (test :91-94), T2's `child_count() == 0`
  (:135-139) and the session test's last EXPECT (:163). M3 by T2's `is_node_of` (:109-115) and its limited clamp
  (`Some(0)`, :116-120). Under the correctness-first rule, run them in the next heavy slot. They take one `cargo test
  ... -- a91_r3` each. Alternatively, record the expected kills explicitly as "by inspection" in R3-note.md.
- **SF-2: ci-logs/a91-r3-mutation.log has no header.** The log holds only cargo output. It does not say which mutation
  ran, which line it changed, or that the change was reverted. It is consistent with M2: the failure is at test :152, the
  first EXPECT, `1000 vs 0`, and the two session-less tests pass. That matches the note's text, so I count it as credible.
  Prefix each mutation run with a line naming the mutation and the diff, as other cells' mutation logs do. Then the log
  stands on its own.

## Checks
### (a) Soundness under SB and TB
- **No curl-thread access to `tr_torrent` bytes remains.** The curl thread touches: the `torrents_` field of
  `tr_session` (an autoref `&tr_torrents`, now four Vec headers instead of three), the `bandwidth_shares_` Vec heap
  (read through `get`), the `Arc<Node>` count (atomic) and `Node` through `&Node` (Mutex: SharedReadWrite in SB, Cell in
  TB). The table's handle is its own `Arc` pointer copy (bandwidth.rs:567-569). It does not borrow `tr_torrent::bandwidth_`
  (torrent.rs:3070), so no session-thread Unique on the torrent is disabled or frozen. The SB/TB clean runs
  (ci-logs/miri-A91-R3-sb.log, -tb.log: 2 clean each) and the base demo agree.
- **Vec heap:** the session thread writes it only through `&mut tr_torrents` place borrows that end with their statement,
  under the lock. `RawVec`'s pointer is not retagged by a `&mut Vec`. The lock's happens-before orders the element retags
  on the two threads. Clean.
- **Arc refcount and drop on the curl thread:** the clone (atomic increment) and its drop (atomic decrement) are both
  taken under the session lock. The curl clone can never be the last owner: the table's handle lives until `remove`, and
  the torrent's field lives until the Box drop. Both need the same lock. So `Node::drop` (deparent, bandwidth.rs:151)
  never runs on the curl thread for a torrent node. The parent `Arc` upgraded inside `clamp` (bandwidth.rs:1108) is
  unchanged from the base.
- **No new `unsafe impl Send/Sync`.** The share is created on the session thread, and it is cloned and dropped inside
  the mediator call, as the base reached the same `Node` from that thread.
- **`&mut`-covered `tr_session` bytes: not removed, unchanged (N-1).** The curl thread still reads the `torrents_` field
  through `(*self.session_)`, as the base did with `get`. That is the RW-19b C6s argument, extended by one Vec header.
  R3 neither adds nor removes that exposure. See N-1 for the residual.

### (b) Clamp result identical in every case
- Live torrent: the share is the same `Arc<Node>` as `tor.bandwidth_`. `bandwidth_` is set once at construction and
  never reassigned, swapped or taken (grep: no `.bandwidth_ =`). Group or top re-parenting (`set_parent_shared`) relinks
  that node. `tr_bandwidth_share::clamp` calls the same `tr_bandwidth::clamp(&self)` that the base reached through
  `bandwidth()`. The result is identical, and the lock order (session lock, then `band_`, then `links_`) is unchanged.
- Id 0, an unknown id (>= len), a negative id (`as usize` gives a huge index) and a removed id all give `None`, so the
  result is 0. The base's `get` gave null for the same inputs (`id as usize`, torrents.rs:66-68), so it also returned 0.
- Between `add` and `set_bandwidth_share` there is no window: one block, the lock is held, nothing runs in between.
- The session test pins the live, unknown, -1 and removed cases through the production `web_mediator_.clamp`.

### (c) Unsafe accounting and SAFETY texts
- Production -1: the curl-thread `unsafe { (*tor).bandwidth().clamp(..) }` (base session.rs:4414-4415) is gone. The
  lookup `unsafe` (:4412) stays, with its text extended. The addTorrent line is inside the existing block. That is a
  different operation (a session-thread `&tr_torrent`), so the unsafe is not merely moved (D-685). torrents.rs and
  bandwidth.rs have 0 unsafe. Tests +2: `Box::from_raw` (test :43) and `tr_torrentRemove` (:156). The rest goes through the
  existing `torr`/`torr_mut` accessors (test_fixtures.rs:1208-1219), which are not new.
- session.rs:4411 SAFETY: true. The writers hold the same lock, and no torrent byte is read.
- session.rs:4414 comment ("drops in the arm, before `lock`"): true.
- Tests :41-42 SAFETY (`Box::from_raw`): true in both callers. Threads are joined, `share` is dropped (T2 :128), and the
  table slot is cleared.
- Tests :155 SAFETY (`tr_torrentRemove`): true. The `torr(tor)` borrow at :150 ends with its statement.
- **Trailing comment at session.rs:8596: acceptable, not misleading.** Its content is true. The `&tr_torrent` from
  `bandwidth__2` is shared and statement-long. It is formed on the session thread under the lock, which the `# Safety`
  contract (:8589) requires of the caller. "No `&mut` to tor live" is the contract's "no other reference to it live". The
  two-phase `&mut` receiver borrow of `torrents_` does not overlap `tor`'s allocation. The block's own SAFETY at :8593
  still covers the line: it says "tor a live torrent of it", and the table borrow is a place borrow that ends with its
  statement, which holds for each statement. So the block is not left without a justification. The trailing comment
  only adds the aliasing detail that review SF-3 asked for. It is labelled `SAFETY (A91 R3)`, not `// SAFETY:` above an
  `unsafe`, so it does not pose as a site comment, and count-unsafe passed (note). The one cost is style: the
  justification is split over two lines and lands on a very long line. The COORD should keep the rest
  "fold into session.rs:8593" (outside the grant) on the A91 rest list, so a later grant moves the text above the block.

### (d) Do the tests pin the form?
- **The SB base demo is credible.** The UB is at test :65:21, `t.bandwidth()` on the session thread right after wait 2.
  The curl-side `&mut` retag popped `t`'s tag ("tag does not exist in the borrow stack"). That is exactly what design 3.3
  and review SF-4 predicted.
- **The TB base demo is credible.** The UB is a write to torrent.rs:2628 (`set_dirty`'s `is_dirty_`, through
  `use_speed_limit` at :66) after the foreign read froze `t`. That is the case review SF-4 predicted.
- **The fixed form is clean in both models** (2 clean each).
- The "3 clean" / "2 clean" counts in the base-demo summaries include rows from earlier runs: the miri.sh results file
  is appended across runs (scripts/miri.sh:84-86). The FAIL rows are this run's. That is not an inconsistency.
- M2 is killed (SF-2 covers the log header). M1 and M3 are expected to be killed but have not run (SF-1).
- **Survivor by construction (N-2):** reverting session.rs:4412-4415 to `get(id)` + `bandwidth()` passes every test.
  Miri cannot run the session, so only the hand base demo shows the difference. The Miri test pins the production
  pieces (`bandwidth_share`, `tr_bandwidth_share::clamp`), not the mediator's own call. The note records this.

### (e) Lines touched vs. grant
- torrents.rs: field 241-242 and `new` 250 (base 237-248); clear 445-446 and new block 455-469 (base 441-470). Inside.
- session.rs: 4411-4412 and 4414-4415 (grant 4410-4415). 8596, inserted between base 8595 and 8596 (grant 8594-8597). Inside.
- bandwidth.rs: +32 lines after 536, no existing line changed. Inside.
- New test file. tests/mod.rs: one added line, at :388 (rustfmt sorted it, rather than appending after 455). Still one line.
- The diff touches no other production file. `//|` lines did not move.

## Notes
- **N-1 (residual, pre-existing, out of R3 scope).** C6s covers only the mediator's own access: no `&mut tr_session` is
  formed through `session_`. Other session-thread code still forms a whole-session `&mut tr_session`, for example
  rpcimpl.rs:331 `session_mut`, with 38 uses, including rpcimpl.rs:889 `session_mut(session).torrents()`. Wherever that
  happens without the session lock, and overlaps a curl-thread `&tr_torrents` read, it is the same SB pattern on
  `tr_session` bytes that BUG-94 R3 removed for `tr_torrent` bytes. R3 does not change it. Its byte footprint grows by
  one Vec header. File it as a C6s follow-up, not against R3.
- **N-2.** No automated test fails if the production clamp is reverted to the base form (see (d)). A cheap guard would be
  a source-text check in the gate that `WebMediator::clamp` contains no `.get(` or `bandwidth()`. That is optional.
- **N-3.** `tr_torrents` derives `Clone` (torrents.rs:236). Cloning the table would now copy the shares: extra node owners,
  which delay deparent. No production code clones it (grep). Keep that in mind if a clone is ever added.
- **N-4.** The session test calls `web_mediator_.clamp` and `tr_torrentFindFromId` from the test thread while the session
  thread runs. That is the existing fixture pattern: cargo only, not Miri, and the clamp takes the lock.
- **N-5.** Nit: the DEVIATIONS row and the note give bandwidth.rs:539-571. The added lines are 539-570 (571 is an
  existing `//|`).
