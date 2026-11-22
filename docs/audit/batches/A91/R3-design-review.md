# A91 R3 (BUG-94): design review of R3-design.md (form C, "share in the table")

Reviewer: opus design reviewer, COORD 102. Base: A91-R3 at 4cf98481 (code at 34b6d4e3). Read-only review: no cargo/docker.
Code refs are to the worktree `crates/libtransmission/src/`.

**Verdict: accept with fixes.** Form C is sound under SB and TB and keeps clamp's result in every case checked. Two
must-fix items: the handle's API is wider than the curl thread may use (OWNER condition 1), and nothing in the test
plan exercises the production `WebMediator::clamp` wiring (mutation M2 survives).

## OWNER conditions (COORD 102 request)
1. **Serialized like upstream; every exposed field safe under that: PARTLY MET -> must-fix MF-1.**
   - Met for the clamp path. Lookup and clone run under the session lock (session.rs:4408 `unique_lock`, kept as the
     first statement), exactly where upstream's clamp takes it. Table writes run under the same lock:
     `addTorrent` (session.rs:8592-8597) is called from `tr_torrent::init` (torrent.rs:5245-5247) while
     `init_dirs_`'s `_lock` is held. `remove` (torrent.rs:4304) runs under the `lock` taken at torrent.rs:4271, which is held to the end of
     `freeTorrent` (Box drop at :4318). The band state the clamp reads (`Node::band_`, bandwidth.rs:496) and the
     parent link (`links_`, :497) are `Mutex`es. The session-thread setters (`set_speed_limit`/`use_speed_limit`,
     torrent.rs:532-555, and `tr_torrentUseSessionLimits`, :3683) take no session lock in upstream either. They are
     serialized with clamp by the node mutex, which is at least as strict as upstream.
   - Not met for the API as designed. `tr_bandwidth_share::bandwidth(&self) -> &tr_bandwidth` hands out every
     `&self` method of `tr_bandwidth`. That includes `allocate` (bandwidth.rs:962) -> `allocate_bandwidth`, which
     upgrades `peer_` (bandwidth.rs:870-872, a `WeakPtr<tr_peerIo>`, not thread-safe), and `set_parent_shared` (:794),
     `notify_bandwidth_consumed` (:1089). The design's doc comment ("only `&tr_bandwidth` is handed out; the node state
     behind it is mutex-protected") is therefore not a safe-to-read argument for `peer_`.
2. **Register/clear at the same points as the table entry: MET.** Register goes in the same `unsafe` block, directly
   after `torrents_.add(tor)` (session.rs:8595), under the init lock. Clear goes inside `tr_torrents::remove`, right
   after `by_id_[tor_id] = null` (torrents.rs:441), in the same `&mut` call under the free lock. The curl thread reads
   only under that lock, so it cannot see one entry without the other. It sees a share for exactly the span in which
   `get(id)` was non-null. `addTorrent` and `remove` are the only production writers (grep: session.rs:8595, torrent.rs:4304).
   The BUG-86 removal during init goes through the same `freeTorrent`.
   (Test fixtures in torrents_test.rs:373/447/510 call `add` without a share. That is harmless: no mediator there.)
3. **Deviation row planned: MET** (design section 5 "Records"). Free ids at this base: `torrents.003` (only .001
   withdrawn and .002 exist, DEVIATIONS.md:595-637) and `bandwidth.011` (.010 is the last). The row must also name
   the session.rs `addTorrent` Rust-only line, which upstream does not have.

## Must-fix
- **MF-1 (condition 1): narrow the handle to `clamp`.** Replace `tr_bandwidth_share::bandwidth()` with
  `pub(crate) fn clamp(&self, dir: tr_direction, n: usize) -> usize { self.0.clamp(dir, n) }`, and clamp in session.rs
  as `Some(tor) => tor.clamp(TR_DOWN, byte_count)`. That way the curl thread can reach only `band_` and `links_`
  (bandwidth.rs:1058-1076), never `peer_`. T1/T2 then use `share.clamp(..)`. For the "same node" check in T2, use a
  `#[cfg(test)]` accessor, or compare `get_desired_speed` through a `#[cfg(test)] fn bandwidth()`. Production unsafe
  is unchanged.
- **MF-2: pin the production wiring with a session-level cargo test (not Miri).** T1/T2 test only
  `tr_torrents::bandwidth_share` and `tr_bandwidth::clamp`. If clamp at session.rs:4412-4415 were reverted to
  `(*tor).bandwidth()`, or the `addTorrent` registration were dropped (M2), every planned test would still pass. M2
  is a total webseed stall: clamp returns 0 for every live torrent, and web.rs:338 pauses each transfer forever.
  Session fixtures already exist (torrent_test.rs, bug91_regress.rs; `web_mediator_` is a pub field,
  session.rs:3696). Add T3 (cargo only): create a session and a torrent, then check
  `(*session).web_mediator_.clamp(id, 1000) == 1000` (unlimited), `clamp(unknown_id, 1000) == 0`, and, after removing
  the torrent, `clamp(id, 1000) == 0`. This kills M2 and an M1 variant at the production level, and it pins OWNER
  condition 2. The design then records M2 as killed, not as a survivor.

