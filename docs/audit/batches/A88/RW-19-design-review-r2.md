# RW-19 design review r2 (A88, worker 88-R2 opus; no code, no build)

Reviewed: `RW-19-design.md` at c4730990 (branch A88-RW19; the code is `port` b04c6882, `git diff port HEAD` touches
docs only). Lines are of that base, `crates/libtransmission/src/` unless named. Checked against the code, the r1 review
(def6f222), the RW-19 entry and its Adds, D-19037 D-19032 D-19027 D-19020 D-19013 D-19011 D-19008 D-6931 D-685 D-690,
`scripts/count-unsafe.sh` (counts `unsafe` keywords in crates/*/src outside shim; tools/ is not counted).

## Verdict: FIX (narrow)

0 BLOCKER, 0 HIGH, 3 MEDIUM, 5 LOW. Every r1 finding is resolved or its disagreement holds on the code (sec. A). The
staged items are sound (no new `&mut` live across a re-entrant call; sec. B). Production unsafe goes down: **-4**, not
-5, after rebooking the S4 Stop dedupe as a merge (L1); range -4..-3. The three MEDIUMs are gaps a code worker cannot
close from the note alone: an unpinned emit at two of the three blocklist sites (M1), an under-specified raw
`tr_torrentSetLocation` that can silently drop the `TR_LOC_MOVING` store (M2), and an S3 split that re-derives a
stored session pointer from `&mut self` against the note's own C3 (M3). r3 needs only these; the LOWs may be resolved
inline by the code worker.

## A. r1 findings

| r1 | status | evidence |
|---|---|---|
| B1 | resolved; r2's disagreement (-5 not -9) is right on the code | Stop today = 6 keywords: tr_torrentStop :4580 lock block, :4590 closure block; stop_ptr :4596 fn, :4601 lock, :4603 field block, :4610 closure. After S4 at most 5 (stop_mut lock, stop_by_id closure, raw fn + lock + field), so the Stop side is -1 at best, never r1's implied -3. r1's -9 also counted S1's two `addTorrent` merges (-2), which r1 itself said to book apart, and left out H4's +1. Real removals: S1 -2 (owner Drop :3667 + tr_peerMgrFree fn :4021 and block :4024 -> one PeerMgrBox Drop) +1 (addIncoming fn), S2 -6, S6 -3 (R1b + sess_get! :325-339). Base re-derived: -4 (L1) to -5. |
| H1 | resolved (items 26-28 LEFT RW-19b; inout.rs:545 in S4 via `stop_mut`, 0 unsafe) | inout.rs:545 `tr_torrentStop(tor)` in safe `tr_ioWrite`; adapting it to `tor.stop_mut()` keeps today's form, no worse |
| H2 | resolved | peer_mgr.rs:4012 casts `torrents()`/`blocklist()` (`&mut self`, session.rs:1976, :2265); `addr_of_mut!` on `session` = `this_ptr` (session.rs:8330, root of Box::into_raw) keeps the root tag; 0 unsafe |
| H3 | resolved (C3 rewritten; item 30 LEFT to RW-27, R4) | torrent.rs:4896 `self as *mut Self` under `init_dirs_(&mut self)` |
| H4 | partial disagreement holds; item 32 LEFT is acceptable | after a raw `load`, `(*this).update_scheduler()` (session_alt_speeds.rs:555) still forms `&mut self` -> `check_scheduler` (:618) -> `set_active(&mut self)` (:455, :640) -> `set_active__2(self as *mut Self)` -> mediator `is_active_changed` (session.rs:6177) -> inline `(*session).update_bandwidth` (`&mut tr_session` over the inline `alt_speeds_`, :3692): a write through the root over a protected `&mut tr_session_alt_speeds`. Same from the four setters (:343, :364, :384, :404 via update_scheduler; callers session.rs:6323, :6348, :6372, :6397), tr_sessionUseAltSpeed (:6419) and on_now_timer (:4961). The class is the 8 methods named; the forced path in load is the only one fixed in S3. See L5 for the home. |
| M1 | resolved (G2 rebuilt; M2/M2b plausible kills) | callback fires on every load (force=true; session.rs:6195-6205 calls `alt_speed_active_changed_func_` unconditionally); `tr_sessionGetRPCPort` reads `rpc_server_` (:7614-7616) |
| M2 | resolved (G1 records `contains(&A)`, M1b) | `Blocklists__Blocklist::contains` returns false when `!is_enabled_` (blocklist.rs:1072-1076); `set_enabled` loop then emit (:1228-1235). Credible kill. See L3 for the fixture. |
| M3 | resolved | `session_lock()` owns an Arc clone, no borrow (session.rs:2026-2030) |
| M4 | resolved | only caller of `Blocklists::set_enabled` is session.rs:2283; wrapper kept until S6 (rpcimpl.rs:1792) |
| M5 | resolved (list complete as far as grep shows; impls: timer_ev.rs:62, port_forwarding.rs:654, ip_cache_test.rs:63, dht_test.rs:756, handshake_test.rs:1272, tools/difftest/src/lib_dht.rs:106; session_modes.rs:570-572 `timer_maker(&mut self)`) | precondition "create mutates no maker state" holds for the mocks read (each builds a timer from an Arc/Rc clone or delegates) |
| M6 | resolved (per-fn table) | daemon calls verified: daemon.rs:65 Set, :69 ReloadBlocklists, :73 GetConfigDir, :77 ConfigDirIsContended, :85 SetRPCCallback, :89 LoadTorrents, :102/:765/:959 Close; lock before reference: :5982 GetPeerPort, :7090 IsPexEnabled |
| M7 | resolved (gates and two Miri tests named) | |
| L1-L4 | resolved | |

## B. Soundness per stage (traced on the code)
- S1: one owner, `Box::from_raw` once; `(*this).peer_mgr_ = None` at :6753 drops through the field place, as today.
  Raw `addTorrent` removes the protected `&mut tr_session` across `tr_peerMgrAddTorrent`; the new derefs go into the
  three existing blocks (C5). `addIncoming` callers (:4507, tr_utp.rs:185, tests) already sit in unsafe. Sound. The
  pointer that tr_utp.rs:185 passes is the utp user data set by `initImpl` (M3).
- S2: the field has exactly the sites :3682, :8298, :8324-8325 and the `&mut` IntoMediator impl (announcer_udp.rs:1754);
  `Box<dyn ..>` impl at :1749 serves the new call. Getters wrap `&self` members; no daemon/tools caller (grep). Sound.
- S3: no `&mut tr_session` across setSettings__2, load or rpc load/start; the emit runs with `&Blocklists` only, and
  its only production observer (`on_blocklists_changed`, peer_mgr.rs:3807-3830) forms no `&mut tr_session`. Sound,
  except the stored utp pointer (M3).
- S4/S6: by-id helpers keep today's `run_for_torrent(_with)` shape (torrent.rs:4333-4359); `&mut self` callers are no
  worse (items 24, 28 LEFT). Sound; the SetLocation body is under-specified (M2).
- S5: `&mut` -> `&` on the maker only; sound under its stated precondition.
- S6: setter parameter raw, per-expression `session_mut`; `rpcNotify` already outside any `&mut` (rpcimpl.rs:2109).
  Sound.
- Behaviour: none, given M2. Stage order holds (rpcimpl.rs/announcer_udp.rs only in S6; no crates/daemon edit: none of
  the changed fns is called there, grep).

## MEDIUM

### M1. The blocklist emit moves at three sites; G1 pins one, and does not name which
S3 rewrites `set_blocklist_enabled` callers at session.rs:5508 (inside setSettings__2, reached from tr_sessionSet and
init) and :7483 (`tr_blocklistSetEnabled`); S6 rewrites rpcimpl.rs:1792 (RPC `session-set`). Each becomes two
statements (`set_blocklist_enabled_quiet` + `emit_changed`). A dropped or misplaced emit at any one site changes
behaviour (peers are not re-checked against the lists) and nothing catches it: rw18_regress traces
`blocklist=` (:5509) but not the emit; G7 checks the RPC changed-callback, not the observer; G1 gives no entry point.
Required change: G1 names its entry (`tr_blocklistSetEnabled`), and two variants use the same observer fixture through
`tr_sessionSet({"blocklist-enabled": true})` (stage 3) and RPC `session-set` (stage 6). Mutations: emit removed at
:5508 (resp. rpcimpl.rs:1792 after S6's form is applied to the mutant, or the base row's emit removed inside
`Blocklists::set_enabled` for the base run), each expected to leave the observer unrun.

### M2. Raw `tr_torrentSetLocation` is under-specified; the `TR_LOC_MOVING` store can be lost unseen
Today the store is in `set_location(&mut self)` (torrent.rs:5392), before the scheduled move, and the C-API checks
`location` (:5420, :5423) after `tr_isTorrent`. The note says `set_location_by_id` holds "today's
`run_for_torrent_with` block" and the raw C-API does `tr_isTorrent_ptr`, the session/id block, then
`set_location_by_id`; it never says where the MOVING store and the two location checks go, and S6 removes
`set_location` (the only holder of the store). If the store stays out of `set_location_by_id`, a caller off the session
thread no longer reads MOVING until the move ends (behaviour change, D-690). Nothing pins it: move_test.rs:363ff
waits for DONE, G5 checks DONE on return.
Required change: state the body: `set_location_by_id(session, id, location, move_from_old_path, setme_state)` does the
MOVING store first, then today's block; raw `tr_torrentSetLocation` keeps the order tr_isTorrent, location present,
location non-empty, then the session/id read. Add a golden G5b: call `tr_torrentSetLocation` off the session thread
while a `run_in_session_thread` task holds the session thread (released by a channel after the check); expect
`TR_LOC_MOVING` on return. Mutation: the store removed; expected kill: the initial value.

### M3. S3's initImpl split keeps the utp user-data session pointer derived from a protected `&mut self`
`initImpl` ends with `tr_utp_init(self as *mut tr_session)` (session.rs:5249), which stores the pointer as libutp user
data (tr_utp.rs:360, `utp_context_set_userdata`); `utp_on_accept` reads it back (tr_utp.rs:221) and calls `addIncoming`
(:185), the receiver S1 makes raw to fix provenance and protection. A pointer derived from a protected `&mut self` is
the H3/C3 class: the next use of the root invalidates it. S3 turns exactly this line into `initImpl_tail(&mut self)`,
re-deriving it from `&mut self` and contradicting C3 ("stored pointers must be taken without a reference").
Required change: no tail. The caller at :4928 calls `tr_utp_init(session)` with the root inside its existing block,
after `setSettings`, before `drop(lock)`. Unsafe: the tail block is gone and the call joins an existing block: book 0
(merge, D-685), not -1. Simplest form for the head: return only the guard; the caller passes `&data.settings`
(an elided `&tr_variant` return would be tied to `&mut self`).

## LOW (the code worker may resolve these inline)
- L1. S4 Stop dedupe: the two closure blocks that call `stop_now` (torrent.rs:4590, :4610) become one block in
  `stop_by_id` reached from both callers: that is moving into a helper (D-685), book 0. S4 = +2, total **-4**
  (production 1238 -> 1234), range -4..-3. Record that figure in the S4 commit note and the budget table.
- L2. Raw `tr_torrentVerify`/`tr_torrentSetLocation` must keep `tr_return_if_fail!` (a warn per failed check):
  torrents_test.rs:143 and :248 count one log line each. Keep the logged text equal to today's (`tr_isTorrent(tor)`,
  torrent.rs:3228 stringifies the expression), e.g. a local `tr_isTorrent` taking `*const tr_torrent`, or note the text
  change as a DEVIATIONS row.
- L3. G1 fixture: loading the rule set also emits `changed_` (blocklist.rs:1250, :1369); register the observer after the
  load or assert on the last record. G2: also record the callback's `is_active` argument; it pins `settings_ = settings`
  before `set_active__2` inside the raw `load` (session_alt_speeds.rs:553-561), which S3 rewrites and nothing pins now
  (mutation: the assignment moved below `set_active__2`).
- L4. Sec. 6 file list: `tests/rw19_regress.rs` is edited in S4 (G4, G5: `tr_torrentStop`/`tr_torrentSetLocation`
  become `unsafe fn(*mut)`) and S6 (G6: `tr_torrentVerify`); add it to those stages and to their D-697 line lists.
- L5. Item 32 is the most reachable real UB rest (on_now_timer :4961 -> check_scheduler at every schedule flip). In R2's
  Add text rank it first, and name the cheaper option for RW-19b to cost: `check_scheduler`/`update_scheduler` return the
  decision (`scheduler_change` is already pure, :648-655) and the raw callers apply it with `set_active__2` on the field
  place, instead of seven new `unsafe fn` receivers.

## Checks that pass
- Item and stage tables agree: items sum to -5 as booked by the note (-4 with L1); stage Δt +5..+22.
- R1 getters: no caller in crates/daemon, crates/utils or tools (grep); torrent.rs:4871 keeps its block for `&*session`;
  test_fixtures.rs:855 outer block becomes unused (Δt -1).
- Verify: callers torrent.rs:4801, :5327, :6610, :7433 and rpcimpl.rs:492 are safe bodies; by-id helper avoids +5.
- LEFT reasons are real (daemon list, BUG-15a lock-first getters, D-19011/D-19032/D-8131 closes); homes RW-19b (R2),
  RW-31f (R3), RW-27 (R4) are sensible and stay proposals for the OWNER.
- Goldens G1-G7 each have a named mutation with a plausible kill on the base; M2b and M1b are credible.
