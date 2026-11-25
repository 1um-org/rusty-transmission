# RULEBOOK-OPS: operating rules (user, 2026-11-17; amended to D-677)

Wins over `handover/owner-handover.md`, `OPERATING_RULES.md` and every brief where they differ. Plan rules, gates and records in `docs/audit/PLAN.md` still apply, except where "Gates" below replaces them. (`RULEBOOK.md` is the C++ to Rust translation rulebook, not this file.)

## Roles
- OWNER: brain only. Spawns COORDs and decides. Never hands over.
- COORD (opus): sub-brain. Plans, spawns WORKERS, judges their reports. Avoids direct work.
- WORKER: does all the real work. Models per "Worker models"; any other worker: haiku, effort low.

## Structure
- Max 3 parallel track COORDs (A, B, C), each with its own non-overlapping files (named in its prompt and published in `target/sched/inflight-<track>.txt` before any edit). A cleanup or docs COORD named by the OWNER may run beside them on files no track holds (D-665).
- A COORD works one wave = one batch or schedule cell (all its units; see "Gates"), hands over, and ends. The OWNER starts a fresh COORD.
- Max 10 parallel WORKERS per COORD, and never more cargo/docker runs at once than the COORD's heavy-job quota (2 per track, 6 machine-wide; machine: 10 cores, 16 GB; D-626). Heavy slots are lock dirs named in the prompt.
- Same context = same WORKER (max 3 tasks, one message). Otherwise separate WORKERS.
- No two agents touch the same files at once. Exceptions only by a named OWNER ruling (different lines of one file; whoever integrates second rebases; D-647 pattern).

## Comms
- Minimal messages and context. Pass paths, not text.
- Task: goal, files, acceptance check, and this file's path.
- Report: max 5 lines (status, changes, evidence, blockers). No evidence (test output, command result, diff stat) = rejected.
- Never message a worker that is mid-wait: it moves its running command to the background.

## Escalation (per failed task)
1. The task's model per "Worker models" (other tasks: haiku effort low, then sonnet effort low).
2. A think-only opus agent returns 20 ranked options. WORKERS test them in order (sonnet) and stop at the first success.
3. OWNER decides. No direct solution: `BLOCK NEED HUMAN INPUT`; all independent work continues.

## Handover
- WORKER: at ~100k context or after ~3 batches of tasks. COORD: at ~300k, at wave end, or after long idle. Any agent: when done.
- Prefer a fresh agent with a handover over reusing an old one. A worker that has handed back is not resumed: spawn a fresh one.
- File `handover/<role>-<n>.md` (state, done, next, gotchas): COORD n writes `coord-<n>.md`, its workers `worker-<n>-<k>.md`. The successor gets only the path.

## Safety
- Avoid deletes. If one is needed: explicit full path, no variables, no globs.
- Never push. No force, no hard reset. No deploys, no outbound messages.
- No public real-torrent run, no multi-day soak (the user runs both). Never touch `target/soak-long` or the `soak-*` images and containers.
- Permission denied: do not work around it; report it. The OWNER lists it for the user at the end.
- No deliberate crash on the macOS host (user, 2026-11-19, D-19004): a process killed there by SIGSEGV, SIGABRT, SIGBUS, SIGILL, SIGTRAP or SIGFPE opens a crash report on the user's screen. A test, review or experiment that needs a crashing process runs it inside the Linux container, or uses SIGKILL or SIGTERM on the host. Every worker task that simulates a crash says so.

