# Audit WIP (live state)

Brief: `handover/coord-brief-audit.md` (binding). Commit trailer for all commits/worker briefs: `Co-Authored-By: Claude <noreply@anthropic.com>` (OPERATING_RULES).

## Steps
- [x] Brief saved (e63ef6b)
- [x] STEP 1 inventory -> `docs/audit/inventory.csv`, `docs/audit/tasks.csv` (256 rs files, 192,938 lines, 3,976 `unsafe` lines by grep -cw; 301 rows incl. infra; 178 tasks T001-T178, T178 = infra bundle 3,932 lines)
- [x] STEP 2 haiku auditors (178/178 tasks, 357 finding files; logs docs/audit/progress-D1..D4.txt) -> `docs/audit/files/**` (brief `docs/audit/auditor-brief.md`)
- [x] STEP 3 opus reviewers (17 reviews in docs/audit/review/: 15 areas + ledger-bugs + deps) -> `docs/audit/review/<area>.md`
- [x] STEP 4 consolidation -> `docs/audit/PLAN.md` + `PLAN-units-*.md` (846ecaa): 271 bugs, 169 units, 24 batches, unsafe 3926 -> <=950
- [x] STEP 5 `handover/owner-handover.md`; batch COORD brief `handover/coord-brief-audit-batch.md`

## Notes / decisions
- `docs/phase6/shutdown-timing.md` absent at start; added by another session (8a6f675) before STEP 4 and folded into the plan (HK-08, BUG-54).
- Auditor completion is checked by file existence of `outputs` in tasks.csv (no per-task list kept here; see "Step 2 progress").

## Step 2 progress
Dispatch: 4 haiku dispatchers (D1 T001-T045, D2 T046-T090, D3 T091-T135, D4 T136-T178), each runs 2 haiku auditors at a time (8 concurrent) and logs one line per task to `docs/audit/progress-D<n>.txt`. Completion = every `outputs` path in tasks.csv exists (check script: `python3 docs/audit/check-coverage.py`). Missing tasks are re-dispatched by the COORD.

## User ruling (binding)
"No bugs should be kept, we must fix all of them." Appended to the brief; must go verbatim into PLAN.md top rules and owner-handover.md. Reviewers sweep DEVIATIONS.md, UPSTREAM_BUGS.md, DECISIONS.md for knowingly-left bugs; no won't-fix category; not-a-bug only with opus reasoning.

## Step 3 progress
- A16 ledger sweep done: `docs/audit/review/ledger-bugs.md` (94 entries: 50 still present (9 med, 41 low), 23 fixed, 21 not-a-bug).
- Housekeeping survey done: `docs/audit/housekeeping.md`.

## User clarification (binding)
TEST-ONLY functions may be removed with their tests, only as the plan's FINAL unit (verbatim text in the brief). Auditor brief and reviewer brief updated to tag TEST-ONLY candidates; auditors that started before the update did not tag them, reviewers cover that.
- A08 review started
- A07, A11 reviews started
- A08 done: review/variant.md (11 bugs: 1H 4M 6L; ~55/57 unsafe removable; rewrite: benc, variant_json, variant API, serializer, values). A10 started
- A11 done: review/dht-udp.md (14 bugs: 1H 3M 10L; ~127/236 unsafe removable; 5 rewrite). A09 started
- A07 done: review/metainfo.md (11 bugs: 2H 1M 8L; ~200/213 unsafe removable; 3 rewrite). A14 started

## User rule (binding): replacement preference std -> established crate -> port vs adopt-and-improve (verbatim in brief). Reviewer brief updated. A08/A07/A11/A16 and in-flight A10/A09/A14 predate it: a dedicated opus reviewer A17 (deps) produces `docs/audit/review/deps.md` with the full C/FFI dependency replacement table.
- A10 done: review/net-web.md (11 bugs: 4M 7L; ~290/404 prod unsafe removable +75 test; rewrite: web core, webseed, net address core). A03 started
- A14 done: review/utils-daemon.md (16 bugs: 3M 13L + 5 ledger; ~120/231 unsafe removable; rewrite: remote.rs, daemon start flow, edit.rs walkers). A02 started
- A09 done: review/disk-io.md (19 bugs: 3M 16L; ~93/129 prod unsafe removable; rewrite: cache, tr_buffer, file_capacity). A04 started
- A03 done: review/torrent.md (12 bugs: 3M 9L; ~340/383 unsafe removable; rewrite: tr_torrent object model, raw-pointer C-API layer). A12 started
- A02 done: review/peer-wire.md (12 bugs: 1H 3M 8L; ~170/226 prod unsafe removable; rewrite: bandwidth tree, peer_socket, handshake SM, peer_msgs event queue). A13 started
- A04 done: review/session.md (21 bugs: 7M 14L; ~275/438 unsafe removable; 5 rewrite). Coverage of bundled files re-verified (every file has its finding). A01 started
- A01 done: review/peer-mgr.md (10 bugs: 1M 9L + 5 cited; ~235/272 peer_mgr + 14/14 wishlist unsafe removable; rewrite: ownership/pulse model, wishlist wiring, wishlist test fixture). A06 started
- A12 done: review/core-utils.md (18 bugs: 3M 15L + 8 ledger; ~152/162 unsafe removable; rewrite: subprocess_posix, lru_cache, observable, crypto backend). A05 started
- A13 done: review/shim-core.md (19 bugs: 4M soundness 15L; ~85/167 unsafe removable; rewrite: tr_strbuf, retire shim/global + shim/iter OutputIt, test_fixtures helpers). A15 started
- A06 done: review/announcer.md (12 bugs: 1H 1M 10L; ~315/323 prod + 43/60 test unsafe removable; rewrite: announcer core, UDP tracker). A17 deps started
- A05 done: review/rpc.md (15 bugs: 3M 12L; ~179/262 unsafe removable, 186 with flate2; 2 rewrite). Consolidator brief written: docs/audit/consolidator-brief.md. Waiting on A15, A17 before STEP 4.
- A15 done: review/tools-sys-infra.md (28 bugs: 2M 26L; ~6/76 unsafe removable (16 with other areas); 2 rewrite; housekeeping corrected: litter mainly from Miri halts on fcntl, tracked .pyc). Waiting on A17.
- A17 done: review/deps.md (17 deps: std 5, crate 6 (mio, curl, openssl, flate2, publicsuffix, base64), port 3 (natpmp, wildmat, crc32c done), keep FFI 3 (libutp, dht, miniupnpc)). STEP 4 consolidator started.

## Status: AUDIT COMPLETE. Next: a new OWNER session per handover/owner-handover.md section 5.
