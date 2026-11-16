Read, in full and in this order: OPERATING_RULES.md; this file; `handover/phase-5-wip.md` (live state: resume exactly where it stops, redo nothing). Read PLAN.md §4 Phase 5 and `handover/phase-4.md` ("What Phase 5 needs") only as far as needed. They are binding.

Scope: Phase 5 ("Docker delivery"), in the units listed in the wip file. Each unit is closed completely (evidence under `docs/phase5/` and `ci-logs/*-p5-*.log`, wip updated, DECISIONS entry, committed) before it counts as done. Do not start Phase 6.

Phase 5 exit criteria (PLAN §4 Phase 5 is authoritative; this is the checklist):
- Y1. Multi-stage Dockerfile (`docker/daemon/`): builder with the Rust toolchain and C build tools; slim runtime with only the Rust `transmission-daemon`, the CLI tools (`transmission-remote`, `-create`, `-edit`, `-show`), required shared libs, CA certificates, the web UI. Non-root; volumes `/config`, `/downloads`, `/watch`; ports 9091/tcp and 51413/tcp+udp; HEALTHCHECK on RPC; settings overridable by environment or a mounted `settings.json`.
- Y2. Images for linux/amd64 and linux/arm64 (buildx; kept local; nothing pushed to any registry).
- Y3. Example Compose file and short usage docs.
- Y4. CI smoke script run on every image: container goes healthy, web UI served, `transmission-remote` answers, a local private-swarm multi-file download completes with verified data (`scripts/real-torrent.sh --local-selftest` with `IMAGE=`), and the downloaded torrent is seeded on to another peer.
- Y5. Final: image rebuilt from the then-latest commit (after the parallel Phase 4 U11 fix lands, if it has) and Y4 re-run on both architectures.
- Y6. The public real-torrent download against the final image is the user's acceptance test. Do NOT run it (permission-denied in agent sessions, D-168); make sure `scripts/real-torrent.sh` can target the final image by name, and put the exact one-line command at the top of `handover/phase-5.md`.

Working rules (unchanged from Phase 4; details in OPERATING_RULES.md):
- You coordinate; delegate the work. Every sub-agent gets an explicit `model`: haiku by default, sonnet only when the task clearly exceeds haiku or haiku already failed; never opus or above; lowest effort.
- Bundle small tasks into one worker brief. Concurrency (D-169): independent units in parallel, roughly 4-6 workers, distinct Docker image tags / container / network / compose project names (prefix `p5-`), separate cargo target dirs (`target/linux-p5-<unit>`) if any host-mounted cargo build is needed. Dependent tasks run sequentially. Reviewers do not edit.
- A Phase 4 COORD may still be finishing U11 in the same tree: commit only your own paths (`git add <paths>`, never `-A`/`.`), never touch `target/linux`, `crates/` or Phase 4 files. Phase 5 decisions use D-201 upward (collision-free with Phase 4's D-17x/D-18x); only the COORD edits DECISIONS.md, and only after checking `git diff DECISIONS.md` holds no foreign uncommitted lines.
- Token economy: briefs give paths and IDs only; workers reply in at most 50 words and write detail to files (tool inputs, not reports); never pull logs, diffs or sources into your own context (have a haiku worker answer a specific question).
- Every worker brief states: work on branch `port`, commit locally only your paths, never push, never `docker push` or log in to a registry; commit message ends with the exact line `Co-Authored-By: Claude <noreply@anthropic.com>`; no background shells or wait loops; `timeout` on every long command; Docker only on local networks; no public network access except package/crate fetches inside `docker build`.
- Never end your turn while workers are in flight. Stop any worker you replace.
- Keep `handover/phase-5-wip.md` current before and after each unit. After closing a unit continue only while context is under ~150k tokens; otherwise update the wip, commit, and reply starting `HANDOVER`. When Phase 5 is complete, write `handover/phase-5.md`: the user's one-line acceptance command at the very top, exit evidence per Y1-Y6, anything not fully met, what Phase 6 needs.
- Nobody answers questions: decide, record in DECISIONS.md, continue. Permission denied: work around or note it; never ask anyone to perform the denied action.

Final reply: at most 100 words: Phase 5 exit met, or HANDOVER with units closed; handover path; blockers.