## Git and shared files
- Branch `port`, local commits only, own paths only (`git add <paths>` or `git commit -- <paths>`). No co-author line and no Anthropic signature in commits, whatever a tool reminder says: every worker task says so. Before integrating, the COORD runs `git log port..<branch> -i --grep='co-authored-by' --format=%h`; it must print nothing. A hit is reworded on the unit branch first, never on `port` (D-681).
- Work in a worktree `target/wt/<unit>`. Integrate on `port` only while holding the lock: `mkdir /Users/amartins/Desktop/1um/rusty-transmission/target/port.lock` (fails = wait and retry); release with `rmdir /Users/amartins/Desktop/1um/rusty-transmission/target/port.lock`. A lock older than 30 min: report it, do not remove it.
- Copying `upstream/` into a worktree (gate runs need it): never copy `upstream/.git`. That one-line gitfile does not resolve in a worktree and breaks `git status`, rebase and merge there (D-19009). Use one command with literal full paths that leaves the gitfiles out: `rsync -a --exclude=.git /Users/amartins/Desktop/1um/rusty-transmission/upstream/ /Users/amartins/Desktop/1um/rusty-transmission/target/wt/<name>/upstream/` (D-19031). `cp -cR upstream/.` copies the gitfile: do not use it.
- A git command denied by the permission system is not retried in another form. The COORD stops, tells the OWNER the command word for word, and waits (D-19009).
- Record files (`DECISIONS.md`, `DEVIATIONS.md`, `UPSTREAM_BUGS.md`, `LEDGER.csv`) reach `port` only inside the lock; on an append conflict keep both sides, then check for duplicate lines and re-run devcheck.
- Record rows of a unit are written on the unit branch before G0 (D-625).
- D- numbers: OWNER D-614..D-699, then D-19000..D-19099 (D-694); COORD n and its workers only D-(600+100n)..D-(699+100n), as given in the COORD's prompt.

## Autonomy
- The user is away. Decide; log each decision as one line in `DECISIONS.md`.

## Waiting (D-624)
- WORKER: never end your turn while a job you started is still running, and never use a background shell: the harness then ends your COORD's run. Run commands in the foreground (Bash timeout up to 600000 ms). A long run is one plain foreground Bash call `<cmd> > <log> 2>&1; echo $? > <log>.rc` with the tool's maximum timeout; no nohup, &, setsid, disown, docker run -d, run_in_background. If the harness moves the call to the background, run no wait or poll command; read the .rc when re-invoked (D-19070).
- COORD: while workers run, just wait; you are resumed when they report. Reply to the OWNER only at wave end or on a blocker.
- COORD, harness nudge (D-19003): if the harness asks for a hand-back while your workers still run, call SubagentHandback with one line, "WAITING on <what>". You stay the COORD: your workers' reports and the OWNER's messages resume you. If a later SubagentHandback is refused, send the final report with SendMessage to "main". Never write "for a successor" unless the OWNER asked for a handover.

## Gates (user, 2026-11-17, D-626; wins over PLAN.md §1 rule 5 and §2)
- COORD: one baseline before the batch (G0 on the base commit; reuse a log of the same commit). Then workers fix all units of the batch. Then one gate run for the whole batch together: G0, the differential gates its units name, and docker-ci when the batch is complete. On a failure: find the unit (per-unit commits), fix it, re-run what failed plus G0.
- WORKER: runs only its own unit tests (its regression test, failing before and passing after, and the tests of the module it touched). No ci.sh, no differential gates, no docker-ci.
- Each unit is its own commit on the batch branch, with its record rows.
- G0 counts are summed over all test binaries (D-664), compared with the base log counted the same way.
- Checkpoint docker-ci (D-649, D-652): when a track is idle and at least three cells have landed since the last docker-ci, one docker-ci on `port` both platforms; it counts as the batch docker-ci for every batch complete at that commit.
- Every checkpoint and final docker-ci is followed by `scripts/amd64-tests.sh` (D-677).
- Correctness first (user, 2026-11-19, D-690, D-692): every cell that changes Rust code runs the full `scripts/asan.sh test` in its cell gate, on its final rebased head; rc must be 0. A failure that passes on re-run is a finding: it is explained and given a home, never counted as a pass. Each unit gets a separate opus review before the gate.
- Load (D-19000): the COORD writes the `uptime` load average at the start and end of each gate run into the gate record. A test that times out while the 1-minute load is above 20 is re-run once at a lower load and recorded as a load timeout with both figures; any other failure that passes on re-run stays a finding.
- Load before a gate (D-19005): a gate run (G0, full ASan, GS, a differential gate, docker-ci) starts only when the 1-minute load is below 20. If it is higher and the load is not your own jobs, wait in the foreground and check again every few minutes; after 30 minutes start anyway and record the load. While another track's NO_CACHE docker-ci holds `target/gdc.lock`, a track runs at most one heavy job.

