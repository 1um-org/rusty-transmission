# A91 R3 (BUG-94): implementation note

Coder: opus R3 coder, COORD 102. Branch A91-R3. Design 4cf98481, review 819948e2.
Commits: c6549e85 (code + tests), 0055c811 (DEVIATIONS row torrents.003).
**Not built or run.** This task had no heavy slot (no cargo, no docker). Every check below is for the follow-up worker.

## What changed (form C of R3-design.md, with every review fix)
- bandwidth.rs:539-571 (added only, no existing line changed): `tr_bandwidth_share` (wraps a second `Arc<Node>` handle;
  manual `Clone`/`Debug`; **only `clamp(dir, n)`**, plus `#[cfg(test)] is_node_of`) and `tr_bandwidth::share()`. MF-1:
  nothing reaches `allocate`, `peer_`, `set_parent*` or `notify_bandwidth_consumed` through the share.
- torrents.rs: field `bandwidth_shares_` (241-242, named per review N-7), `new` (250), `remove` clears the slot right after
  `by_id_[id] = null` (445-446), new block `set_bandwidth_share` / `bandwidth_share` (455-469; a negative or unknown id gives
  `None`, as `get` gives null).
- session.rs `addTorrent` (8596, one added line in the existing unsafe block, right after `add`):
  `(*this).torrents_.set_bandwidth_share(id, (*tor).bandwidth__2().share());`.
- session.rs `WebMediator::clamp` (4411-4415): the lookup is `torrents_.bandwidth_share(torrent_id)` under `lock`, then
  `match tor { None => 0, Some(tor) => tor.clamp(TR_DOWN, byte_count) }`. The curl-thread `(*tor).bandwidth()` unsafe is gone.
  `//|` lines did not move.
- OWNER conditions (D-647): (1) the curl thread reads only the table's Vec and the Arc count, and clamps through `&Node`
  (`band_`, `links_` mutexes). The table read happens under the session lock, which both table writers (addTorrent from
  `tr_torrent::init`, remove from `tr_torrentFreeInSessionThread`) also hold. That is the same serialization as upstream's
  clamp. (2) The share is registered in the same unsafe block as `add` and cleared in the same `remove` call as `by_id_`.
  (3) DEVIATIONS row torrents.003 (p6-fix), which also names the addTorrent line and the new type.

## Unsafe count (my count; scripts/count-unsafe.sh run on the worktree, rc 0, every unsafe has its SAFETY line)
- Production **-1** (session.rs 261 -> 260 keyword sites; the old :4414-4415 block is gone). bandwidth.rs and torrents.rs: 0.
- Tests **+2** (OWNER allowed +6): `Box::from_raw` in the shared helper `remove_and_free` (used by both Miri tests), and
  `tr_torrentRemove` in the session test. The tests reach torrents through the existing safe accessors `torr`/`torr_mut`
  (test_fixtures.rs:1208-1219). The cross-thread hand-off uses an address as `usize` (as bug91_regress.rs does), and the
  curl side is the scope's own thread, so no `unsafe impl Send/Sync` is needed.

## Tests (crates/libtransmission/src/tests/a91_r3_bandwidth_share.rs; one line appended to tests/mod.rs)
- `a91_r3_miri_mediator_read_races_session_setters`: session-less, Miri. A spawned "session thread" holds one `&mut tr_torrent`
  (`torr_mut`) and uses it before and after each read. The scope thread plays the curl thread and runs the production read
  `torrents.bandwidth_share(1).map_or(0, |s| s.clamp(TR_DOWN, 1000))`. There are 4 barrier waits. Asserts: limited -> 0;
  unlimited, with parent limits off via `t.bandwidth().honor_parent_limits(TR_DOWN, false)` (SF-2: the no-op
  `tr_torrentUseSessionLimits` was dropped) -> 1000; the share is `Some` before remove and `None` after it. SF-1: the torrent
  gets `init_id` (in `add_like_session`, before `add`, with the id asserted equal to what `add` returns), so `remove`'s
  `get(id) == tor` assert holds.
