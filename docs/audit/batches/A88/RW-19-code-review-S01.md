# RW-19 code review, stages S0 + S1 (A88, worker 88-R4 opus; no build)

Reviewed: branch A88-RW19, S0 4befa6bc and S1 8405d218, base b04c6882 (`git diff b04c6882 8405d218`). Against
`RW-19-design.md` r3 (sec. 3, sec. 4 stage 0/1, C1-C5), the binding review `RW-19-design-review-r3.md` (A1, L1-L5),
`RW-19-code-note.md`, `S0-mutations.md`, RULEBOOK-OPS (D-685, D-697, D-19004). Lines are of 8405d218 unless named.

## Verdict: FIX (evidence only; the code of S0 and S1 is accepted as is)

0 BLOCKER, 0 HIGH, 1 MEDIUM, 3 LOW. The MEDIUM is missing mutation logs (records); no code change is required.

## Checks

| # | check | result |
|---|---|---|
| 1 | goldens pin the design; each killed by its named mutation; L2; additions only | PASS. S0 diff touches only rw18_regress.rs in crates: one hunk `@@ -608,3 +608,573 @@` (appended after the last line), 0 removed lines. 12 tests = G1a, G1b, G1c, G2, G3, G4, G5, G5b, G6, G7 + the 2 Miri tests, each pinning the sec. 3 row. Mutation summary: 12/12 base mutations killed, each with the observed value the design predicts (M1 `(false,true)`, M1b `(true,false)`, M1d `[]` in G1a/b/c, M2 old limit, M2b new port, M2c old is_active, M3 null swarm, M4 still running, M5 MOVING, M5b -1, M6 `(STOPPED,STOPPED)`, M7 `[false]`). L2: every `assert*`/`expect`/`unwrap` is on the test thread (rw18_regress.rs:686-704 fixture prep and :765-1177 checks); session-thread closures (`rw19_on_session` :634, G5b hold :996) and the callbacks/observer (:709, :820, rw19_rpc_cb) only record via `if let Ok`/`let _ =`; G5b hold is `let _ = release_rx.recv_timeout(..)`. Mutation runs were in the Linux container (D-19004 met). |
| 2 | S1 = design stage 1; soundness; no behaviour change | PASS. Owner struct keeps name/field/position; Drop (session.rs:3664-3673) frees by `Box::from_raw` in its existing block, null test kept; tr_peerMgrFree removed (no caller left: grep crates, tools); readers of `.peer_mgr_.ptr_` unchanged; H2 `addr_of_mut!((*session).torrents_/blocklists_)` (peer_mgr.rs:4013) gives the same addresses as the accessors (session.rs:1976-1978, :2269-2271); `addIncoming`/`addTorrent` take `this: *mut tr_session` (session.rs:8392, :8407), three blocks in addTorrent as the design says. Re-entry: no `&mut tr_session` is live across `add_incoming` or `tr_peerMgrAddTorrent` any more; the only remaining transient is `(*this).torrents()` at :8410, which ends with its statement and whose callee (`tr_torrents::add`, torrents.rs:415-426) does not re-enter (LOW-3). Callers pass the raw pointer with no reference live across the call (session.rs:4509 `&*session` ends in the argument; tr_utp.rs:185; torrent.rs:4896 item 30 unchanged). Order: init_id -> queue add -> AddTorrent unchanged (G3 pins it); construction (:8332) and teardown (closeImplPart2 :6755, same assignment drops the old owner) unchanged; no callback added or moved. SAFETY comments checked true: peer_mgr.rs:3709 (only free is the Drop), :4012 (`addr_of_mut!` forms no reference), session.rs:3668 (only constructions are :6755/:8298 null and :8332 `tr_peerMgrNew`), :8391/:8393, :8406/:8408, :8413, :8416. |
| 3 | L1: no `//|` line moved | PASS. `git diff b04c6882 8405d218 -- crates` has no added or removed line starting with `//|`; tr_peerMgrFree's `//|` lines stay at peer_mgr.rs:4017-4021 with the deviation pointer between them; the Drop has plain comments only. Worker reports line-check rc 0 on the 4 files. |
| 4 | D-697 changed existing-test lines | PASS. Diff changes exactly rw15b_regress.rs:138, rw15c_regress.rs:201, rw15f_regress.rs:167, :169 (base lines); all four listed in the code note's S1 table with reason (item 19, same call in the existing block); no expectation changed, no test removed. S0 changed no existing line. |
| 5 | unsafe | PASS. `scripts/count-unsafe.sh` (rc 0, no missing SAFETY) on archives of b04c6882 and 4befa6bc and on 8405d218: production 1238 / 1238 / **1237**, tests 563 / 591 / 591, total 1801 / 1829 / 1828. Per file S1: peer_mgr.rs 181 -> 179 (tr_peerMgrFree `unsafe fn` + block), session.rs 273 -> 274 (addIncoming `unsafe fn`; addTorrent was already `unsafe fn`, 3 blocks -> 3; Drop block kept), torrent.rs 193, tr_utp.rs 9, rw15b/c/f 3/2/9 unchanged. The `Box::from_raw` moved into an existing block (booked 0, C5); nothing merged is booked as removed. Δp -1 matches the stage 1 row. S0 Δt +28: read from the diff, 20 in the session goldens (one per distinct raw site: run_in_session_thread, the fixture reload, observer registration and read, three callbacks, two registrations + two resets, one per torrent closure, tr_torrentStart, G5b hold and off-thread call) + 8 in the Miri tests (observe, observer read, call, `Box::from_raw`; owner read, `load`, `speed_limit`, `Box::from_raw`). Reason accepted (LOW-2). |
| 6 | DEV rows | PASS. peer_mgr.683 -> marker at peer_mgr.rs:4019, upstream peer-mgr.cc:1291 (`void tr_peerMgrFree`); peer_mgr.684 -> :4011, peer-mgr.cc:1288 (`return new tr_peerMgr{..}`); session.607 -> session.rs:8388, :8403, session.cc:2310 (`addIncoming`), :2315 (`addTorrent`). Texts match the code (same teardown statement, root provenance, callers listed). Numbers follow the last rows (peer_mgr.682, session.606). |

