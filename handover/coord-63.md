# COORD 63 handover (track A, cell A63, D-6900..D-6999), 2026-11-19

## State
- Cell A63 is INTEGRATED. `port` was fast-forwarded from 9d7b3646 to ae982e90 (8 commits); the gate logs went in at 2d77986b, and this handover follows them. target/port.lock was taken and released by this COORD; I never touched verify.lock (it was already gone).
- Rebase onto 9d7b3646: only docs had moved since the gated 56e4713c (f17b50ac). `git diff` of the gated code against the integrated code is empty, so no gate re-run (D-642). Only DECISIONS.md conflicted; both sides kept, no duplicate D- ids. The D-681 co-author check was empty.
- D-ids used: D-6910, 6911, 6920, 6930, 6931, 6940, 6941, 6950, 6951, 6990, 6991. Next free: D-6942.
- inflight-A.txt is cleared.

## Done (notes in docs/audit/batches/A63/*.md)
- **BUG-73, new unit (D-6910): bitfield.**
  - The GPe debug/release difference came from debug-only asserts.
  - bitfield.005 ignores excess bool flags and resets a stale has_all.
  - bitfield.006: set(n,false) at count 0 is a no-op; zero-size growth is kept.
  - Debug and release now differ in 0 of 3029 cases.
  - GPe bitfield vs C++ is 804/2225, was 918/2111. All 1130 changed outputs are explained.
- **D-6911:** the UNS-17a sendto rest was already done; coord-55.md:17 is stale.
- **RW-13b (D-6920):** handlers take &mut self and push a Steps queue.
  - peer_msgs.rs unsafe 60 -> 37.
  - send_ut_pex and reply_to_ltep_handshake stay raw: GetPeers walks this peer (review finding).
- **RW-17 (wide, D-6930/6931):** 85 session C-API fns take references; 34 stay raw (homes RW-18, RW-19).
  - set_in_session_thread replaces the toggle copies; tr_sessionInit sends owned data and signals on a channel after initImpl.
  - session.rs unsafe 460 -> 286: about 176 removed, 0 moved.
  - Not done, with homes in D-6931: SESSION-B13 lock callbacks, and Mediator timer_maker (proposed RW-17b).
  - File list: handover/wide-files.md "## RW-17".
- **BUG-78 (D-693, D-6950), test code only; production tr_sessionInit unchanged, as upstream (which takes no lock there).**
  - The SessionTest fixture and session-starting tests take global_state_lock.
  - The natpmp transcript test holds the lock and reruns its scenario only when the clock ticked during it. Assertions are identical; the review accepted it.
  - 30/30 under full parallel ASan, transcript and bug21.
- **BUG-79, new unit (D-6951), test only:** the bug01 doomed-swarm test waits on the session-thread queue before freeTorrent. The ASan use-after-free was forced deterministically before the fix and is gone after it.

## Gates (D-6991, final head 56e4713c = integrated code)
- G0 ci-A63f 1435/0/12 summed (A68f 1418/0/12); unsafe 2063 -> 1870.
- Full ASan asan-A63f-full.log rc 0.
- GPe equal to A63r (bitfield change explained).
- GS 22/22.
- GRPC, GL, GK equal.
- GM: the plan names no Miri gate for RW-17. RW-13b and the bitfield tests ran clean under Stacked and Tree Borrows (miri-A63-*.log, round 1).
- Earlier rounds, D-6990: on 1ed564b9 and 7ef247e7.

## For the OWNER (D-6940, D-6941; findings, none caused by A63)
- **D-6940:** items 1-4 were fixed by A68 (BUG-74..77). Item 5 is BUG-78, done here. Item 6 (u8 tolerance) is covered by HK-18.
- **D-6941 (1): production data race (needs a unit).** rpc_server `Inner.cfg: RefCell` (rpc_server.rs:673) is borrowed by the session thread (start_server :2252-2274) and, with no lock, by off-thread callers (tr_sessionGetSettings, tr_sessionSetRPC*; daemon.rs:1801). It was seen once as "already mutably borrowed".
- **D-6941 (2): rw10 webseed golden tests (B60).**
  - Webseeds are parked in the WS thread-local, which is cleared only on success.
  - A timing assert failing first leads to a use-after-free at session close (1/21 parallel ASan runs).
  - Fix with an unwind guard; optional hardening: on_idle looks the torrent up by id.
- **D-6941 (3): one 10-min hang** in rw10WebseedRequestBlocksDefersTheInlineFailureOfABadUrl (ci-A63f-run1-hang.log). The test's own waits all time out after 20 s, so the stall was in a fixture wait with no timeout (set-up/close). The location is unknown: the gate should dump stacks before killing a test.
- **D-6941 (4):** the C++ reference crashed once in GPe msgs mode on an input that was not logged.

## Clean-up (D-665)
- Worktrees removed: target/wt/A63, A63-RW17, A63-RW13B, A63-BF.
- Scratch removed: target/a63-scratch-RW17.
- Branches deleted after landing (ids before deletion): A63 ae982e90, A63-RW17 f45cc0b0, A63-RW13B d0136527, A63-BF e1f01da5.
- No A63 or swa containers.
- Free disk: 110 GiB at the start of the wave; the after value is in the hand-back.
- Untracked swarm-A63*-<scenario> logs are left in ci-logs (never deleted; summaries committed).
- ci-logs/asan-p4.log in the main checkout was already modified before this wave: not touched.

## Gotchas
- Every unit failed its first opus review except BUG-78/79. Making a session fn safe is wrong wherever its body reaches a callback, emit, run_in_session or another thread.
- Full parallel ASan of the whole lib finds test-isolation races the per-module groups miss. A "fails once, passes on re-run" result has each time been a real race.
- An API outage killed workers mid-wave; worktrees were intact, and only one task was redone.