- `a91_r3_miri_share_is_the_torrent_node_and_leaves_with_the_entry`: session-less, Miri. The torrent node is parented under
  a group node `top`. Checks: the table's share `is_node_of` the torrent's `bandwidth_`; it clamps to 0 while limited and to
  1000 after `use_speed_limit(false)` through the torrent; ids 2 and -1 give `None`; after remove the share is `None`; after
  the free `top.child_count() == 0` (the deparent timing is unchanged).
- `A91R3Test_a91_r3_session_web_mediator_clamp_follows_the_table` (TEST_F on SessionTest; cargo only, needs libevent): this
  is MF-2. It calls the production `this.session().web_mediator_.clamp`: live unlimited torrent -> 1000, `id + 1` -> 0,
  `-1` -> 0. Then `tr_torrentRemove`, a wait until `tr_torrentFindFromId` is `None`, and clamp(id) -> 0.
- Differences from the design (tests only): the share is taken from the Box before `Box::into_raw`, and `init_id` runs before
  `add`. That way the helper needs no unsafe. Production order is add, share, init_id.

## Commands for the follow-up worker (heavy slot needed; from /Users/amartins/Desktop/1um/rusty-transmission/target/wt/A91-R3)
1. Build and own tests:
   `scripts/dev.sh cargo test -p libtransmission --lib -- a91_r3 torrents_test bandwidth webseed rw10 bug72 bug91 2>&1 | tee ci-logs/A91-R3-tests.log`
   Expected: the 3 a91_r3 tests pass, and nothing else fails.
2. Lint for the touched files: `scripts/dev.sh cargo clippy -p libtransmission --tests 2>&1 | tee ci-logs/A91-R3-clippy.log`
   (no new warning in bandwidth.rs/torrents.rs/session.rs/tests/a91_r3_bandwidth_share.rs) and
   `scripts/dev.sh cargo fmt -p libtransmission -- --check` (look only at the hunks of these files).
3. Unsafe gate: `scripts/count-unsafe.sh` (rc 0; session.rs 260, tests/a91_r3_bandwidth_share.rs 2).
4. Miri, fixed form, SB and TB (both must be `clean` for the two `a91_r3_miri_` tests):
   `MIRI_ONLY=a91_r3_miri scripts/miri.sh a91_r3_bandwidth_share 2>&1 | tee ci-logs/miri-A91-R3-sb.log`
   `MIRI_TREE=1 MIRI_ONLY=a91_r3_miri scripts/miri.sh a91_r3_bandwidth_share 2>&1 | tee ci-logs/miri-A91-R3-tb.log`
   (Without MIRI_ONLY the session test would also be selected; it classifies as `ffi:` because of libevent. That is not a failure.)
5. **Base demonstration by hand (review SF-4; temporary edit, never committed).** In
   `crates/libtransmission/src/tests/a91_r3_bandwidth_share.rs`, replace exactly the line
   `        let read = || torrents.bandwidth_share(1).map_or(0, |share| share.clamp(TR_DOWN, 1000));`
   with the base form of the mediator's read (upstream's `get(id)` then `tor->bandwidth().clamp`, no unsafe needed):
   `        let read = || { let tor = torrents.get(1); if tor.is_null() { 0 } else { torr_mut(tor).bandwidth().clamp(TR_DOWN, 1000) } };`
   then run
   `MIRI_ONLY=a91_r3_miri_mediator scripts/miri.sh a91_r3_bandwidth_share; cp target/linux-nightly/miri-out/tests__a91_r3_bandwidth_share__a91_r3_miri_mediator_read_races_session_setters.txt ci-logs/miri-A91-R3-base-demo.log`
   and for TB
   `MIRI_TREE=1 MIRI_ONLY=a91_r3_miri_mediator scripts/miri.sh a91_r3_bandwidth_share; cp target/linux-nightly/miri-out/tests__a91_r3_bandwidth_share__a91_r3_miri_mediator_read_races_session_setters.txt ci-logs/miri-A91-R3-base-demo-tb.log`
   (miri.sh exits 1 on UB; that is expected here). Then restore the file with
   `git checkout -- crates/libtransmission/src/tests/a91_r3_bandwidth_share.rs`.
   Expected under SB: UB at the session thread's first use of `t` after wait 2 (`t.bandwidth()`), because the curl-side
   `&mut` retag popped its tag ("tag does not exist in the borrow stack"). Under TB, record what Miri prints (review SF-4).
   Quote the first `error: Undefined Behavior` line of each log here.
