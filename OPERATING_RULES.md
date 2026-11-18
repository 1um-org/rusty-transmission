# Operating rules

Applies to every agent working on this project. Read together with `PLAN.md`. `RULEBOOK-OPS.md` wins where they differ.

## Roles

- **OWNER:** the top session. Delegates only; does no reading, editing or other work itself.
- **COORD:** one opus agent per wave (RULEBOOK-OPS "Structure"). Runs the wave and is accountable for its exit criteria.
- **Workers:** agents spawned by a COORD for individual tasks.

## Owner decisions (PLAN §6)

- **Baseline:** release tag `4.1.4`. Pin its commit hash.
- **Crypto:** OpenSSL.
- **Licence:** keep upstream licensing. Copy upstream `COPYING`. Publish and push nothing.
- **Repository:** this repo is the Rust workspace. Upstream is tracked as a git submodule at `upstream/`, pinned to the tag.

## Delegation

- A COORD delegates the actual work to sub-agents.
- Always use the least capable model (haiku < sonnet < opus) and the lowest effort that can achieve the task.
- Escalate one step, and only after a failure.
- An agent that cannot spawn sub-agents does the work itself.
- OWNER directive (Phase 1, 2026-11-14): every spawned sub-agent carries an explicit `model` (models per RULEBOOK-OPS "Worker models"). Never spawn a worker without a `model` (it would inherit the parent's). Use the lowest effort. Workers that spawn their own agents follow the same rule.

## Context and handover

- OWNER directive (P2W2, 2026-11-14): every agent, COORDs included, keeps its context as small as possible and hands over at the points RULEBOOK-OPS "Handover" names (hard ceiling 500k; earlier at a natural boundary if unsure).
- A COORD that hands over stops spawning, lets in-flight workers finish, writes its handover file (done, in progress, next steps, anything a successor cannot rederive), commits, and replies; OWNER starts a fresh COORD from that file.
- Low context throughout: workers reply in at most 50 words (status, paths, blockers) and write detail to files; COORDs never pull logs, diffs, source files or test output into their own context, but have a haiku worker read them and answer a specific question; briefs carry paths and rule IDs, not pasted content.
- The handover file (`handover/coord-<n>.md`) holds what was done, evidence for each exit criterion, open issues, and what the successor needs.

## Sub-waves

- OWNER directive (P2W3, 2026-11-14): work in small dependency-ordered sub-waves of a few modules each. Close each sub-wave completely (line-checked, compiling, tests passing, reviewed, ledger and wip handover updated, committed) before starting the next; never leave a large batch half-open.
- Inside a sub-wave, bundle small tasks into one worker rather than fanning out (OWNER correction, P2W3): give a single worker several small tasks in one brief when together they stay light on its context (two or three small modules, a module's small helper files, several short reviews); every spawn pays a fixed start-up cost (rules, rulebook, orientation). Keep concurrent agents few, roughly what one small sub-wave needs; keep dependent tasks sequential. Unchanged: a module and its test are translated by different agents; reviewers do not edit; large files are split across tasks; workers hand over near 300k.
- This replaces the earlier "run fewer workers in parallel" instruction given after the usage-limit interruption. Phase/wave handovers propose the sub-wave split of the next waves (modules, order, rough size) so OWNER can run one COORD per sub-wave.

## Standing acceptance test (OWNER, P4, 2026-11-15)

- The migration counts as working only if the Rust daemon, running in its Docker container, downloads a real, legally distributable (public-domain or freely licensed, source and licence recorded) multi-file test torrent (preferably small) to 100%, with all files present, piece hashes verified, and file checksums cross-checked against the C++ reference daemon downloading the same torrent.
- It is run by a repeatable script (`scripts/real-torrent.sh`) against the final image, by the user only (RULEBOOK-OPS "Safety"). A failure is a real bug: fix it in the Rust code with a regression test.
- For this test only, the "no public trackers or swarms" rule is lifted. The torrent is stopped and the containers removed afterwards.

## Concurrency (OWNER, P4, 2026-11-15)

- Supersedes the "keep concurrent agents few" instruction: run independent units in parallel (limits in RULEBOOK-OPS "Structure"), as long as they do not edit the same files or fight over the same cargo target dir or Docker resources (separate `CARGO_TARGET_DIR` per parallel build, e.g. `target/linux-<unit>`, or serialise builds; distinct compose project / container / network names). Unchanged: cheapest model that can do the job, small bundled briefs, each unit closed with evidence and a commit, never end a turn with workers in flight.

## Communication

- Minimal.
- The final report to the parent follows RULEBOOK-OPS "Comms" (max 5 lines): exit criteria met or not, handover path, blockers.
- No file dumps. No progress chatter.

## Autonomy

- The user is absent. Never ask questions.
- Decide, and record the decision in `DECISIONS.md`.

## Honesty

- Never mark an exit criterion met without evidence.
- No stubbing, skipping or weakening tests to get green.
- Report failures as failures.

## Environment

- Host is macOS; target is Linux.
- All builds and tests run in Docker.

## Git

- Work on branch `port`.
- Commit locally and often. Never push.
- Do *not* add co-authored or add Anthropic signature anywhere