## Should-fix
- **SF-1: test unsafe count.** "+6" covers only T1 as listed, and T1 as listed is incomplete. Before
  `torrents.remove(&*tor, 0)` it needs `(*tor).init_id(id)`, because `remove` asserts `get(tor.id()) == tor`
  (torrents.rs:432-435), as torrents_test.rs:373-377 does. T2 needs its own `Box::into_raw`/`init_id`/`&mut *tor`/
  `&*tor`/`Box::from_raw` sites. Expect about +10 to +11 sites (plus T3). Recount per site in the note.
- **SF-2: T1 step `tr_torrentUseSessionLimits(t, false)` is a no-op on a session-less torrent.**
  `tr_isTorrent` is false when `session` is null (torrent.rs:3125-3129), so it logs a warning and returns
  (torrent.rs:3309-3315). The `b == 1000` assert holds only because `use_speed_limit(false)` follows and there is no
  parent. Drop the call, or use `t.bandwidth().honor_parent_limits(TR_DOWN, false)`, so the test does what it says.
- **SF-3: SAFETY text in `addTorrent`.** The added `(*tor).bandwidth__2().share()` forms a `&tr_torrent` on the
  session thread. The extended text should say that this shared borrow ends with the statement and that no `&mut`
  to `tor` is live, which the `# Safety` contract at session.rs:8589 covers. "Like `add`" covers only the table borrow.
- **SF-4: base demonstration.** It is credible for SB. The curl-side `&mut *tor` retag in `bandwidth()`
  (torrent.rs:514-516) is a write through the raw parent tag, which pops `t`'s Unique, and the session thread's next
  use of `t` is reported. The barriers give happens-before, so Miri reports no data race, only the aliasing error.
  Under TB the barriers keep the windows apart, so the protector case is not shown. Any TB report would come from the
  foreign read freezing `t` before its later `is_dirty_` write (torrent.rs:2626-2628). Record what Miri prints. Keep
  the raw log under ci-logs and quote its first error line in the note, as other R-items do. A mental "expected UB"
  is not enough.

## Notes
- **N-1 (check 1, tr_session bytes).** "Touches no byte of `tr_torrent`" holds: the table's handle is its own
  `Arc` pointer copy, not the `bandwidth_` field bytes (torrent.rs:3070). The curl thread still reads the
  `torrents_` field of `tr_session` (Vec headers, now one more) through the C6s place access. That exposure is
  unchanged from the base and stays under RW-19b C6s. It is not a regression, but the design should say so instead
  of implying that no session bytes are read.
- **N-2 (Arc on the curl thread).** The clone and its drop are atomic refcount operations under the lock. The clone
  can never be the last owner: the table's handle lives until `remove`, which needs the same lock. So `Node::drop`
  (deparent, bandwidth.rs:151) never runs on the curl thread for the torrent node. Parent nodes are upgraded
  temporarily inside `clamp` (bandwidth.rs:1076), exactly as in the base. No new `unsafe impl`: the share is
  `!Send`, because `WeakPtr<tr_peerIo>` is Send only for Send+Sync T (shim/ptr.rs:301), but it never crosses a thread
  boundary by type. It is created and dropped inside the `MediatorRef` call (web.rs:214-218), as the base reached the node.
- **N-3 (check 2, node replacement).** `bandwidth_` is written once (torrent.rs:401), and no production code
  assigns, swaps, replaces or takes it (grep). Group re-parenting (`set_bandwidth_group`, torrent.rs:6981-7005, and
  init :5007) calls `set_parent_shared`, which relinks the same `Arc<Node>`. Magnet->metainfo
  (`set_metainfo_install_`/`set_metainfo_session_`, torrent.rs:5260-5300) and set_location do not touch the table or
  the node. The share cannot go stale.
- **N-4 (check 6, lifetime).** No in-flight clamp can use a removed torrent's limits: the clone is taken and
  dropped under the lock that `remove` needs. Deparent timing is unchanged, because `remove` precedes the Box drop
  (torrent.rs:4304 -> :4318), so the torrent's field is still the last owner. T2's `child_count() == 0` pins this.
- **N-5 (check 3, structure).** clamp keeps lock -> lookup -> null test -> `clamp(TR_DOWN, ..)` with all `//|`
  lines in place. `tor` is moved into the match arm and drops there, before `lock`. The `addTorrent` line is Rust-only
  and sits between `add` and `init_id`. Neither move changes an observable effect.
- **N-6 (check 4).** Production −1 is real: the curl-thread deref at session.rs:4414-4415 goes. The new
  `(*tor).bandwidth__2()` lies inside the existing session-thread block. That is a different operation on a
  different thread, so the unsafe is not merely moved (D-685 satisfied).
- **N-7.** Rename the table field from `bandwidth_` to `bandwidth_shares_`, so it does not read as
  `tr_torrent::bandwidth_`. `#[repr(C)]` on `tr_torrents` has no offset/size users (grep), so the extra field is fine.
