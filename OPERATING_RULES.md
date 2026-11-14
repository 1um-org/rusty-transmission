# Operating rules

Applies to every agent working on this project. Read together with `PLAN.md`.

## Roles

- **OWNER:** the top session. Delegates only; does no reading, editing or other work itself.
- **COORD:** one opus agent per phase. Runs the phase and is accountable for its exit criteria.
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
- OWNER directive (Phase 1, 2026-11-14): every spawned sub-agent carries an explicit `model`: `haiku` by default, `sonnet` only when the task clearly exceeds haiku or haiku has already failed it. Never spawn a worker without a `model` (it would inherit the parent's) and never use opus or above for workers. Use the lowest effort. Workers that spawn their own agents follow the same rule.

## Context and handover

- Any non-OWNER agent approaching 300k context writes a handover in `handover/`, and a fresh agent continues from it.
- Each COORD keeps `handover/phase-N-wip.md` current during the phase, so a replacement can resume.
- At the end of the phase the COORD writes `handover/phase-N.md`: what was done, evidence for each exit criterion, open issues, and what the next phase needs.

## Communication

- Minimal.
- The final report to the parent is at most 100 words: exit criteria met or not, handover path, blockers.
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
- End commit messages with `Co-Authored-By: Claude <noreply@anthropic.com>`.