6. Mutations (cargo, item 1's command, each reverted after its run):
   M1 drop the clear in `remove` (torrents.rs:446) -> both Miri tests (`is_none`, `child_count`) and the session test's
   last EXPECT fail. M2 drop the addTorrent line (session.rs:8596) -> the session test's first EXPECT fails (clamp 0 for a
   live torrent). M3 make `share()` build a fresh node -> `a91_r3_miri_share_...` fails (`is_node_of`, limited clamp).
   Survivor by construction: reverting clamp to `(*tor).bandwidth()` gives the same results. Only Miri (item 5) sees it.

## Rests and open risks
- SF-3: the SAFETY text of the addTorrent block is session.rs:8593, which is outside the line grant (8594-8597). The
  justification therefore sits as a trailing `SAFETY (A91 R3):` comment on the added line 8596 (the `&tr_torrent` is
  shared, on the session thread under the session lock, with no `&mut` to tor live, and it ends with the statement).
  Folding that text into 8593 is a rest: session.rs:8593, outside the grant.
- The deviation anchor at session.rs:8596 is a trailing comment on the same line, not a line above it (one-line grant).
- Untested by any run: compile, clippy, the session test's `1000` (it assumes the fixture session has no download speed
  limit; the quiet defaults set none), and the Miri SB/TB outcomes.
- A torrent still in the table when the table drops keeps its node alive until then. That cannot happen in production:
  every torrent leaves through `remove` before it is freed.
- Build dirs: none created or deleted by this task.

## Results (worker, heavy slot A3; commit of the format fix fe3a8641)
All run from this worktree; upstream/ synced with the rulebook rsync (untracked, not committed).
- Build + tests: `scripts/dev.sh cargo test -p libtransmission --lib -- a91_r3 torrents_test bandwidth webseed rw10 bug72 bug91` rc 0,
  43 passed, 0 failed (3 a91_r3 tests ok). Log ci-logs/A91-R3-tests.log. No compile error; no production line changed by the worker.
- Clippy: `scripts/dev.sh cargo clippy -p libtransmission --tests` rc 0, 0 warnings (ci-logs/A91-R3-clippy.log).
- fmt: first `cargo fmt -p libtransmission -- --check` rc 1 (ci-logs/A91-R3-fmt.log): only the new test file (formatting) and the
  `mod.rs` line (rustfmt wants it sorted after a44_char_regress, so the appended line moved: same line). Fixed by `cargo fmt`;
  re-check rc 0. Commit fe3a8641.
- Unsafe: scripts/count-unsafe.sh rc 0: session.rs 260 (port 261: production -1), a91_r3_bandwidth_share.rs 2 (tests +2).
- Miri SB: `MIRI_ONLY=a91_r3_miri scripts/miri.sh a91_r3_bandwidth_share` rc 0, 2 clean (ci-logs/miri-A91-R3-sb.log).
  Miri TB: `MIRI_TREE=1 ...` rc 0, 2 clean (ci-logs/miri-A91-R3-tb.log).
- Base demo (temporary edit, reverted with `git checkout --`, git diff empty): `MIRI_ONLY=a91_r3_miri_mediator scripts/miri.sh ...` rc 1,
  SB: `error: Undefined Behavior: trying to retag from <176606> for SharedReadWrite permission at alloc61106[0x0], but that tag does not exist in the borrow stack for this location`
  (ci-logs/miri-A91-R3-base-demo.log). TB rc 1: `write access through <175583> at alloc61166[0x699] is forbidden @ torrent.rs:2628:1`
  (ci-logs/miri-A91-R3-base-demo-tb.log). The edit used rustfmt's multi-line form of the read in place of the note's one-liner.
  miri.sh appended to the tracked ci-logs/miri-p4.log; reverted with git checkout.
- Mutation M2 (line session.rs:8596 commented out, reverted afterwards): `cargo test ... -- a91_r3` rc 101; the session test FAILS:
  `Expected: (1000) == (this.session().web_mediator_.clamp(id, 1000)), actual: 1000 vs 0`; the 2 Miri-tests pass (they are session-less). ci-logs/a91-r3-mutation.log.
- Not run: mutations M1 and M3 (not requested).