Commits: no co-author or Anthropic line (`git log -i --grep=co-authored-by b04c6882..8405d218` empty).

## Findings

### MEDIUM-1. The 12 base mutation logs and the Miri base log are not kept
`S0-mutations.md:5` says "one log per mutation kept as scratch, not committed"; no such log is under `ci-logs/` or in
the worktree. Design r3 sec. 3 requires "one log per mutation, as rw15e/f", and rw15e's are committed
(`ci-logs/test-A82-RW15e-mutation-M1.log` etc.); stage 0 evidence is otherwise only a hand summary.
Required: commit the 12 mutation logs (M1, M1b, M1d, M2, M2b, M2c, M3, M4, M5, M5b, M6, M7) and the Miri base log under
`ci-logs/` (e.g. `ci-logs/test-A88-RW19-mutation-<M>.log`, `ci-logs/miri-A88-RW19-S0-base.log`) on the batch branch
and cite their paths in `S0-mutations.md`; any log no longer on disk is re-run in the Linux container (same script,
same revert check) on 4befa6bc. Do the same for the site mutations of S3/S4/S6 when they run.

### LOW-1. G5b calls the C-API off thread while the add-time verify may still run
rw18_regress.rs:989-1019: unlike G6 (:1038 `rw19_poll(idle)`), G5b does not wait for the verify a new torrent gets on
add, so the off-thread `&mut *tor` and `tr_torrentSetLocation` overlap the verify worker and the later move hits the
BUG-64 verify-remove path. The read of `seen` is still deterministic (the move is queued behind the hold), so this is
no flake today. Optional: wait for TR_STATUS_STOPPED before the hold (as G6 does) so the test exercises only the store.

### LOW-2. Test budget: S0 +28 against +10..+20
Accepted: every keyword is a distinct raw-pointer site with its own SAFETY line, no merge was possible without booking
it 0 anyway (C5), and 8 come from the two Miri tests the r2 review added after the estimate. Required for the record
only: the COORD notes the new test range in the batch record (stage 0 measured +28; total now +28..+43 with the S2-S6
rows). No stop rule applies (it is on production Δp).

### LOW-3. addTorrent still forms a transient `&mut tr_session` through `torrents()`
session.rs:8410 `(*this).torrents().add(tor)` is what the design asked for and mirrors upstream `torrents()`; it is
sound (statement-scoped; `tr_torrents::add` does not re-enter). Its SAFETY line (:8408) names only the `&mut
tr_torrents`. Optional, for S5 or RW-19b: `(*this).torrents_.add(tor)` (place access, no whole-session retag) as H2 did
in tr_peerMgrNew, or say in the comment that the session reference is transient.

## Not findings (checked)
- The goldens' callback/observer reads (rw18_regress.rs:709-716, :820-834) go through the raw session while the base's
  `&mut tr_session` (setSettings, set_blocklist_enabled) is protected: that is the re-entry S3 removes, exercised on
  purpose; native runs are unaffected and the Miri tests pin the same shape in pure Rust.
- tr_utp.rs:185 sits in `unsafe fn utp_on_accept` with no block, as the old `(*session).addIncoming` did: 0 keywords.
- `(*(*this).peer_mgr_.ptr_).add_incoming` keeps a `&mut tr_peerMgr` across the handshake path: unchanged, item 18
  (LEFT).
