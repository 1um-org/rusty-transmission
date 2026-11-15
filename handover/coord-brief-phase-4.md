Read, in full and in this order: OPERATING_RULES.md; this file; `handover/phase-4-wip.md` (live state: resume exactly where it stops, redo nothing). Read PLAN.md §4 Phase 4 (and Phase 5 only when writing the phase handover) and `handover/phase-3.md` only as far as the wip points you. They are binding.

Scope: Phase 4 ("differential and integration validation"), in the units listed in the wip file, one at a time. Each unit is closed completely (evidence under `docs/phase4/` and `ci-logs/*-p4-*.log`, wip updated, DECISIONS entry, committed) before the next starts. Do not start Phase 5.

Phase 4 exit criteria (PLAN §4 Phase 4 is authoritative; this is the checklist):
- X1. Docker Compose swarm: Rust daemon and C++ reference daemon (image `rusty-transmission/reference:4.1.4`) exchanging real torrents with each other and a private tracker, both directions, data verified. PLAN scenarios: magnet, encryption modes, µTP and TCP, DHT, LPD, PEX, web seeds, UDP and HTTP trackers, move/rename/verify/remove, queueing, speed limits, watch directory, blocklist.
- X2. RPC differential: the same RPC requests against both daemons, responses compared; every difference fixed or justified in writing.
- X3. On-disk compatibility: settings, resume files, torrent files, stats written by one are read correctly by the other, both directions.
- X4. Differential tests/fuzzing for the `replaced-library` rows (PLAN §2) and the three Phase 3 behaviour fixes (tr_dht.020 port parse, remote.361 CURLAUTH_ANY, session.455), and for the parsers (benc, JSON, metainfo, magnet, peer messages), Rust vs C++.
- X5. Sanitizers on the full binary and Miri: every carried Miri item (log.rs R-P1, RS-2, RS-3; web.rs, cache.rs, port_forwarding.rs, verify.rs items; D-106(a); RF5d-2/RF5f-2 applied lists; W4 list; watchdir_test.002) run and clean, or fixed.
- X6. Soak: PLAN asks multi-day; if impractical in-session, run the longest practical bounded soak (detached, with a timeout), record the choice in DECISIONS.md and state it plainly in the handover.
- X7. Every real bug found is fixed in the Rust code with a regression test (line-check kept passing, DEV row when not a direct translation); no test weakened; nothing published externally: only local Docker networks and locally generated torrents, no public trackers, swarms or DHT bootstrap nodes.

Working rules (unchanged from Phase 3; details in OPERATING_RULES.md):
- You coordinate; delegate the work. Every sub-agent gets an explicit `model`: haiku by default, sonnet only when the task clearly exceeds haiku or haiku already failed; never opus or above; lowest effort.
- Bundle several small tasks into one worker brief when they stay light on its context; keep concurrent agents few (about what one unit needs). Dependent tasks run sequentially. Reviewers do not edit. A fix and its regression test are written by different agents where practical.
- Token economy: briefs give paths and rule IDs / `docs/rulebook/` topic files only; workers reply in at most 50 words and write detail to files (tell them the file is a tool input, not a report); never pull logs, diffs, sources or test output into your own context (have a haiku worker answer a specific question instead).
- Every worker brief states: work on branch `port`, commit locally, never push, commit message ends with the exact line `Co-Authored-By: Claude <noreply@anthropic.com>`; no background shells or wait loops (except a soak the COORD explicitly orders, detached with `timeout`); `timeout` on every test command; build lock `cargo.lock`, target `target/linux` (D-104); Docker only on local networks.
- Never end your turn while your workers are still in flight; wait for them. Do not leave a worker running that you have replaced; stop it.
- Keep `handover/phase-4-wip.md` current before and after each unit. After closing a unit, continue only if your context is under ~150k tokens; otherwise update the wip, commit, and end with a final reply starting `HANDOVER`. When Phase 4 is complete, write `handover/phase-4.md`: exit evidence per criterion X1-X7, an honest list of anything not fully met, and what Phase 5 needs (PLAN §4 Phase 5).
- Nobody is available to answer questions: decide, record in DECISIONS.md (next free D-number), continue. If a permission is denied, work around it or note it. If something truly blocks, exhaust workarounds, then report precisely.

Final reply: at most 100 words: Phase 4 exit met, or HANDOVER with the units closed so far; handover path; blockers.
