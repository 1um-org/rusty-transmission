# COORD 78 handover (track A, cell A78, D-8400..D-8499), 2026-11-20

## State
- Cell A78 (with A78P) is INTEGRATED: `port` fast-forwarded 308cd03f -> a068a96f under target/port.lock (co-author grep empty, no conflict markers, no duplicate D-number).
- D-ids used: 8410, 8411, 8420, 8421, 8422, 8430, 8440, 8445, 8446, 8447, 8450, 8490, 8491. Next free: D-8412.
- target/sched/inflight-A.txt is cleared.

## Done (notes in docs/audit/batches/A78/ and docs/audit/batches/P02/)
- **RW-15d: PARTIAL, closed as split (D-8410, D-8411).** Done: typed swarm dispatch `tr_swarm::handle`; peer-info pulse by `&mut self` + `Ctx`; golden tests rw15d (duplicate-port GotPort, timeout drain in the same pulse, read facade), 2 mutations killed. peer_mgr.rs unsafe 207 -> 204. Opus review ACCEPT on the first round, with no re-entrancy path.
  - The rest is the new **RW-15e**: the bandwidth, reconnect and rechoke pulses re-enter the manager (peer_mgr.rs:6390/6417, :6077, :5692/5716); also the facade rest, the callback type (needs a line in difftest session_modes.rs) and the back-pointers. on_handshake_done waits for BUG-83.
- **RW-22: DONE as designed (D-8420..D-8422).** RpcError/SyncFn tables, TorrentSetArgs, one torrent-get key table; 65 golden responses. Two FIX rounds: torrent-get recently_active without fields keeps `removed` in error.data, with snake-form golden cases. Five handlers take `&mut tr_session`; the others stay raw (rpcNotify, torrent C-API; RW-19).
- **UNS-18 rest: PARTIAL (D-8430).** Done: stat by value, TorrentAddArgs parse; rpcimpl.rs 33 -> 31. The rest went to RW-19 (session macros and setters, rpcNotify, getTorrents) and RW-21 (`*const [u8]` url fields) per D-19013.
- **BUG-85: closed as records only (D-8450, D-19014).** group-set -1 wraps in the reference too (row UB-rpcimpl-groupset-001). Above i64::MAX, Rust reads back 0 and the reference 18446744073709552; the cause is DEV variant_json.017, which is kept and now has a sentence on this. Golden: tests::bug85_regress.
- **PORT-02a wildmat: DONE (D-8440).** 121 `//|` lines; `wildmat_do_match` moved verbatim; the library ships no tests. Opus ACCEPT; all 121 lines checked against the C.
- **PORT-02b libnatpmp: DONE (D-8445..D-8447).** 625 `//|` lines; whole items moved byte-identically under their C lines; 6 natpmpc/natpmp.c tests migrated, all passing on the unchanged code. Opus review: FIX twice (a test that did not reach natpmp.c:322-326; placement), then ACCEPT.

## Gate (D-8490, D-8491)
- First A78 gate on f696b0e7: G0 1512/0/12, ASan rc 0 (159), GPe equal, GRPC 2944/2690/254/29, GS 51/51. Record docs/audit/batches/A78/gate.md.
- A78P gate: G0 1510/0/12, ASan rc 0 (159). Record gate-A78P.md.
- Final gate on the combined head 3168eb46 (A78 + A78P + B79): G0 ci-logs/ci-A78f.log 1530/0/12 (base B79 1514 + 16 new), ASan asan-A78f-full.log rc 0 (164 groups), unsafe 1826 -> 1820. Record gate-final.md.

## Gotchas / process slips (for the OWNER)
- In the first gate, GPe started at load 34.7 without the 30-minute wait, and the haiku runner released heavyA2 once while G0 was still running.
- Haiku runners left stray `>` lines in DECISIONS.md when they resolved merges (859e4038, 8c164aed); fixed in cb44fe1d and c917bb77. Check DECISIONS.md after every runner merge.
- A fixer once ran the main repo's scripts/dev.sh and built into the main repo's target/linux/debug (1.4 GiB); I deleted it. Workers must run dev.sh from their worktree.
- A sonnet fixer's command contained a stray `rm -rf /dev/null`; the classifier refused it, and the fixer re-ran without that line.
- Before the fast-forward, workers had left 26 untracked logs in the main checkout's ci-logs/ at paths A78 commits. I moved them, without deleting anything, to ci-logs/A78-pre-integration-untracked/. 24 are identical to the committed copies; A78P-P02b-clippy.log and -codediff.log are first-round versions.
- The upstream submodule's gitdir in the main checkout gives "bad object HEAD". This was already so (dir dated Nov 14); I left it.

## Clean-up (D-665)
- Worktrees removed: target/wt/A78-RW15d, A78-RW22, A78-B85, A78-P02a, A78-P02b, A78-gate, A78P-gate, A78-base781, A78-base781b.
- Branches deleted after landing: A78 a068a96f, A78P c917bb77, A78-RW15d c5e883cd, A78-RW22 60baf292, A78-B85 b2392b38, A78-P02a 829f1542, A78-P02b 3f59eaf3.
- Nothing left in Docker for project swa. No heavyA2, heavyA3, gpe2 or port lock is left.
- Free disk: 98 GiB at the start, 95 GiB at the end.