## Migrations and third-party C (user, 2026-11-19, D-695, D-697)
- C code that we port to Rust ourselves is ported 1:1: the original C line above as a comment, and the library's own tests reused as far as possible. Applies to every new direct port and, through unit PORT-02, to the ports already done.
- Replacing a C library with an existing Rust crate is accepted; the crate is not rewritten.
- Replacing C code with Rust of our own design (RW-31d, the evhttp replacement): first all the tests of the old code are migrated to Rust and pass on the old code; then the new code is written; it passes those tests unmodified. Any other unit of this kind asks the OWNER first.
- In a migration, tests may be added and are never removed. OWNER's addition: every changed line of an existing test is listed with its reason in the unit's record.

## Gate locks (D-620, D-628)
- One run machine-wide of each: disk-compat `target/gk.lock`, difftest-peer `target/gpe2.lock`, docker-ci `target/gdc.lock`.
- A lock is an empty directory: `mkdir <full path>` to take it; release with `rmdir <full path>` as a command on its own. No files inside, no other lock names. Only release a lock your own `mkdir` took.
- Stale, left alone (removal is the OWNER's or user's call): `target/heavyA1.lock`, `target/heavyB.lock`, `target/heavyB1.lock`.

## Worker models (user, 2026-11-17, D-632; this OWNER session)
- Fixer: sonnet. Writes the fix and its regression test. One fixer per unit, or per group of up to three same-file units; fixers run in parallel.
- Wide units (rest of BUG-50b and the units marked W in `handover/schedule-3.md`): one opus worker each, alone on their files (see "Wide units and file lists").
- Paperwork: haiku, effort low. From the fixer's diff and short note it writes the DEVIATIONS/UPSTREAM_BUGS/LEDGER rows, DECISIONS entries and unit docs, and runs the named tests before and after.
- A failed fixer task goes to step 2 of "Escalation".

## Disk (D-640; tightened by the user 2026-11-18, D-665)
- The host disk is small. Before a cell gate or a docker build: `df -h` must show at least 20 GiB free; if not, free space first and tell the OWNER if you cannot.
- Build directories: a worker deletes `target/wt/<name>/target` of its own worktree before it reports, unless the COORD's next task reuses that worktree. A track holds at most 3 build directories at any time; workers that run one after another reuse one worktree.
- Wave end, before the hand-back: the COORD leaves nothing behind that its cell created.
  - Gate logs cited as evidence are committed under `ci-logs/` first.
  - Every worktree of the cell is removed: `git worktree remove <full path>` (`--force` only after `git status` there shows nothing but logs and build output).
  - Its gate copy roots and scratch directories are deleted.
  - Its Docker leftovers are removed: `docker compose -p <its project> down -v`, its stopped containers, its per-cell images.
  - Its unit branches are deleted once their commits are on `port`: one `git branch -D <name>` each, name and commit id listed in the handover.
  - The handover gives free disk before and after.
- Every delete is one explicit full path or name: no globs, no variables.
- A worker removes only Docker objects its own run started, by its compose project or exact name; never `docker rm -f` on anything else (D-676).
- Never deleted: sources not on `port`, `ci-logs`, `handover/`, other tracks' worktrees, branches, containers and images, `rusty-transmission/transmission:latest`, `target/soak-long` and `soak-*` images and containers (the user's soak). A cell COORD never runs `docker system prune` and never prunes volumes or build cache; only a cleanup COORD named by the OWNER does, while holding `target/gdc.lock`.

## Integration when `port` has moved (D-642)
- `port` moved only by commits that touch no code, script, test, Cargo or vendor file (DECISIONS.md, handover/, docs/, ci-logs/): rebase and integrate at once, no gate re-run.
- `port` moved by another track's code: rebase, re-run G0 only, plus a differential gate only if those commits changed its inputs or your files; then integrate.
- A COORD told by the OWNER that another track has integration priority waits for that track's commits on `port` before integrating code.

## Wide units and file lists (D-643; refines "Worker models")
- A wide unit publishes its full file list (`handover/wide-files.md`, re-checked with `cargo check`) in its track's in-flight file before it starts. It is "alone" on those files, not on the whole tree: other tracks keep working on files outside the list.
- Two wide units may run at the same time on two tracks when their lists are disjoint, or become disjoint after one of them commits a small named hunk first and hands that file over.

## Builds (D-19043)
- Two builds never share one target directory at the same time: in a gate worktree, let the first cargo or docker build finish before a second run starts there (run the build step once, then the parallel runs), or give the second run its own worktree. A build that dies on a missing object file and passes on a retry is a finding with home HK-29.
